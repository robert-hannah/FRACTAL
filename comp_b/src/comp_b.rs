
// Standard
use std::sync::Arc as StdArc;

// Package
use async_trait::async_trait;
use tokio::sync::mpsc::{Sender, Receiver};
use tokio::time::{Duration, sleep};
use common::messages::container_message::ContainerMessage;
use hyperion_network::messages::client_broker_message::ClientBrokerMessage;
use hyperion_network::messages::container_directive::ContainerDirective;
use hyperion_network::messages::component_directive::ComponentDirective;
use hyperion_network::containerisation::traits::{Initialisable, Run};
use hyperion_network::containerisation::component_state::ComponentState;
use hyperion_network::utilities::tx_sender::add_to_tx_with_retry;

// Local
use crate::config::Config;


#[derive(Clone, Debug)]
pub struct CompB {
    component_state: ComponentState,
    config: StdArc<Config>
}

// Hyperion Network Containerisation - Initialise Component
impl Initialisable for CompB {
    type ConfigType = Config;
    fn initialise(config: StdArc<Self::ConfigType>) -> Self {
        // Will panic if there's a problem, which we want seeing we do this on startup
        CompB::new(config.clone())
    }
}

// Hyperion Network Containerisation - Run Component
#[async_trait]
impl Run for CompB {
    type Message = ContainerMessage;
    async fn run(mut self, mut comp_in_rx: Receiver<Self::Message>, comp_out_tx: Sender<ClientBrokerMessage<Self::Message>>) {
        log::debug!("CompB has started successfully");
        loop {
            if self.component_state == ComponentState::Dead { break; }
            tokio::select! {
                Some(message) = comp_in_rx.recv() => {
                    log::trace!("CompB received message: {:?}", message);
                    if let Some(result) = self.process_incoming_message(message).await {
                        add_to_tx_with_retry(&comp_out_tx, &result, "ComponentA main loop", "ComponentA Container").await;
                    }
                }
            }
        }
        log::info!("CompB task has closed");
    }
}

impl CompB {
    fn new(config: StdArc<Config>) -> Self {
        Self { 
            component_state: ComponentState::Active,
            config 
        }
    }

    async fn process_incoming_message(&mut self, message: ContainerMessage) -> Option<ClientBrokerMessage<ContainerMessage>> {
        match message {
            ContainerMessage::ComponentDirectiveMsg(comp_directive) => {
                log::info!("CompB is processing a component directive: {:?}", comp_directive);
                match comp_directive {
                    ComponentDirective::SetToActive => {
                        self.component_state = ComponentState::Active;
                        log::info!("CompA is now active");
                    }
                    ComponentDirective::SetToDormant => {
                        self.component_state = ComponentState::Dormant;
                        log::info!("CompA is now dormant");
                    }
                    ComponentDirective::SetToClosed => {
                        self.component_state = ComponentState::Dead;
                        log::info!("CompA task is closing");
                    }
                }
            }
            ContainerMessage::TradeMsg(mut trade) => {
                if self.component_state == ComponentState::Active {
                    log::debug!("CompB is processing a trade message: {:?}", trade); 
                    let n = trade.value;
                    trade.value = trade.value + trade.id as f64;
                    trade.id = n as u32;
                    sleep(Duration::from_secs(1)).await;
                    return Some(ClientBrokerMessage::new("CompA", ContainerMessage::TradeMsg(trade)));
                }                
            }
            ContainerMessage::ContainerDirectiveMsg(container_directive) => {
                // Container directives should not be sent to components
                // Apart from shutdowns? Not sure how else to do this, needs more thought
                // TODO: This should just read container state rather than receiving a ContainerDirective
                if container_directive == ContainerDirective::Shutdown || container_directive == ContainerDirective::SystemShutdown {
                    self.component_state = ComponentState::Dead;
                }
                log::warn!("CompB received an unexpected container directive: {:?}", container_directive);
            }
        }
        // Do nothing
        None
    }
}
