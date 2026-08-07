// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
//
// Copyright 2026 Robert Hannah
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc as StdArc;
use std::sync::atomic::{AtomicUsize, Ordering};

// Package
use fractal_common::enums::component_name::ComponentName;
use fractal_common::enums::ticker::Ticker;
use fractal_common::messages::container_message::ContainerMessage;
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;
use fractal_common::messages::price::Price;
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;
use fractal_common::messages::status_update::StatusUpdate;
use hyperion_framework::containerisation::component_state::ComponentState;
use hyperion_framework::containerisation::container_state::ContainerState;
use hyperion_framework::containerisation::traits::{Initialisable, Run};
use hyperion_framework::messages::client_broker_message::ClientBrokerMessage;
use hyperion_framework::messages::component_directive::ComponentDirective;
use hyperion_framework::utilities::tx_sender::add_to_tx_with_retry;

use async_trait::async_trait;
use chrono::Utc;
use tokio::sync::Notify;
use tokio::sync::mpsc::{Receiver, Sender};
use tokio::time::Instant;

// Local
use crate::config::Config;
use crate::data_processing::data_manager::DataManager;
use crate::data_processing::registry_history_store::RegistryHistoryStore;

// Constants
pub const MAX_CANDLE_HISTORY: usize = 250; // Maximum number of candles to keep in memory
pub const SERIES_LENGTH: usize = 32; // Number of candles to use for feature/price generation


#[derive(Debug)]
pub struct Component {
    container_state: StdArc<AtomicUsize>,
    container_state_notify: StdArc<Notify>,
    component_state: ComponentState,
    data_manager: DataManager,
    record_registries_to_json: bool,
    registry_store: (
        RegistryHistoryStore<PriceSeriesRegistry>,
        RegistryHistoryStore<FeatureSetRegistry>,
    ),
    config: StdArc<Config>,
    prices_received: u64,
    prices_emitted: u64,
}

// Hyperion Network Containerisation - Initialise Component
impl Initialisable for Component {
    type ConfigType = Config;
    fn initialise(
        container_state: StdArc<AtomicUsize>,
        container_state_notify: StdArc<Notify>,
        config: StdArc<Self::ConfigType>,
    ) -> Self {
        // Will panic if there's a problem, which we want seeing we do this on startup
        Component::new(container_state, container_state_notify, config)
    }
}

// Hyperion Network Containerisation - Run Component
#[async_trait]
impl Run for Component {
    type Message = ContainerMessage;
    async fn run(
        mut self,
        mut comp_in_rx: Receiver<Self::Message>,
        comp_out_tx: Sender<ClientBrokerMessage<Self::Message>>,
    ) {
        log::info!("{} has started successfully", self.config.container.name);
        loop {
            if self.component_state == ComponentState::Dead {
                break;
            }
            tokio::select! {
                // Handle incoming messages from the component interface
                Some(message) = comp_in_rx.recv() => {
                    log::trace!("{} received message: {:?}", self.config.container.name, message);
                    if let Some(results) = self.process_incoming_message(message).await {
                        let from_location = format!("{} main loop", self.config.container.name);
                        let to_location = format!("{} Container", self.config.container.name);
                        for result in results {
                            add_to_tx_with_retry(&comp_out_tx, &result, &from_location, &to_location).await;
                        }
                    }
                }

                // Handle container state changes
                _ = self.container_state_notify.notified() => {
                    // Check if container is shutting down
                    if self.container_state.load(Ordering::SeqCst) == ContainerState::ShuttingDown as usize {
                        self.component_state = ComponentState::Dormant;
                        break;
                    }
                }
            }
        }
        log::info!("{} task has closed", self.config.container.name);
    }
}

impl Component {
    fn new(
        container_state: StdArc<AtomicUsize>,
        container_state_notify: StdArc<Notify>,
        config: StdArc<Config>,
    ) -> Self {
        Self {
            container_state,
            container_state_notify,
            component_state: ComponentState::Active,
            data_manager: DataManager::new(
                config.clone(),
                Ticker::from_string(&config.component.active_tickers).unwrap_or_else(|| {
                    log::error!(
                        "Invalid ticker string: {:?}",
                        config.component.active_tickers
                    );
                    // Provide a default Ticker variant here, e.g. Ticker::BTCUSD, adjust as needed:
                    Ticker::BTCUSD
                }),
            ),
            record_registries_to_json: config.component.record_registries_to_json.clone(),
            registry_store: (
                RegistryHistoryStore::<PriceSeriesRegistry>::new(),
                RegistryHistoryStore::<FeatureSetRegistry>::new()
            ),
            config,
            prices_received: 0,
            prices_emitted: 0
        }
    }

    pub async fn process_incoming_message(
        &mut self,
        message: ContainerMessage,
    ) -> Option<Vec<ClientBrokerMessage<ContainerMessage>>> {
        // Handle component directives and other messages
        match message {
            ContainerMessage::ComponentDirectiveMsg(comp_directive) => {
                log::trace!(
                    "{} is processing a component directive: {:?}",
                    self.config.container.name,
                    comp_directive
                );
                match comp_directive {
                    ComponentDirective::SetToActive => {
                        self.component_state = ComponentState::Active;
                        log::info!("{} is now active", self.config.container.name);
                    }
                    ComponentDirective::SetToDormant => {
                        self.component_state = ComponentState::Dormant;
                        log::info!("{} is now dormant", self.config.container.name);
                    }
                    ComponentDirective::WriteToFile => {
                        self.write_to_file();
                    }
                }
            }

            // Component-specific message handlers go here!
            ContainerMessage::RawPriceMsg(raw_price) => {
                return self.process_raw_price_update(raw_price).await;
            }
            ContainerMessage::RawPriceBatchMsg(raw_price_batch) => {
                // Prices will be in oldest to newest order, so we can just iterate over the batch
                for raw_price in raw_price_batch {
                    self.process_raw_price_update(raw_price).await;
                }
            }

            _ => {
                if self.component_state == ComponentState::Active {
                    log::debug!(
                        "{} has received an unmapped message: {:?}",
                        self.config.container.name,
                        message
                    );
                }
            }
        }
        // Do nothing
        None
    }

    async fn process_raw_price_update(
        &mut self,
        price: Price,
    ) -> Option<Vec<ClientBrokerMessage<ContainerMessage>>> {
        log::debug!(
            "{} has received a Price message: {:?}",
            self.config.container.name,
            price
        );

        self.prices_received += 1;
        let cycle_start = Instant::now();
        let market_data_context = self.data_manager.handle_price_update(price)?;
        let price_and_feature_calc_time_ms = cycle_start.elapsed().as_secs_f64() * 1000.0;
        self.prices_emitted += 1;

        log::debug!(
            "{} has successfully created a PriceSeriesRegistry and FeatureSetRegistry",
            self.config.container.name
        );

        if self.record_registries_to_json {
            self.registry_store.0.add_record(
                market_data_context.get_price_series_registry().clone()
            );
            self.registry_store.1.add_record(
                market_data_context.get_feature_set_registry().clone()
            );
        }

        let mut status = StatusUpdate::new(ComponentName::DataOrchestrator);
        status.add_value_element("prices_received".to_string(), self.prices_received as f64);
        status.add_value_element("prices_emitted".to_string(),  self.prices_emitted as f64);
        status.add_value_element("price_and_feature_calc_time_ms".to_string(),   price_and_feature_calc_time_ms);

        Some(vec![
            ClientBrokerMessage::new(
                vec!["SignalEngine", "MarketExposureManager", "MissionControl"],
                ContainerMessage::MarketDataContextMsg(market_data_context)
            ),
            ClientBrokerMessage::new(
                vec!["MissionControl"],
                ContainerMessage::StatusUpdateMsg(status)
            ),
        ])
    }

    /// This function is manually fired once by console command "write" and will write both registry
    /// histories to JSON. Only works after stores are valid. This will just fill up RAM though,
    /// in future this should probably fire per cycle.
    fn write_to_file(&self) {
        if self.record_registries_to_json {
            log::info!("{} is writing registries to file", self.config.container.name);

            let time = Utc::now().format("%Y%m%d%H%M%S").to_string();
            match self.registry_store.0.write_to_json(
                "PriceSeriesRegistries",
                &self.config.component.active_tickers,
                &time
            ) {
                Ok(_) => log::info!("PriceSeriesRegistry written to file"),
                Err(e) => log::error!("Error writing PriceSeriesRegistry to file: {}", e),
            }
            match self.registry_store.1.write_to_json(
                "FeatureSetRegistries",
                &self.config.component.active_tickers,
                &time
            ) {
                Ok(_) => log::info!("FeatureSetRegistry written to file"),
                Err(e) => log::error!("Error writing FeatureSetRegistry to file: {}", e),
            }
        } else {
            log::warn!(
                "{} is not configured to write registries to file",
                self.config.container.name
            );
        }
    }
}
