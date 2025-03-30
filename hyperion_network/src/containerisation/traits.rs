// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc as StdArc;
use std::collections::HashMap;

// Package
use async_trait::async_trait;
use tokio::sync::mpsc::{Sender, Receiver};

// Local
use crate::messages::client_broker_message::ClientBrokerMessage;
use crate::messages::container_directive::ContainerDirective;


pub trait Initialisable {
    type ConfigType;
    fn initialise(config: StdArc<Self::ConfigType>) -> Self;
}
// For example:
// Hyperion Network Containerisation - Initialise Component
// impl Initialise for CompA {
//     type ConfigType = Config;
//     fn initialise(config: StdArc<Self::ConfigType>) -> Self {
//         // Will panic if there's a problem, which we want seeing we do this on startup
//         CompA::new(config.clone())
//     }
// }


#[async_trait]
pub trait Run {
    // Instead of using async fn (which Rust bans for traits as return type size is unknown at compile time), run returns a future explicitly
    // The returned future must be Send, meaning it can be safely moved to another thread :) Using box so we can return many types of Futures
    // Future needs to be Pinned inside the box so its size can be known and be compatible with tokio runtime

    // Ok scratch all that, async_trait is a thing now. Not perfect and does introduce a small overhead but it is a lot cleaner
    // Seeing we're only going to call this only once to start the component it's not a big deal
    // Also there's no return type, hence the performance overhead -> can't optimise 

    // Using self, instead of &mut self, as the clone must be consumed by Run to ensure a fresh state is kept in the container
    type Message;
    async fn run(self, comp_in_rx: Receiver<Self::Message>, comp_out_tx: Sender<ClientBrokerMessage<Self::Message>>);
}
// For exmaple:
// Hyperion Network Containerisation - Run Component
// #[async_trait]
// impl Run for CompA {
//     type Message = ContainerMessage;
//     async fn run(mut self, mut comp_in_rx: Receiver<Self::Message>, comp_out_tx: Sender<ClientBrokerMessage<Self::Message>>) {
//         log::debug!("CompA has started successfully");
//         loop {
//             if self.component_state == ComponentState::Dead { break; }
//             tokio::select! {
//                 Some(message) = comp_in_rx.recv() => {
//                     log::trace!("CompA received message: {:?}", message);
//                     let result: ClientBrokerMessage<ContainerMessage> = self.process_incoming_message(message).await;
//                     add_to_tx_with_retry(&comp_out_tx, &result, "ComponentA main loop", "ComponentA Container").await;
//                 }
//             }
//         }
//         log::info!("CompA task has closed");
//     }
// }


pub trait HyperionContainerDirectiveMessage {
    fn get_container_directive_message(&self) -> Option<&ContainerDirective>;
}
//For exmaple:
// impl HyperionContainerDirectiveMessage for ContainerMessage {
//     // Gets ContainerDirective if is instance
//     fn get_container_directive_message(&self) -> Option<&ContainerDirective> {
//         if let ContainerMessage::ContainerDirectiveMsg(directive) = self {
//             Some(directive)
//         } else {
//             None
//         }
//     }
// }


pub trait ContainerIdentidy {
    fn container_identity(&self) -> HashMap<String, String>;
}
// For example:  (This is slightly inefficient because it uses hashmap but isn't too bad. Could use lazy static if being pedantic.)
// impl ContainerIdentidy for Config {
//     fn container_identity(&self) -> HashMap<String, String> {
//         let mut identity = HashMap::new();
//         identity.insert("name".to_string(), self.container_id.name.clone());
//         identity.insert("version".to_string(), self.container_id.version.clone());
//         identity.insert("version_title".to_string(), self.container_id.version_title.clone());
//         identity.insert("software_collection".to_string(), self.container_id.software_collection.clone());
//         identity
//     }
// }


pub trait LogLevel {
    fn log_level(&self) -> &str;
}
// For example:
// impl LogLevel for Config {
//     fn log_level(&self) -> &str {
//         &self.logging.level
//     }
// }
