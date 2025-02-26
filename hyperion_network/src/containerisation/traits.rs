// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use tokio::sync::mpsc::{Sender, Receiver};


pub trait Initialisable {
    type Message;
    fn init(rx: Receiver<Self::Message>, tx: Sender<Self::Message>) -> Self;
}

// For example:
// Hyperion Network Containerisation
// impl Initialisable for CompA {
//     type Message = InterfaceMessage;
//     fn init(rx: Receiver<Self::Message>, tx: Sender<Self::Message>) -> Self {
//         CompA { rx, tx }
//     }
// }
