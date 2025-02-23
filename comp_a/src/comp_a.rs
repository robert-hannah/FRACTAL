
// Package
use tokio::sync::mpsc::{Sender, Receiver};
use tokio::time::{sleep, Duration};

use common::messages::trade::Trade;
use hyperion_network::containerisation::traits::Initialisable;

// Local
use crate::interface_message::InterfaceMessage;


pub struct CompA {
    rx: Receiver<InterfaceMessage>,
    tx: Sender<InterfaceMessage>
}

// Hyperion Network Containerisation
impl Initialisable for CompA {
    type Message = InterfaceMessage;
    fn init(rx: Receiver<Self::Message>, tx: Sender<Self::Message>) -> Self {
        CompA { rx, tx }
    }
}

impl CompA {
    pub fn new(rx: Receiver<InterfaceMessage>, tx: Sender<InterfaceMessage>) -> Self {
        CompA { rx, tx }
    }

    pub async fn run(&mut self) {
        // This loop is very effective at only running when a command is received
        while let Some(command) = self.rx.recv().await {
            match command {
                InterfaceMessage::Start => {
                    println!("CompA starting...");
                    self.simulate_work().await;
                }
                InterfaceMessage::Stop => {
                    println!("CompA stopping...");
                }
                InterfaceMessage::TradeMsg(trade) => {
                    println!("CompA received a trade message: {:?}", trade);
                    if let Err(e) = self.tx.send(InterfaceMessage::TradeMsg(Trade::default())).await {
                        println!("Failed to send command: {}", e);
                    }
                }
            }
        }
        println!("CompA's command loop ended unexpectedly.");
    }

    async fn simulate_work(&self) {
        println!("CompA is working...");
        sleep(Duration::from_secs(2)).await;
        println!("CompA finished work.");
    }
}
