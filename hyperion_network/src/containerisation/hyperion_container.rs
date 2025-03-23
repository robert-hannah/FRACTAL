// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::atomic::AtomicUsize;
use std::sync::Arc as StdArc;
use std::fmt::Debug;

// Package
use tokio::sync::{mpsc, Notify};
use tokio::time::{sleep, Duration};
// use tokio::task;
use serde::de::DeserializeOwned;

// Local
use crate::messages::client_broker_message::ClientBrokerMessage;
use crate::containerisation::client_broker::ClientBroker;
use crate::containerisation::traits::{LogLevel, ContainerIdentidy};


// C is the config needed to build the Component
// T is the primary message type
pub struct HyperionContainer<C, T> 
{
    component_config:       StdArc<C>,
    container_state:        StdArc<AtomicUsize>, 
    container_state_notify: StdArc<Notify>, 
    client_broker:          ClientBroker<T>,
    component_in_tx:        mpsc::Sender<T>,
    component_out_rx:       mpsc::Receiver<ClientBrokerMessage<T>>,
    main_rx:                mpsc::Receiver<T>,
    server_rx:              mpsc::Receiver<T>
}

impl<C, T> HyperionContainer<C, T> 
where 
C: Debug + Send + 'static + DeserializeOwned + Sync + LogLevel + ContainerIdentidy,
T: Send + 'static
{
    pub fn create(component_config: StdArc<C>, container_state: StdArc<AtomicUsize>, container_state_notify: StdArc<Notify>, client_broker: ClientBroker<T>, 
        component_in_tx: mpsc::Sender<T>, component_out_rx: mpsc::Receiver<ClientBrokerMessage<T>>, main_rx: mpsc::Receiver<T>, server_rx: mpsc::Receiver<T>) 
        -> Self {
        Self {
            component_config,  // To allow for Container to restart Component if needed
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
        log::info!("Starting Hyperion Container...");

        // let join_handle = self.start_component();

        log::debug!("Hyperion Container is running!");

        // Simulate container running other tasks (e.g., message handling)
        loop {
            sleep(Duration::from_secs(5)).await;
            log::debug!("Hyperion Container heartbeat");
        }
    }

    // pub fn start_component(&self) -> task::JoinHandle<()>{
    //     // Spawn the component's run() method as a separate Tokio task
    //     let component_task: task::JoinHandle<()> = {
    //         let component_copy = self.component.clone(); 
    //         task::spawn(async move {
    //             log::info!("Component task started.");
    //             component_copy.run().await;
    //             log::warn!("Component task finished unexpectedly.");
    //         })
    //     };
    //     component_task
    // }
}
