
// Standard
use std::sync::Arc as StdArc;
use std::future::Future;

// Package
use tokio::sync::mpsc::{Sender, Receiver};
use tokio::time::{sleep, Duration};
use common::messages::container_message::ContainerMessage;
use hyperion_network::containerisation::traits::{Initialisable, Run};
use hyperion_network::messages::client_broker_message::ClientBrokerMessage;

// Local
use crate::config::Config;


pub struct CompB {
    config: StdArc<Config>,
    comp_in_rx: Receiver<ContainerMessage>,
    comp_out_tx: Sender<ClientBrokerMessage<ContainerMessage>>
}

// Hyperion Network Containerisation
impl Initialisable for CompB {
    type Message = ContainerMessage;
    type Config = Config;
    fn init(config: StdArc<Config>, comp_in_rx: Receiver<Self::Message>, comp_out_tx: Sender<ClientBrokerMessage<Self::Message>>) -> Self {
        // TODO: Build a Component from config
        CompB { config, comp_in_rx, comp_out_tx}
    }
}

impl Run for CompB {
    fn run(&self) -> impl Future<Output = ()> + Send {
        async move {
            // This is the Component main thread
            println!("Running...");
            sleep(Duration::from_secs(1)).await;
        }
    }
}
