// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;
use std::sync::{Arc as StdArc, atomic::AtomicUsize};
use std::fmt::Debug;

// Package
use tokio::sync::{mpsc, Notify};
use tokio::task::JoinSet;
use serde::Serialize;

// Local
use crate::messages::client_broker_message::ClientBrokerMessage;
use crate::network::network_topology::{Connection, NetworkTopology};
use crate::network::client::Client;


pub struct ClientBroker<T> {
    // network_topology:           StdArc<NetworkTopology>,        // TODO: Use this to restart connections?
    client_senders:             HashMap<String, mpsc::Sender<T>>,  // TODO: Make this not a hash map
    client_threads:             JoinSet<()>
}

// TODO: Check client state for restart when needed
// TODO: Actual broker part

impl<T> ClientBroker<T> 
where T: Clone + Serialize + Debug + Send + 'static
{
    pub fn init(network_topology: StdArc<NetworkTopology>, container_status: StdArc<AtomicUsize>, container_status_notify: StdArc<Notify>) -> Self
    {
        let mut client_senders = HashMap::new();
        let mut client_threads= JoinSet::new();

        // Gather all connections
        let connections: Vec<Connection> = network_topology
            .major_connections
            .connection
            .iter()
            .chain(network_topology.minor_connections.connection.iter())
            .cloned()  // Clone connections so we don't borrow network_topology
            .collect();

        // Create clients from connections
        for conn in connections {
            let (client_tx, client_rx) = mpsc::channel::<T>(32);
            client_senders.insert(conn.name.clone(), client_tx);

            // Create and spawn the client on a new thread
            let container_status_clone = container_status.clone();
            let container_status_notify_clone = container_status_notify.clone();
            let client = Client::new(
                conn.name.clone(),
                conn.address.clone(),
                client_rx,
                container_status_clone,
                container_status_notify_clone,
                5
            );

            client_threads.spawn(async move {
                if let Err(e) = client.run().await {
                    log::error!("Client {} encountered an error: {:?}", conn.name, e);
                }
            });
        }

        Self {
            client_senders,
            client_threads
        }
    }


    pub fn handle_message(&self, message: ClientBrokerMessage<T>) {
        if let Some(sender) = self.client_senders.get(&message.target_client) {
            if let Err(e) = sender.try_send(message.message) {
                log::warn!("Failed to send message to {}: {:?}", message.target_client, e);
            }
        } else {
            log::error!("Unknown TargetClient: {}", message.target_client);
        }
    }


    pub async fn shutdown(&mut self) {
        // Gracefully shut down clients
        while self.client_threads.join_next().await.is_some() {}   
        self.client_senders.clear(); // Drop all senders explicitly
        log::info!("ClientBroker has closed all Clients");
    }
}


impl<T> Drop for ClientBroker<T> {
    fn drop(&mut self) {
        log::info!("ClientBroker is shutting down");
    }
}
