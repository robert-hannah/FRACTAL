// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::atomic::AtomicUsize;
use std::sync::Arc as StdArc;

// Package
use tokio::sync::{mpsc, Notify};
use tokio::time::{sleep, Duration};
// use tokio::task;

// Local
use crate::messages::client_broker_message::ClientBrokerMessage;
use crate::containerisation::client_broker::ClientBroker;
use crate::containerisation::traits::Run;


// A is the component type
// T is the primary message type
pub struct HyperionContainer<A, T> {
    component:              A,
    container_state:        StdArc<AtomicUsize>, 
    container_state_notify: StdArc<Notify>, 
    client_broker:          ClientBroker<T>,
    component_in_tx:        mpsc::Sender<T>,
    component_out_rx:       mpsc::Receiver<ClientBrokerMessage<T>>,
    main_rx:                mpsc::Receiver<T>,
    server_rx:              mpsc::Receiver<T>
}

impl<A, T> HyperionContainer<A, T> 
where 
A: Run + Send + Sync + 'static
{
    pub fn create(component: A, container_state: StdArc<AtomicUsize>, container_state_notify: StdArc<Notify>, client_broker: ClientBroker<T>, component_in_tx: mpsc::Sender<T>, 
        component_out_rx: mpsc::Receiver<ClientBrokerMessage<T>>, main_rx: mpsc::Receiver<T>, server_rx: mpsc::Receiver<T>) -> Self {
        Self {
            component,
            container_state,
            container_state_notify,
            client_broker,
            component_in_tx,
            component_out_rx,
            main_rx,
            server_rx
        }
    }

    pub async fn run(&self) {
        // Spawn the component task         TODO: How to track component state? What if component crashes?
        // task::spawn(async move {
        //     self.component.clone().run().await;
        // });

        log::debug!("Hyperion Container is running!");
        sleep(Duration::from_secs(1)).await;
    }
}
