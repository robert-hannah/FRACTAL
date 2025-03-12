// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc as StdArc;
use std::future::Future;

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
    // Instead of using async fn (which Rust bans for traits as return type size is unknwon at compile time), run returns a future explicitly
    // The returned future must be Send, meaning it can be safely moved to another thread :)
    fn run(&self) -> impl Future<Output = ()> + Send;
}

// For exmaple:
// impl Run for CompA {
//     fn run(&self) -> impl Future<Output = ()> + Send {
//         async move {
//             // This is the Component main thread
//             println!("Running...");
//             sleep(Duration::from_secs(1)).await;
//         }
//     }
// }
