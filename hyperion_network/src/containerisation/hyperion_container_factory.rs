// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::atomic::{Ordering, AtomicUsize};
use std::sync::Arc as StdArc;
use std::fs;

// Package
// use common::utilities::boilerplate::write_boilerplate;
// use colored::Colorize;
use tokio::sync::{mpsc, Notify};
use tokio::task;
use serde_xml_rs::from_str;

// Local
use crate::containerisation::hyperion_container::HyperionContainer;
use crate::containerisation::container_state::ContainerState;
use crate::network::network_topology::NetworkTopology;
use crate::containerisation::traits::{Initialisable, Run};


// T is HyperionContainer message type template
// C is an StdArc instance of a populated config struct - specific to the component
// A is the component struct template - must implement Initialisable trait
pub async fn create<T, C, A>(config: StdArc<C>) -> HyperionContainer<T>
where
    A: Initialisable<Config = C, Message = T> + Run + Send + 'static,
    T: Send + 'static,
    C: Send + Sync + 'static,
{

    // Build component via config
    let (comp_tx_in, comp_rx_in) = mpsc::channel::<T>(32); // Asynchronous channel with buffer sizing
    let (comp_tx_out, mut comp_rx_out) = mpsc::channel::<T>(32);
    let component = A::init(config, comp_rx_in, comp_tx_out);

    // Spawn the component task
    task::spawn(async move {
        component.run().await;
    });

    // TODO: How to track component state? What if it crashes lol

    // Read network config
    let xml_content = fs::read_to_string("../config/network.xml").expect("Failed to read XML file");
    let network_topology: NetworkTopology = from_str(&xml_content).expect("Failed to parse XML");
    println!("{:#?}", network_topology);

    // Start Server

    // Boilerplate

    // Major comms

    // Minor comms

    // Return container

    // Create all states and comms channels
    let component_state = StdArc::new(AtomicUsize::new(ContainerState::DeadComponent as usize));
    let component_state_notify = StdArc::new(Notify::new());

    // let component_state_clone = component_state.clone();
    // let component_state_notify_clone = component_state_notify.clone();

    // let component_state_server_clone = component_state.clone();
    // let component_state_notify_server_clone = component_state_notify.clone();

    // let component_state_client_1_clone = component_state.clone();
    // let component_state_notify_client_1_clone = component_state_notify.clone();

    // Create a channel for communication between tasks with buffer of 16
    let (client_tx_1, client_rx_1) = mpsc::channel(16);
    let (server_tx, server_rx) = mpsc::channel(16);

    // TODO: Put in startup procedure Boilerplate
    // write_boilerplate(topology.get("version").unwrap()).await;

    // Spawn a task to listen for shutdown signals (e.g., Ctrl+C)
    // task::spawn(async move {
    //     component_shutdown::listen_for_component_shutdown(component_state_clone, component_state_notify_clone).await;
    // });

    // // Run server
    // task::spawn(async move {
    //     Server::new(network_topology.server_address, server_tx, component_state_server_clone, component_state_notify_server_clone).run().await;
    // });

    // // TODO: Put in startup procedure Boilerplate
    // // Component initialising...
    // // let loading_text = ["Initialising ", module_name, "..."].concat().to_string();
    // // let loading_result = "DONE".green();
    // // load_animation(&loading_text, &loading_result).await;

    // // THIS IS DONE IN WRONG ORDER SO WE DON'T LOSE NETWORK CONNECTIONS
    // // Print client 1 connection result

    // // Run client 1 connection
    // task::spawn(async move {
    //     // This is bad lol - fix this
    //     Client::new(&network_topology.major_connections.get(0).unwrap().address, 
    //                 client_rx_1, 
    //                 component_state_client_1_clone, 
    //                 component_state_notify_client_1_clone
    //             ).run().await;
    // });

    // // Add RequestComms message to client 1 and 2 sender channels - this just seems unnecessarily convoluted now...
    // // let comms_request = ComponentMessage::CommunicationRequestMsg(CR::RequestCommunication);
    // // client_tx_1.try_send(comms_request.clone()).expect("Couldn't send comms request to Client1");
    // // client_tx_2.try_send(comms_request.clone()).expect("Couldn't send comms request to Client2");
    
    // println!("\n");

    // // Create component handle and exit
    HyperionContainer::<T>::create(component_state, component_state_notify, server_rx, client_tx_1)
}

// // this shouodl be printed/communicated by the client I guess
// async fn connection_status(connection_name: &str, component_state: StdArc<AtomicUsize>) {
//     // TODO: Add actual connection logic here
//     // Component load animation
//     let loading_text = ["Waiting for ", connection_name, " connection..."].concat().to_string();

//     let loading_result = match ComponentState::from(component_state.load(Ordering::SeqCst)) {
//         ComponentState::Running => "CONNECTION SUCCESSFUL".green(),
//         ComponentState::ShuttingDown => "UNCONNECTION SUCCESSFUL".red(),
//         ComponentState::Dead => "UNCONNECTION SUCCESSFUL".red(),
//     };
//     load_animation(&loading_text, &loading_result).await;
// }
