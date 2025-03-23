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
use tokio::task;
use tokio::sync::{mpsc, Notify};
use tokio::time::{Duration, sleep};
use log::LevelFilter;
use serde::{Serialize, de::DeserializeOwned};

// Local
use crate::containerisation::hyperion_container::HyperionContainer;
use crate::containerisation::client_broker::ClientBroker;
use crate::containerisation::container_state::ContainerState;
use crate::containerisation::traits::{Initialisable, Run, LogLevel, ContainerIdentidy};
use crate::data_management::logging_service::initialise_logger;
// use crate::data_management::console::Console;
use crate::messages::client_broker_message::ClientBrokerMessage;
use crate::network::network_topology::NetworkTopology;
use crate::network::server::Server;
use crate::utilities::load_config;


// A is the HyperionContainer Component template - must implement Initialisable trait
// C is an StdArc instance of a populated config struct - specific to the component
// T is primary Component message type
pub async fn create<A, C, T>(main_rx: mpsc::Receiver<T>, config_path_str: &str, network_topology_path_str: &str) -> HyperionContainer<C, T>
where
    A: Initialisable<Config = C, Message = T> + Run + Send + 'static + Sync,
    C: Debug + Send + 'static + DeserializeOwned + Sync + LogLevel + ContainerIdentidy,
    T: Debug + Send + 'static + DeserializeOwned + Sync + Clone + Serialize 
{
    // Read Component and network configs
    let config_path: PathBuf = fs::canonicalize(config_path_str).expect("Could not create path for component config");
    let component_config: StdArc<C> = load_config::load_config::<C>(config_path).expect("Component config could not be loaded");
    let network_topology_path = fs::canonicalize(network_topology_path_str).expect("Could not create path for network config");
    let network_topology: StdArc<NetworkTopology> = load_config::load_config::<NetworkTopology>(network_topology_path).expect("Component config could not be loaded");
    // println!("\n{:?}\n{:?}\n", config, network_config);

    // Initialise logger
    initialise_logger(Some(LevelFilter::from_str(component_config.log_level()).unwrap_or(LevelFilter::Info))).unwrap();

    // Create container status and notify
    let container_state: StdArc<AtomicUsize> = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let container_state_notify: StdArc<Notify> = StdArc::new(Notify::new());

    // Initialise console
    // Temporary startup printout
    for (key, value) in component_config.container_identity().iter() {
        log::info!("{}: {}", key, value);
    }
    // let mut console = Console::new(network_topology.clone(), container_state.clone(), container_state_notify.clone(), console_rx);
    // task::spawn(async move {
    //     if let Err(e) = console.run_console().await {
    //         log::error!("Console encountered an error: {:?}", e);
    //     }
    // });

    // Initialise component - Ensure component can build without errors first before starting comms
    let (component_in_tx, component_in_rx) = mpsc::channel::<T>(32);
    let (component_out_tx, component_out_rx) = mpsc::channel::<ClientBrokerMessage<T>>(32);
    let component: A = A::init(component_config.clone(), component_in_rx, component_out_tx);

    // Initialise and run Server
    let (server_tx, server_rx) = mpsc::channel::<T>(32);
    let arc_server: StdArc<Server<T>> = Server::new(network_topology.server_address.clone(), 
                                                    server_tx, 
                                                    container_state.clone(), 
                                                    container_state_notify.clone());
    task::spawn(async move {
        // No need to handle return as Server will set state to shutdown if it fails
        if let Err(e) = Server::run(arc_server).await {
            log::error!("Server encountered an error: {:?}", e);
        }
    });

    // Allow time for server to stabilise
    sleep(Duration::from_secs(2)).await;

    // Initialise and run client broker
    let client_broker: ClientBroker<T> = ClientBroker::init(network_topology, 
                                                            container_state.clone(), 
                                                            container_state_notify.clone());

    // Allow time for client(s) to stabilise
    sleep(Duration::from_secs(2)).await;

    // Run Component
    task::spawn(component.run());

    // Using previous elements, build HyperionContainer
    HyperionContainer::<C, T>::create(
        component_config, 
        container_state, 
        container_state_notify, 
        client_broker,
        component_in_tx,
        component_out_rx,
        main_rx,
        server_rx
    )
}
