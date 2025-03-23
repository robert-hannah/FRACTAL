// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc as StdArc;
use std::future::Future;
use std::collections::HashMap;
use std::pin::Pin;

// Package
use tokio::sync::mpsc::{Sender, Receiver};

// Local
use crate::messages::client_broker_message::ClientBrokerMessage;


pub trait Initialisable {
    type Message;
    type Config;

    fn init(config: StdArc<Self::Config>, 
        comp_in_rx: Receiver<Self::Message>,
        comp_out_tx: Sender<ClientBrokerMessage<Self::Message>>
    ) -> Self;
}
// For example:
// Hyperion Network Containerisation
// impl Initialisable for CompA {
//     type Message = ContainerMessage;
//     type Config = Config;
//     fn init(config: StdArc<Config>, rx: Receiver<Self::Message>, tx: Sender<Self::Message>) -> Self {
//         // TODO: Build a Component from config
//         CompA { config, rx, tx }
//     }
// }


pub trait Run {
    // Instead of using async fn (which Rust bans for traits as return type size is unknown at compile time), run returns a future explicitly
    // The returned future must be Send, meaning it can be safely moved to another thread :) Using box so we can return many types of Futures
    // Future needs to be Pinned inside the box so its size can be known and be compatible with tokio runtime
    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send>>;
}
// For exmaple:
// impl Run for CompA {
//     fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send>> {
//         // This is not a new thread, it's just an async block which will run as part of same thread
//         // Did this as traits cannot be async but this gives us a cheeky work around to achieve the same effect
//         Box::pin(async move {
//             println!("Running CompA...");
//             sleep(Duration::from_secs(1)).await;
//         })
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
