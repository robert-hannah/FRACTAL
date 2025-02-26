// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// cargo test -- --nocapture

#![allow(unused_imports)]

// Standard
use std::sync::{atomic::AtomicUsize, Arc as StdArc};
use std::time::Instant;

// Package
use tokio::{sync::{mpsc, Notify}, time::timeout};
use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::{sleep, Duration};
use tokio::task::JoinSet;
use serde::{Serialize, de::DeserializeOwned};

// Local
use crate::test::mock_container_message::ContainerMessage;
use crate::network::server::Server;

// Constants
const _SERVER_ADDR: &str = "127.0.0.1:8081";  // Change this to match your server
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
    // Prepare the server (replace with actual setup)
    let (server_tx, rx) = mpsc::channel::<ContainerMessage>(_CLIENT_COUNT + 10);
    let container_state = StdArc::new(AtomicUsize::new(0));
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
    // TODO
    assert!(true);
}
