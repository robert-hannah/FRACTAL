// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT2
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2024 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------
//   MEMBER OF HYPERION COMPONENT NETWORK
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::atomic::{Ordering, AtomicUsize};
use std::sync::Arc as StdArc;

// Package
use colored::Colorize;
use tokio::sync::{mpsc, Notify};
use tokio::task;


// Local
use crate::utilities::load_animation::load_animation;
use crate::utilities::boilerplate::write_boilerplate;
use crate::containerisation::component_topologies::{MC_TOPOLOGY, TC_TOPOLOGY, TE_TOPOLOGY};
use crate::containerisation::component::Component;
use crate::containerisation::component_state::ComponentState;
use crate::containerisation::component_shutdown;
use crate::communications::client::Client;
use crate::communications::server::Server;


pub async fn initialise_container(module_name: &str) -> Component {
    let topology = match module_name {
        "MissionControl"    => &MC_TOPOLOGY,
        "TradeController"   => &TC_TOPOLOGY,
        "TradeEngine"       => &TE_TOPOLOGY,
        _ => panic!("Unknown module name: {}", module_name)
    };

    // Create all states and comms channels
    let component_state = StdArc::new(AtomicUsize::new(ComponentState::Running as usize));
    let component_state_notify = StdArc::new(Notify::new());

    let component_state_clone = component_state.clone();
    let component_state_notify_clone = component_state_notify.clone();

    let component_state_server_clone = component_state.clone();
    let component_state_notify_server_clone = component_state_notify.clone();

    let component_state_client_1_clone = component_state.clone();
    let component_state_notify_client_1_clone = component_state_notify.clone();

    let component_state_client_2_clone = component_state.clone();
    let component_state_notify_client_2_clone = component_state_notify.clone();

    // Create a channel for communication between tasks with buffer of 16
    let (client_tx_1, client_rx_1) = mpsc::channel(16);
    let (client_tx_2, client_rx_2) = mpsc::channel(16);
    let (server_tx, server_rx) = mpsc::channel(16);

    // Boilerplate
    write_boilerplate(topology.get("version").unwrap()).await;

    // Spawn a task to listen for shutdown signals (e.g., Ctrl+C)
    task::spawn(async move {
        component_shutdown::listen_for_component_shutdown(component_state_clone, component_state_notify_clone).await;
    });

    // Run server
    task::spawn(async move {
        Server::new(topology.get("server_address").unwrap().to_string(), server_tx, component_state_server_clone, component_state_notify_server_clone).run().await;
    });

    // Component initialising...
    let loading_text = ["Initialising ", module_name, "..."].concat().to_string();
    let loading_result = "DONE".green();
    load_animation(&loading_text, &loading_result).await;

    // Run client 1 connection
    task::spawn(async move {
        Client::new(topology.get("connection_1_address").unwrap().to_string(), client_rx_1, component_state_client_1_clone, component_state_notify_client_1_clone).run().await;
    });

    // Run client 2 connection
    task::spawn(async move {
        Client::new(topology.get("connection_2_address").unwrap().to_string(), client_rx_2, component_state_client_2_clone, component_state_notify_client_2_clone).run().await;
    });

    // Add RequestComms message to client 1 and 2 sender channels - this just seems unnecessarily convoluted now...
    // let comms_request = ComponentMessage::CommunicationRequestMsg(CR::RequestCommunication);
    // client_tx_1.try_send(comms_request.clone()).expect("Couldn't send comms request to Client1");
    // client_tx_2.try_send(comms_request.clone()).expect("Couldn't send comms request to Client2");

    // Print client 1 connection result
    connection_status(topology.get("connection_1_name").unwrap(), component_state.clone()).await;
    
    // Print client 2 connection result
    connection_status(topology.get("connection_2_name").unwrap(), component_state.clone()).await;
    
    println!("\n");

    // Create component handle and exit
    Component::create_component(component_state, component_state_notify, server_rx, client_tx_1, client_tx_2)
}

async fn connection_status(connection_name: &str, component_state: StdArc<AtomicUsize>) {
    // TODO: Add actual connection logic here
    // Component load animation
    let loading_text = ["Waiting for ", connection_name, " connection..."].concat().to_string();

    let loading_result = match ComponentState::from(component_state.load(Ordering::SeqCst)) {
        ComponentState::Running => "CONNECTION SUCCESSFUL".green(),
        ComponentState::ShuttingDown => "UNCONNECTION SUCCESSFUL".red(),
        ComponentState::Closed => "UNCONNECTION SUCCESSFUL".red(),
    };
    load_animation(&loading_text, &loading_result).await;
}
