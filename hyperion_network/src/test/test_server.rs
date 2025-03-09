// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// cargo test -- --nocapture

#![allow(unused_imports)]

// Standard
use std::sync::atomic::{Ordering, AtomicUsize};
use std::sync::Arc as StdArc;
use std::time::Instant;

// Package
use tokio::{sync::{mpsc, Notify}, time::timeout};
use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::{sleep, Duration};
use tokio::task::JoinSet;
use serde::{Serialize, de::DeserializeOwned};

use crate::containerisation::container_state::ContainerState;
// Local
use crate::test::mock_container_message::ContainerMessage;
use crate::network::server::Server;

// Constants
const _SERVER_ADDR: &str = "127.0.0.1:8081";
const _SERVER_ADDR2: &str = "127.0.0.1:8082"; 
const _CLIENT_COUNT: usize = 100;  // Number of concurrent clients


// Simulates a client connecting and sending a message
async fn _client_task(id: usize) {
    // Send a test message
    let message = ContainerMessage::ContainerDirectiveMsg(crate::messages::container_directive::ContainerDirective::Heartbeat);
    let bytes = crate::network::serialiser::serialise_message(&message).expect("Message serialisation failed");

    match TcpStream::connect(_SERVER_ADDR).await {
        Ok(mut stream) => {
            match stream.write_all(&bytes).await {
                Ok(_) => {
                    log::debug!("Message sent to server! ID: {}", id);
                }
                Err(e) => {
                    log::error!("Failed to send message: {:?} ID: {}", e, id);
                }
            }
        }
        Err(e) => {
            eprintln!("Jobs fucked: {:?} ID: {}", e, id);
        }
    }
    println!("Client {} sent: {:?}", id, message);
}


#[tokio::test]
async fn test_server_high_loading() {
    // Prepare the server
    let (server_tx, rx) = mpsc::channel::<ContainerMessage>(_CLIENT_COUNT + 10);
    let container_state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let container_state_notify = StdArc::new(Notify::new());
    let arc_server = Server::new(_SERVER_ADDR.to_string(), server_tx, container_state, container_state_notify);

    // Spawn the server
    tokio::spawn(async move {
        if let Err(e) = Server::run(arc_server).await {
            eprintln!("Server error: {:?}", e);
        }
    });

    // Wait a moment to ensure the server is ready before clients connect
    tokio::time::sleep(Duration::from_secs(1)).await;

    let mut handles = Vec::new();
    let start_time = Instant::now();

    // Spawn client tasks
    for i in 0.._CLIENT_COUNT {
        handles.push(tokio::spawn(async move {
            _client_task(i).await;
        }));
    }

    // Wait a moment to ensure all clients have sent messages
    tokio::time::sleep(Duration::from_secs(5)).await;

    let duration = start_time.elapsed();
    println!("Server strain test completed in {:?}", duration);

    // Pass condition: ensure all clients completed successfully
    assert_eq!(rx.len(), _CLIENT_COUNT, "Some clients failed to complete.");
}


#[tokio::test]
async fn test_server_shutdown_command() {
    // Prepare the server
    let (server_tx, _rx) = mpsc::channel::<ContainerMessage>(_CLIENT_COUNT + 10);
    let container_state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let container_state_clone = container_state.clone();
    let container_state_notify = StdArc::new(Notify::new());
    let container_state_notify_clone = container_state_notify.clone();
    let arc_server = Server::new(_SERVER_ADDR2.to_string(), server_tx, container_state, container_state_notify);
    
    // Spawn the server
    let server_handle = tokio::spawn(async move {
        if let Err(e) = Server::run(arc_server).await {
            panic!("Server error: {:?}", e);  // Fails the test
        }
    });

    // Wait for server to start (use Notify instead of sleep)
    tokio::time::sleep(Duration::from_millis(500)).await;  // Only to give some startup time

    // Send a shutdown command to the server
    container_state_clone.store(ContainerState::ShuttingDown as usize, Ordering::SeqCst);
    container_state_notify_clone.notify_waiters();

    // Wait for the server to shut down (use a loop to poll the state)
    for _ in 0..10 {
        if container_state_clone.load(Ordering::SeqCst) == ContainerState::Closed as usize {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    // Assert that the server has shut down
    assert_eq!(
        container_state_clone.load(Ordering::SeqCst),
        ContainerState::Closed as usize,
        "Server did not transition to Stopped state"
    );

    // Ensure the server task has exited
    assert!(server_handle.await.is_ok(), "Server task did not terminate cleanly");
}


#[tokio::test]
async fn test_server_does_not_blow_up_on_invaid_message_deserialisation() {
    // // Prepare the server
    // let (server_tx, _rx) = mpsc::channel::<ContainerMessage>(10);
    // let container_state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    // let container_state_notify = StdArc::new(Notify::new());
    // let arc_server = Server::new(_SERVER_ADDR.to_string(), server_tx, container_state, container_state_notify);

    // // Spawn the server
    // tokio::spawn(async move {
    //     if let Err(e) = Server::run(arc_server).await {
    //         eprintln!("Server error: {:?}", e);
    //     }
    // });

    // // Wait for server to start
    // tokio::time::sleep(Duration::from_millis(500)).await;

    // // Send an invalid message
    // let invalid_bytes = vec![0xFF, 0xFF, 0xFF, 0xFF];
    // if let Ok(mut stream) = TcpStream::connect(_SERVER_ADDR).await {
    //     let _ = stream.write_all(&invalid_bytes).await;
    // }

    // // Give the server time to process the invalid message
    // tokio::time::sleep(Duration::from_millis(500)).await;

    // // If the server did not panic or crash, the test passes
    // assert!(true, "Server handled invalid message without crashing");
}


#[tokio::test]
async fn test_server_can_handle_clients_connecting_and_disconnecting() {
    // // Prepare the server
    // let (server_tx, _rx) = mpsc::channel::<ContainerMessage>(10);
    // let container_state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    // let container_state_notify = StdArc::new(Notify::new());
    // let arc_server = Server::new(_SERVER_ADDR.to_string(), server_tx, container_state, container_state_notify);

    // // Spawn the server
    // tokio::spawn(async move {
    //     if let Err(e) = Server::run(arc_server).await {
    //         eprintln!("Server error: {:?}", e);
    //     }
    // });

    // // Wait for server to start
    // tokio::time::sleep(Duration::from_millis(500)).await;

    // let mut handles = Vec::new();

    // for _ in 0..10 {
    //     handles.push(tokio::spawn(async {
    //         if let Ok(mut stream) = TcpStream::connect(_SERVER_ADDR).await {
    //             let _ = stream.shutdown().await;
    //         }
    //     }));
    // }

    // // Wait for all clients to connect and disconnect
    // for handle in handles {
    //     let _ = handle.await;
    // }

    // // If server is still responsive, the test passes
    // assert!(true, "Server handled client connections and disconnections successfully");
}
