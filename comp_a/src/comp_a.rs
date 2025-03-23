
// Standard
use std::sync::Arc as StdArc;
use std::future::Future;
use std::pin::Pin;

// Package
use tokio::sync::mpsc::{Sender, Receiver};
use tokio::time::{sleep, Duration};
use common::messages::container_message::ContainerMessage;
use hyperion_network::containerisation::traits::{Initialisable, Run};
use hyperion_network::messages::client_broker_message::ClientBrokerMessage;

// Local
use crate::config::Config;


pub struct CompA {
    config: StdArc<Config>,
    comp_in_rx: Receiver<ContainerMessage>,
    comp_out_tx: Sender<ClientBrokerMessage<ContainerMessage>>
}

// Hyperion Network Containerisation - Init Component
impl Initialisable for CompA {
    type Message = ContainerMessage;
    type Config = Config;
    fn init(config: StdArc<Config>, comp_in_rx: Receiver<Self::Message>, comp_out_tx: Sender<ClientBrokerMessage<Self::Message>>) -> Self {
        // TODO: Build a Component from config
        CompA { config, comp_in_rx, comp_out_tx}
    }
}

// Hyperion Network Containerisation - Run Component
impl Run for CompA {
    fn run(&self) -> Pin<Box<dyn Future<Output = ()> + Send>> {
        // This is not a new thread, it's just an async block which will run as part of same thread
        // Did this as traits cannot be async but this gives us a cheeky work around to achieve the same effect
        Box::pin(async move {
            loop {
                println!("Running CompA...");
                sleep(Duration::from_secs(2)).await;
            }
        })
    }  
}
