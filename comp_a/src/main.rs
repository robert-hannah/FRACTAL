// -----------------------------------------------------------------------------------------------------------------
// Test Component A
// -----------------------------------------------------------------------------------------------------------------

// Constants
const MODULE_NAME: &str = "TradeController";

// Standard
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc as StdArc;

// Package
use hyperion_network::containerisation::initialise_container::initialise_container;
use hyperion_network::messages::component_message::ComponentMessage;
use hyperion_network::messages::communication_request::CommunicationRequest;
use hyperion_network::containerisation::component_state::ComponentState;
use hyperion_network::containerisation::component::Component;
use hyperion_network::containerisation::component_heartbeat::run_component_heartbeat;
use common::utilities::logger::initialise_logger;

use tokio::sync::Notify;
use tokio::time::{sleep, Duration};
use tokio::task;


#[tokio::main]
async fn main() {
    initialise_logger().unwrap();
    let mut component: Component = initialise_container(MODULE_NAME).await;

    let status_clone = component.status.clone();
    let client_1_sender_clone = component.client_sender_1.clone();
    task::spawn(async move {
        run_component_heartbeat(status_clone, client_1_sender_clone, MODULE_NAME).await;
    });

    // MAIN LOOP: handle messages from the server
    loop {
        if ComponentState::from(component.status.load(Ordering::SeqCst)) == ComponentState::Closed {
            log::debug!("TradeController shutdown complete.");
            break;
        }

        tokio::select! {
            Some(msg) = component.server_receiver.recv() => handle_server_message(msg, component.status.clone(), component.status_notify.clone()).await,
            // Non-blocking sleep to prevent busy waiting
            _ = sleep(Duration::from_millis(10)) => {
                // Do nothing, just keep the loop going
            },
        }
    }
}

// Function to handle server responses
async fn handle_server_message(msg: ComponentMessage, component_state: StdArc<AtomicUsize>, component_state_notify: StdArc<Notify>) {
    match msg {
        ComponentMessage::CommunicationRequestMsg(ref crm) => {
            if let CommunicationRequest::CommunicationTerminated = crm {
                log::debug!("Shutdown signal received");
                component_state.store(ComponentState::ShuttingDown as usize, Ordering::SeqCst);
                component_state_notify.notify_one(); // Notify threads that comp state has changed
                sleep(Duration::from_secs(5)).await;
                component_state.store(ComponentState::Closed as usize, Ordering::SeqCst);
            } else {
                log::info!("Message recieved: {:?}", msg)
            }
        },
        _ => log::info!("Message recieved: {:?}", msg)
    }
}
