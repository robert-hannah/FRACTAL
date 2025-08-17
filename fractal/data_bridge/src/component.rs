// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc as StdArc;
use std::sync::atomic::{AtomicUsize, Ordering};

// Package
use fractal_common::enums::ticker::Ticker;
use fractal_common::messages::container_message::ContainerMessage;
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;
use fractal_common::messages::price::Price;
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;
use hyperion_framework::containerisation::component_state::ComponentState;
use hyperion_framework::containerisation::container_state::ContainerState;
use hyperion_framework::containerisation::traits::{Initialisable, Run};
use hyperion_framework::messages::client_broker_message::ClientBrokerMessage;
use hyperion_framework::messages::component_directive::ComponentDirective;
use hyperion_framework::utilities::tx_sender::add_to_tx_with_retry;

use async_trait::async_trait;
use chrono::Utc;
use tokio::sync::Notify;
use tokio::sync::mpsc::{self, Receiver, Sender};

// Local
use crate::config::Config;
use crate::data_processing::data_manager::DataManager;
use crate::data_processing::registry_history_store::RegistryHistoryStore;
use crate::interfaces::csv_reader::CSVReader;

// Constants
pub const MAX_CANDLE_HISTORY: usize = 250; // Maximum number of candles to keep in memory
pub const SERIES_LENGTH: usize = 32; // Number of candles to use for feature/price generation

#[derive(Clone, Debug)]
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
    output_to_trade_engine: bool,
    config: StdArc<Config>,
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

        // Start data feed thread
        let (price_data_tx, mut price_data_rx) = mpsc::channel::<Price>(64);
        match self.config.component.data_source.as_str() {
            "CSV" => {
                // Start CSV reader
                log::info!("{} is starting CSV reader", self.config.container.name);
                let csv_reader = CSVReader::new(
                    self.container_state.clone(),
                    self.config.clone(),
                    price_data_tx,
                );
                tokio::spawn(async move {
                    csv_reader.start_interface_loop().await;
                });
            }
            // "WebSocket" => {
            //     // Grab data from AWS...
            //     // Start WebSocket reader
            //     log::info!("{} is starting WebSocket reader", self.config.container.name);
            //     let websocket_reader = WebSocketReader::new(self.container_state.clone(), self.container_state_notify.clone(), self.config.clone());
            //     tokio::spawn(async move {
            //         websocket_reader.start_interface_loop().await;
            //     });
            // }
            _ => {
                log::error!(
                    "{} has an invalid data source: {}",
                    self.config.container.name,
                    self.config.component.data_source
                );
                return;
            }
        }

        // Main loop
        loop {
            if self.component_state == ComponentState::Dead {
                break;
            }
            tokio::select! {
                // Handle incoming messages from the component interface
                Some(message) = comp_in_rx.recv() => {
                    log::trace!("{} received message: {:?}", self.config.container.name, message);
                    if let Some(result) = self.process_incoming_message(message).await {
                        let from_location = format!("{} main loop", self.config.container.name);
                        let to_location = format!("{} Container", self.config.container.name);
                        add_to_tx_with_retry(&comp_out_tx, &result, &from_location, &to_location).await;
                    }
                }

                // Handle price data coming in from source
                Some(message) = price_data_rx.recv() => {
                    log::trace!("{} Price message from data feed: {:?}", self.config.container.name, message);
                    if let Some(results) = self.process_price_update(message).await {
                        if self.output_to_trade_engine {
                            let from_location = format!("{} CSV reader", self.config.container.name);
                            let to_location = format!("{} Container", self.config.container.name);
                            for result in results {
                                add_to_tx_with_retry(&comp_out_tx, &result, &from_location, &to_location).await;
                            }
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
                RegistryHistoryStore::<FeatureSetRegistry>::new(),
            ),
            output_to_trade_engine: config.component.output_to_trade_engine.clone(),
            config,
        }
    }

    async fn process_incoming_message(
        &mut self,
        message: ContainerMessage,
    ) -> Option<ClientBrokerMessage<ContainerMessage>> {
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
                        // Write the registries to file
                        if self.record_registries_to_json {
                            log::info!(
                                "{} is writing registries to file",
                                self.config.container.name
                            );

                            let time = Utc::now().format("%Y%m%d%H%M%S").to_string();
                            match self.registry_store.0.write_to_json(
                                "PriceSeriesRegistries",
                                &self.config.component.active_tickers,
                                &time,
                            ) {
                                Ok(_) => log::info!(
                                    "{} PriceSeriesRegistry written to file",
                                    self.config.container.name
                                ),
                                Err(e) => log::error!(
                                    "{} Error writing PriceSeriesRegistry to file: {}",
                                    self.config.container.name,
                                    e
                                ),
                            }
                            match self.registry_store.1.write_to_json(
                                "FeatureSetRegistries",
                                &self.config.component.active_tickers,
                                &time,
                            ) {
                                Ok(_) => log::info!(
                                    "{} FeatureSetRegistry written to file",
                                    self.config.container.name
                                ),
                                Err(e) => log::error!(
                                    "{} Error writing FeatureSetRegistry to file: {}",
                                    self.config.container.name,
                                    e
                                ),
                            }
                        } else {
                            log::warn!(
                                "{} is not configured to write registries to file",
                                self.config.container.name
                            );
                        }
                    }
                }
            }

            ContainerMessage::PriceSeriesRegistryMsg(price_series_registry) => {
                log::debug!(
                    "{} has created a PriceSeriesRegistry",
                    self.config.container.name
                );
                return Some(ClientBrokerMessage::new(
                    vec!["TradeEngine"],
                    ContainerMessage::PriceSeriesRegistryMsg(price_series_registry),
                ));
            }

            // Component specific message handlers go here!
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

    async fn process_price_update(
        &mut self,
        price: Price,
    ) -> Option<Vec<ClientBrokerMessage<ContainerMessage>>> {
        log::debug!(
            "{} has received a Price message: {:?}",
            self.config.container.name,
            price
        );
        // Send to price entry for the following:
        // Clean data
        // Send to price history
        // Generate price series
        // Generate features

        // Will auto return None if there's any problems becasue of "?"
        let update_tuple: (PriceSeriesRegistry, FeatureSetRegistry) =
            self.data_manager.handle_price_update(price)?;
        log::debug!(
            "{} has successfully created a PriceSeriesRegistry and FeatureSetRegistry",
            self.config.container.name
        );

        // Write to registry store if needed
        if self.record_registries_to_json {
            self.registry_store.0.add_record(update_tuple.0.clone());
            self.registry_store.1.add_record(update_tuple.1.clone());
        }

        // Extract and send to TradeEngine
        return Some(vec![
            ClientBrokerMessage::new(
                vec!["TradeEngine"],
                ContainerMessage::PriceSeriesRegistryMsg(update_tuple.0),
            ),
            ClientBrokerMessage::new(
                vec!["TradeEngine"],
                ContainerMessage::FeatureSetRegistryMsg(update_tuple.1),
            ),
        ]);
    }
}
