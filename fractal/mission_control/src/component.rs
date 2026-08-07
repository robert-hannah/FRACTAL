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
use fractal_common::messages::container_message::ContainerMessage;
use fractal_common::traits::trade::Trade;
use fractal_common::utilities::time_utilities::get_current_epoch_time_ms;
use hyperion_framework::containerisation::component_state::ComponentState;
use hyperion_framework::containerisation::container_state::ContainerState;
use hyperion_framework::containerisation::traits::{Initialisable, Run};
use hyperion_framework::messages::client_broker_message::ClientBrokerMessage;
use hyperion_framework::messages::component_directive::ComponentDirective;
use hyperion_framework::utilities::tx_sender::add_to_tx_with_retry;

use async_trait::async_trait;
use tokio::sync::Notify;
use tokio::sync::mpsc::{Receiver, Sender};

// Local
use crate::config::Config;
use crate::logging::csv_logger::CsvLogger;
use crate::structs::context::Context;
use crate::visuals::real_time_visualiser::RealTimeVisualiser;


#[derive(Debug)]
pub struct Component {
    container_state: StdArc<AtomicUsize>,
    container_state_notify: StdArc<Notify>,
    component_state: ComponentState,
    config: StdArc<Config>,
    context: Context,
    visualiser: Option<RealTimeVisualiser>,
    csv_logger: Option<CsvLogger>,
}

// Hyperion Network Containerisation - Initialise Component
impl Initialisable for Component {
    type ConfigType = Config;
    fn initialise(
        container_state: StdArc<AtomicUsize>,
        container_state_notify: StdArc<Notify>,
        config: StdArc<Self::ConfigType>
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
                Some(message) = comp_in_rx.recv() => {
                    log::trace!("{} received message: {:?}", self.config.container.name, message);
                    if let Some(results) = self.process_incoming_message(message).await {
                        let from_location = format!("{} main loop", self.config.container.name);
                        let to_location = format!("{} Container", self.config.container.name);
                        for result in results.iter() {
                            add_to_tx_with_retry(&comp_out_tx, &result, &from_location, &to_location).await;
                        }
                    }
                }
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
        config: StdArc<Config>
    ) -> Self {
        // Start visualiser thread
        let vis = {
            if config.component.run_visualiser {
                log::info!("Running visualiser!");
                Some(RealTimeVisualiser::new())
            } else {
                log::info!("Not Running visualiser!");
                None
            }
        };

        // Initialise CSV logger if enabled in config
        let csv_logger = if config.component.csv_logging.any_enabled() {
            match CsvLogger::new(&config.component.csv_logging) {
                Ok(logger) => Some(logger),
                Err(e) => {
                    log::warn!("CsvLogger: failed to initialise — CSV logging disabled: {e:?}");
                    None
                }
            }
        } else {
            log::info!("CSV logging disabled.");
            None
        };

        Self {
            container_state,
            container_state_notify,
            component_state: ComponentState::Active,
            config: config.clone(),
            context: Context::new(config.component.context.clone()),
            visualiser: vis,
            csv_logger,
        }
    }

    pub async fn process_incoming_message(
        &mut self,
        message: ContainerMessage,
    ) -> Option<Vec<ClientBrokerMessage<ContainerMessage>>> {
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
                        // Handle writing to file if needed
                        log::debug!(
                            "{} received a write to file directive, no file writing configured.",
                            self.config.container.name
                        );
                    }
                }
            }

            ContainerMessage::MarketDataContextMsg(market_data_context) => {
                self.context.set_market_data_context(market_data_context);
                if let Some(visualiser) = &mut self.visualiser {
                    visualiser.update(&self.context);
                }
            }
            ContainerMessage::AccountDataContextMsg(account_data_context) => {
                if let Some(logger) = &mut self.csv_logger {
                    logger.log_account_update(&account_data_context);
                }
                self.context.set_account_data(account_data_context);
                if let Some(visualiser) = &mut self.visualiser {
                    visualiser.update(&self.context);
                }
            }
            ContainerMessage::TradeOverviewContextMsg(trade_overview_context) => {
                self.context.set_trade_overview(trade_overview_context);
                if let Some(visualiser) = &mut self.visualiser {
                    visualiser.update(&self.context);
                }
            }
            ContainerMessage::ExecutedTradesUpdateMsg(update) => {
                // Log state transitions before merging so we can diff against current context state.
                if let Some(logger) = &mut self.csv_logger {
                    // Live trades: log if new, or if the state has changed (e.g. PENDING → OPEN).
                    for trade in update.get_live_trades() {
                        let should_log = match self.context.get_live_trade_state(&trade.get_uid()) {
                            None => true,  // Trade not previously seen
                            Some(prev_state) => prev_state != trade.get_trade_state(),  // State changed
                        };
                        if should_log {
                            logger.log_trade_event(trade, &trade.get_trade_state().to_string());
                        }
                    }
                    // Closed / abandoned trades appear once in recently_closed then are gone.
                    for trade in update.get_recently_closed_trades() {
                        logger.log_trade_event(trade, &trade.get_trade_state().to_string());
                    }
                }

                // Feed any closed trades into RuntimeMetrics before merging
                for trade in update.get_recently_closed_trades().clone() {
                    self.context.process_closed_trade(trade);
                }
                self.context.merge_executed_trades_update(update);
                if let Some(visualiser) = &mut self.visualiser {
                    visualiser.update(&self.context);
                }
            }
            ContainerMessage::ValidatedTradeMsg(validated_trade) => {
                log::info!(
                    "{} received a validated trade at {}:\n{:?}",
                    self.config.container.name,
                    get_current_epoch_time_ms(),
                    validated_trade
                );
            }

            ContainerMessage::StatusUpdateMsg(status_update) => {
                if let Some(logger) = &mut self.csv_logger {
                    logger.log_status_update(get_current_epoch_time_ms(), &status_update);
                }
            }

            // Component-specific message handlers go here!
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
}
