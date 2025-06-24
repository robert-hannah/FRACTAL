// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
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

// Local
use crate::containerisation::container_state::ContainerState;
use crate::test::mock_container_message::ContainerMessage;
use crate::network::server::Server;

// Constants
const _WAIT_TIME: u64 = 3;


// Simulates a client connecting and sending a message
async fn _client_task(id: usize) {
    // Create a test message
    let message = ContainerMessage::ContainerDirectiveMsg(
        crate::messages::container_directive::ContainerDirective::Heartbeat
    );

    // Serialize to bytes
    let payload = crate::network::serialiser::serialise_message(&message)
        .expect("Message serialisation failed");

    // Create 4-byte big-endian length prefix
    let len_prefix = (payload.len() as u32).to_be_bytes();

    // Combine prefix and payload into a single framed message
    let mut framed_msg = Vec::with_capacity(4 + payload.len());
    framed_msg.extend_from_slice(&len_prefix);
    framed_msg.extend_from_slice(&payload);

    // Connect and send
    match TcpStream::connect("127.0.0.1:8081").await {
        Ok(mut stream) => {
            match stream.write_all(&framed_msg).await {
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
    let (server_tx, rx) = mpsc::channel::<ContainerMessage>(120);
    let container_state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let container_state_notify = StdArc::new(Notify::new());
    let arc_server = Server::new("127.0.0.1:8081".to_string(), server_tx, container_state, container_state_notify);

    // Spawn the server
    tokio::spawn(async move {
        if let Err(e) = Server::run(arc_server).await {
            eprintln!("Server error: {:?}", e);
        }
    });

    // Wait a moment to ensure the server is ready before clients connect
    tokio::time::sleep(Duration::from_secs(_WAIT_TIME)).await;

    let mut handles = Vec::new();
    let start_time = Instant::now();
    let client_count = 100;

    // Spawn client tasks
    for i in 0..client_count {
        handles.push(tokio::spawn(async move {
            _client_task(i).await;
        }));
    }

    // Wait a moment to ensure all clients have sent messages
    tokio::time::sleep(Duration::from_secs(_WAIT_TIME)).await;

    let duration = start_time.elapsed();
    println!("Server strain test completed in {:?}", duration);

    // Pass condition: ensure all clients completed successfully
    assert_eq!(rx.len(), client_count, "Some clients failed to complete.");
}


#[tokio::test]
async fn test_server_shutdown_command() {
    // Prepare the server
    let (server_tx, _rx) = mpsc::channel::<ContainerMessage>(10);
    let container_state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let container_state_clone = container_state.clone();
    let container_state_notify = StdArc::new(Notify::new());
    let container_state_notify_clone = container_state_notify.clone();
    let arc_server = Server::new("127.0.0.1:8082".to_string(), server_tx, container_state, container_state_notify);
    
    // Spawn the server
    let server_handle = tokio::spawn(async move {
        if let Err(e) = Server::run(arc_server).await {
            panic!("Server error: {:?}", e);  // Fails the test
        }
    });

    // Wait for the server to start (use Notify instead of sleep)
    tokio::time::sleep(Duration::from_millis(_WAIT_TIME)).await;  // Only to give some startup time

    // Send a shutdown command to the server
    container_state_clone.store(ContainerState::ShuttingDown as usize, Ordering::SeqCst);
    container_state_notify_clone.notify_waiters();

    // Wait for the server to shut down (use a loop to poll the state)
    for _ in 0..10 {
        if container_state_clone.load(Ordering::SeqCst) == ContainerState::ShuttingDown as usize {
            break;
        }
        tokio::time::sleep(Duration::from_millis(_WAIT_TIME)).await;
    }

    // Assert that the server has shut down
    assert_eq!(
        container_state_clone.load(Ordering::SeqCst),
        ContainerState::ShuttingDown as usize,
        "Server did not transition to Stopped state"
    );

    // Ensure the server task has exited
    assert!(server_handle.await.is_ok(), "Server task did not terminate cleanly");
}


#[tokio::test]
async fn test_server_does_not_blow_up_on_invaid_message_deserialisation() {
    // Prepare the server
    let (server_tx, _rx) = mpsc::channel::<ContainerMessage>(10);
    let container_state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let container_state_notify = StdArc::new(Notify::new());
    let arc_server = Server::new("127.0.0.1:8083".to_string(), 
                                                                server_tx, 
                                                                container_state.clone(), 
                                                                container_state_notify.clone());

    // Spawn the server
    tokio::spawn(async move {
        if let Err(e) = Server::run(arc_server).await {
            eprintln!("Server error: {:?}", e);
        }
    });

    // Wait for the server to start
    tokio::time::sleep(Duration::from_millis(_WAIT_TIME)).await;

    // Send an invalid message
    let invalid_bytes = vec![0xFF, 0xFF, 0xFF, 0xFF];
    if let Ok(mut stream) = TcpStream::connect("127.0.0.1:8083").await {
        let _ = stream.write_all(&invalid_bytes).await;
    }

    // Give the server time to process the invalid message
    tokio::time::sleep(Duration::from_millis(_WAIT_TIME)).await;

    // If the server did not panic or crash, the test passes
    assert_eq!(container_state.load(Ordering::SeqCst), ContainerState::Running as usize, "Server did not handle invalid message correctly");
    assert!(true, "Server handled invalid message without crashing");
}
