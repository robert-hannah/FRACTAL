// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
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
use tokio::sync::{mpsc, Notify};
use tokio::sync::mpsc::{Receiver, Sender};
use fractal_common::messages::price::Price;

// Local
use crate::config::Config;
use crate::interfaces::csv_reader::CSVReader;


#[derive(Debug)]
pub struct Component {
    container_state: StdArc<AtomicUsize>,
    container_state_notify: StdArc<Notify>,
    component_state: ComponentState,
    config: StdArc<Config>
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
        comp_out_tx: Sender<ClientBrokerMessage<Self::Message>>
    ) {
        log::info!("{} has started successfully", self.config.container.name);

        // Start data feed thread
        let (price_data_tx, mut price_data_rx) = mpsc::channel::<Price>(64);
        match self.config.component.data_source.as_str() {
            "CSV" => {
                // Build CSV reader
                log::info!("{} is starting CSV reader", self.config.container.name);
                let csv_reader = CSVReader::new(
                    self.container_state.clone(),
                    self.config.component.csv_reader_params.clone(),
                    price_data_tx
                );

                // Retrieve batch prices for startup
                let price_batch_for_startup: Vec<Price> = csv_reader.get_initial_price_batch();

                // Send the batch to DataOrchestrator
                let from_location = format!("{} main loop", self.config.container.name);
                let to_location = format!("{} Container", self.config.container.name);
                let client_broker_message = ClientBrokerMessage::new(
                    vec!["DataOrchestrator"], ContainerMessage::RawPriceBatchMsg(price_batch_for_startup)
                );
                add_to_tx_with_retry(
                    &comp_out_tx, &client_broker_message, &from_location, &to_location
                ).await;

                // Now start the CSV reader loop in a new task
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
                Some(message) = comp_in_rx.recv() => {
                    log::trace!("{} received message: {:?}", self.config.container.name, message);
                    if let Some(results) = self.process_incoming_message(message).await {
                        let from_location = format!("{} main loop", self.config.container.name);
                        let to_location = format!("{} Container", self.config.container.name);
                        for result in results.iter() {
                            add_to_tx_with_retry(
                                &comp_out_tx, &result, &from_location, &to_location
                            ).await;
                        }
                    }
                }

                // Send price data straight to DataOrchestrator, don't even touch component
                Some(message) = price_data_rx.recv() => {
                    log::trace!("{} Price message from data feed: {:?}", self.config.container.name, message);
                    let from_location = format!("{} main loop", self.config.container.name);
                    let to_location = format!("{} Container", self.config.container.name);
                    let client_broker_message = ClientBrokerMessage::new(
                        vec!["DataOrchestrator"],
                        ContainerMessage::RawPriceMsg(message)
                    );
                    log::debug!(
                        "Sending Price message to DataOrchestrator. Timestamp: {}",
                        message.get_timestamp_ms()
                    );
                    add_to_tx_with_retry(
                        &comp_out_tx, &client_broker_message, &from_location, &to_location
                    ).await;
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
        Self {
            container_state,
            container_state_notify,
            component_state: ComponentState::Active,
            config
        }
    }

    async fn process_incoming_message(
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

            ContainerMessage::ValidatedTradeMsg(validated_trade) => {
                log::info!(
                    "{} received ValidatedTrade ({}) at {}",
                    self.config.container.name,
                    validated_trade.get_uid(),
                    get_current_epoch_time_ms()
                );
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
