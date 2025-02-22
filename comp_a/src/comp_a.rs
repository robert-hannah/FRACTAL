

// Package
use tokio::sync::mpsc::Receiver;
use tokio::time::{sleep, Duration};

// Local
use crate::interface_message::InterfaceMessage;


pub struct CompA {
    rx: Receiver<InterfaceMessage>,
}

impl CompA {
    pub fn new(rx: Receiver<InterfaceMessage>) -> Self {
        CompA { rx }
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
