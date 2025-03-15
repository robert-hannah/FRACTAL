// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::{atomic::AtomicUsize, Arc as StdArc};
use std::fmt::Debug;
use std::str::FromStr;
use std::path::PathBuf;
use std::fs;

// Package
// use common::utilities::boilerplate::write_boilerplate;
// use colored::Colorize;
use tokio::sync::{mpsc, Notify};
use log::LevelFilter;
use serde::{Serialize, de::DeserializeOwned};

// Local
use crate::containerisation::hyperion_container::HyperionContainer;
use crate::containerisation::client_broker::ClientBroker;
use crate::containerisation::container_state::ContainerState;
use crate::containerisation::traits::{Initialisable, Run, LogLevel, ContainerIdentidy};
use crate::network::network_topology::NetworkTopology;
use crate::network::server::Server;
use crate::messages::client_broker_message::ClientBrokerMessage;
use crate::utilities::logger::initialise_logger;
use crate::utilities::load_config;


// A is the HyperionContainer Component template - must implement Initialisable trait
// C is an StdArc instance of a populated config struct - specific to the component
// T is primary Component message type
pub async fn create<A, C, T>(main_rx: mpsc::Receiver<T>, config_path_str: &str, network_topology_path_str: &str) -> HyperionContainer<A, T>
where
    A: Initialisable<Config = C, Message = T> + Run + Send + 'static + Sync,
    C: Debug + Send + 'static + LogLevel + ContainerIdentidy + DeserializeOwned + Sync,
    T: Debug + Send + 'static + Clone + Serialize + DeserializeOwned + Sync 
{
    // Read Component and network configs
    let config_path: PathBuf = fs::canonicalize(config_path_str).expect("Could not create path for component config");
    let config: StdArc<C> = load_config::load_config::<C>(config_path).expect("Component config could not be loaded");
    let network_topology_path = fs::canonicalize(network_topology_path_str).expect("Could not create path for network config");
    let network_topology: StdArc<NetworkTopology> = load_config::load_config::<NetworkTopology>(network_topology_path).expect("Component config could not be loaded");
    // println!("\n{:?}\n{:?}\n", config, network_config);

    // Initialise logger
    initialise_logger(Some(LevelFilter::from_str(config.log_level()).unwrap_or(LevelFilter::Info))).unwrap();

    // Boilerplate                      TODO: This can be better
    for (key, value) in config.container_identity().iter() {
        log::info!("{}: {}", key, value);
    }

    // Create container status and notify
    let container_state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let container_state_notify = StdArc::new(Notify::new());

    // Initialise component with config
    let (component_in_tx, component_in_rx) = mpsc::channel::<T>(32); // Asynchronous channel with buffer sizing
    let (component_out_tx, component_out_rx) = mpsc::channel::<ClientBrokerMessage<T>>(32);
    let component = A::init(config, component_in_rx, component_out_tx);

    // Start Server
    let (server_tx, server_rx) = mpsc::channel::<T>(32);
    let arc_server = Server::new(network_topology.server_address.clone(), server_tx, container_state.clone(), container_state_notify.clone());
            // Spawn the component task         TODO: How to track component state? What if component crashes?
        // task::spawn(async move {
        //     self.component.run().await;
        // });
    Server::run(arc_server).await;              // TODO: How to do this? Where to do this? Handle error response? Run before clients!

    // Init client broker
    let client_broker: ClientBroker<T> = ClientBroker::init(network_topology, container_state.clone(), container_state_notify.clone());

    // Using previous elements, build HyperionContainer
    HyperionContainer::<A, T>::create(
        component, 
        container_state, 
        container_state_notify, 
        client_broker,
        component_in_tx,
        component_out_rx,
        main_rx,
        server_rx
    )
}
