// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT2
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2024 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------
//   MEMBER OF HYPERION COMPONENT NETWORK
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::atomic::AtomicUsize;
use std::sync::Arc as StdArc;

// Package
use tokio::sync::{mpsc, Notify};

// Local
use crate::topics::component_message::ComponentMessage;

pub struct Component {
    pub status:             StdArc<AtomicUsize>, 
    pub status_notify:      StdArc<Notify>, 
    pub server_receiver:    mpsc::Receiver<ComponentMessage>,
    pub client_sender_1:    mpsc::Sender<ComponentMessage>,
    pub client_sender_2:    mpsc::Sender<ComponentMessage>,
}

impl Component {
    pub fn create_component(status: StdArc<AtomicUsize>, 
                            status_notify: StdArc<Notify>, 
                            server_receiver: mpsc::Receiver<ComponentMessage>, 
                            client_sender_1: mpsc::Sender<ComponentMessage>, 
                            client_sender_2:mpsc::Sender<ComponentMessage>) -> Self {
        Self {
            status,
            status_notify,
            server_receiver,
            client_sender_1,
            client_sender_2
        }
    }
}
