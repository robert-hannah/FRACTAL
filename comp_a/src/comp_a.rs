
// Standard
use std::sync::Arc as StdArc;
use std::future::Future;

// Package
use tokio::sync::mpsc::{Sender, Receiver};
use tokio::time::{sleep, Duration};
use common::messages::container_message::ContainerMessage;
use hyperion_network::containerisation::traits::{Initialisable, Run};

// Local
use crate::config::Config;


pub struct CompA {
    config: StdArc<Config>,
    rx: Receiver<ContainerMessage>,
    tx: Sender<ContainerMessage>
}

// Hyperion Network Containerisation
impl Initialisable for CompA {
    type Message = ContainerMessage;
    type Config = Config;
    fn init(config: StdArc<Config>, rx: Receiver<Self::Message>, tx: Sender<Self::Message>) -> Self {
        // TODO: Build a Component from config
        CompA { config, rx, tx }
    }
}

impl Run for CompA {
    fn run(&self) -> impl Future<Output = ()> + Send {
        async move {
            // This is the Component main thread
            println!("Running...");
            sleep(Duration::from_secs(1)).await;
        }
    }
}
