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
use crate::trade_agent_management::trade_agent_manager::TradeAgentManager;
use crate::structs::context::Context;
use crate::config::Config;


#[derive(Debug)]
pub struct Component {
    container_state: StdArc<AtomicUsize>,
    container_state_notify: StdArc<Notify>,
    component_state: ComponentState,
    config: StdArc<Config>,
    context: Context,
    trade_agent_manager: TradeAgentManager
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
        Self {
            container_state,
            container_state_notify,
            component_state: ComponentState::Active,
            config: config.clone(),
            context: Context::new(),
            trade_agent_manager: TradeAgentManager::new(config.component.active_agents.agents.clone())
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
            ContainerMessage::PriceSeriesRegistryMsg(price_series_registry) => {
                self.context.set_latest_prices(price_series_registry);
                return self.handle_context_update()
            }
            ContainerMessage::FeatureSetRegistryMsg(feature_set_registry) => {
                self.context.set_latest_features(feature_set_registry);
                return self.handle_context_update();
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

    /// Will check if context is valid (matching timestamps) and will trigger trade_agent_manager
    /// and handle any results if required.
    fn handle_context_update(&self) -> Option<Vec<ClientBrokerMessage<ContainerMessage>>> {
        // Check for valid context
        if self.context.timestamp_validity_check() {
            // Run agent cycles and collect trades (if any)
            let results = self.trade_agent_manager.run_cycle(
                &self.context
            );
            if results.len() > 0 {
                let messages = results
                    .into_iter()
                    .map(|proposed_trade| {
                        ClientBrokerMessage::new(
                            vec!["MarketExposureManager"],
                            ContainerMessage::ProposedTradeMsg(proposed_trade)
                        )
                    })
                    .collect::<Vec<ClientBrokerMessage<ContainerMessage>>>();

                Some(messages)
            } else {
                // No trades generated from this cycle
                None
            }
        } else {
            // Timestamps within context didn't align
            None
        }
    }
}
