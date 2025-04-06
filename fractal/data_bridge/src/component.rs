// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc as StdArc;

// Package
use fractal_common::messages::container_message::ContainerMessage;
use hyperion_framework::containerisation::traits::{Initialisable, Run};
use hyperion_framework::containerisation::component_state::ComponentState;
use hyperion_framework::messages::client_broker_message::ClientBrokerMessage;
use hyperion_framework::messages::container_directive::ContainerDirective;
use hyperion_framework::messages::component_directive::ComponentDirective;
use hyperion_framework::utilities::tx_sender::add_to_tx_with_retry;

use async_trait::async_trait;
use tokio::sync::mpsc::{Sender, Receiver};

// Local
use crate::config::Config;


#[derive(Clone, Debug)]
pub struct Component {
    component_state: ComponentState,
    config: StdArc<Config>
}

// Hyperion Network Containerisation - Initialise Component
impl Initialisable for Component {
    type ConfigType = Config;
    fn initialise(config: StdArc<Self::ConfigType>) -> Self {
        // Will panic if there's a problem, which we want seeing we do this on startup
        Component::new(config.clone())
    }
}

// Hyperion Network Containerisation - Run Component
#[async_trait]
impl Run for Component {
    type Message = ContainerMessage;
    async fn run(mut self, mut comp_in_rx: Receiver<Self::Message>, comp_out_tx: Sender<ClientBrokerMessage<Self::Message>>) {
        log::debug!("{} has started successfully", self.config.container_id.name);
        loop {
            if self.component_state == ComponentState::Dead { break; }
            tokio::select! {
                Some(message) = comp_in_rx.recv() => {
                    log::trace!("{} received message: {:?}", self.config.container_id.name, message);
                    if let Some(result) = self.process_incoming_message(message).await {
                        let from_location = format!("{} main loop", self.config.container_id.name);
                        let to_location = format!("{} Container", self.config.container_id.name);
                        add_to_tx_with_retry(&comp_out_tx, &result, &from_location, &to_location).await;
                    }
                }
            }
        }
        log::info!("{} task has closed", self.config.container_id.name);
    }
}

impl Component {
    fn new(config: StdArc<Config>) -> Self {
        Self { 
            component_state: ComponentState::Active,
            config 
        }
    }

    async fn process_incoming_message(&mut self, message: ContainerMessage) -> Option<ClientBrokerMessage<ContainerMessage>> {
        match message {
            ContainerMessage::ComponentDirectiveMsg(comp_directive) => {
                log::trace!("{} is processing a component directive: {:?}", self.config.container_id.name, comp_directive);
                match comp_directive {
                    ComponentDirective::SetToActive => {
                        self.component_state = ComponentState::Active;
                        log::info!("{} is now active", self.config.container_id.name);
                    }
                    ComponentDirective::SetToDormant => {
                        self.component_state = ComponentState::Dormant;
                        log::info!("{} is now dormant", self.config.container_id.name);
                    }
                    ComponentDirective::SetToClosed => {
                        self.component_state = ComponentState::Dead;
                        log::info!("{} task is closing", self.config.container_id.name);
                    }
                }
            }
            ContainerMessage::ContainerDirectiveMsg(container_directive) => {
                // Container directives should not be sent to components
                // Apart from shutdowns? Not sure how else to do this, needs more thought
                // TODO: This should just read container state rather than receiving a ContainerDirective
                if container_directive == ContainerDirective::Shutdown || container_directive == ContainerDirective::SystemShutdown {
                    self.component_state = ComponentState::Dead;
                }
                log::warn!("{} received an unexpected container directive: {:?}", self.config.container_id.name, container_directive);
            }
            _ => {
                if self.component_state == ComponentState::Active {
                    log::trace!("{} is processing a message: {:?}", self.config.container_id.name, message); 
                }                
            }
        }
        // Do nothing
        None
    }
}
