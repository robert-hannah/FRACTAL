
// Package
use tokio::sync::mpsc::{Sender, Receiver};

pub trait Initialisable {
    type Message;
    async fn init(rx: Receiver<Self::Message>, tx: Sender<Self::Message>) -> Self;
}

// For example:
// Hyperion Network Containerisation
// impl Initialisable for CompA {
//     type Message = InterfaceMessage;
//     fn init(rx: Receiver<Self::Message>, tx: Sender<Self::Message>) -> Self {
//         CompA { rx, tx }
//     }
// }
