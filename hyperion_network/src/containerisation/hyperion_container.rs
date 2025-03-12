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
use tokio::time::{sleep, Duration};

// Local
use crate::messages::client_broker_message::ClientBrokerMessage;


// A is the component type
// T is the primary message type
pub struct HyperionContainer<A, T> {
    component:          A,
    status:             StdArc<AtomicUsize>, 
    status_notify:      StdArc<Notify>, 
    client_broker_tx:   mpsc::Sender<ClientBrokerMessage<T>>,
    component_in_tx:    mpsc::Sender<T>,
    component_out_rx:   mpsc::Receiver<ClientBrokerMessage<T>>,
    main_rx:            mpsc::Receiver<T>,
    server_rx:          mpsc::Receiver<T>
}

impl<A, T> HyperionContainer<A, T> {
    pub fn create(component: A, status: StdArc<AtomicUsize>, status_notify: StdArc<Notify>, 
        client_broker_tx: mpsc::Sender<ClientBrokerMessage<T>>, component_in_tx: mpsc::Sender<T>, 
        component_out_rx: mpsc::Receiver<ClientBrokerMessage<T>>, main_rx: mpsc::Receiver<T>, server_rx: mpsc::Receiver<T>) -> Self {
        Self {
            component,
            status,
            status_notify,
            client_broker_tx,
            component_in_tx,
            component_out_rx,
            main_rx,
            server_rx
        }
    }

    pub async fn run(&self) {
        log::debug!("Hyperion Container is running!");
        sleep(Duration::from_secs(1)).await;
    }
}
