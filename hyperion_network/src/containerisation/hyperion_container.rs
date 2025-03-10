// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::atomic::AtomicUsize;
use std::sync::Arc as StdArc;

// Package
use tokio::sync::{mpsc, Notify};


pub struct HyperionContainer<T> {
    pub status:             StdArc<AtomicUsize>, 
    pub status_notify:      StdArc<Notify>, 
    // Also component
    pub server_receiver:    mpsc::Receiver<T>,   // I guess these should go into the component
    pub client_sender_1:    mpsc::Sender<T>
}

impl<T> HyperionContainer<T> {
    pub fn create(status: StdArc<AtomicUsize>, 
                            status_notify: StdArc<Notify>, 
                            server_receiver: mpsc::Receiver<T>, 
                            client_sender_1: mpsc::Sender<T>
                        ) -> Self {
        Self {
            status,
            status_notify,
            server_receiver,
            client_sender_1,
        }
    }
}
