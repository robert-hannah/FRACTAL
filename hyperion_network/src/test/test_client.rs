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
use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::{sleep, Duration};
use tokio::task::JoinSet;
use serde::{Serialize, de::DeserializeOwned};

// Local
use crate::test::mock_container_message::ContainerMessage;
use crate::containerisation::container_state::ContainerState;
use crate::network::client::Client;
use crate::network::serialiser;

// Constants
const _WAIT_TIME: u64 = 5;


#[tokio::test]
async fn test_client_connects_to_server() {
    let address = "127.0.0.1:9999";
    let (_tx, rx) = mpsc::channel::<ContainerMessage>(10);
    let state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let notify = StdArc::new(Notify::new());

    let listener = TcpListener::bind(address).await.expect("Failed to bind server");
    let client = Client::new(
        "TestClient".to_string(),
        address.to_string(),
        rx,
        state.clone(),
        notify.clone(),
        0,
        3,
    );

    // Run the client in a separate task
    let client_task = tokio::spawn(async move {
        let _ = client.run().await;
    });

    // Accept the connection
    let (socket, _) = listener.accept().await.expect("Failed to accept connection");

    // Wait a moment to ensure connections have stabilised
    tokio::time::sleep(Duration::from_secs(_WAIT_TIME)).await;

    assert!(socket.peer_addr().is_ok());

    // Cleanup
    state.store(ContainerState::ShuttingDown as usize, Ordering::SeqCst);
    notify.notify_waiters();
    client_task.await.expect("Client task failed");
}


#[tokio::test]
async fn test_client_does_not_blow_up_on_connection_failure() {
    let address = "127.0.0.1:9998";
    let (_tx, rx) = mpsc::channel::<ContainerMessage>(10);
    let state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let notify = StdArc::new(Notify::new());

    let client = Client::new(
        "TestClient".to_string(),
        address.to_string(),
        rx,
        state.clone(),
        notify.clone(),
        0,
        2, // Small retry limit for test
    );

    // Run the client in a separate task
    let client_task = tokio::spawn(async move {
        let _ = client.run().await;
    });

    // Give some time for retries
    tokio::time::sleep(Duration::from_secs(_WAIT_TIME)).await;

    // Cleanup - should do it itself due to conneciton failure
    client_task.await.expect("Client task failed");
}


#[tokio::test]
async fn test_client_retries_on_server_connection_failure() {
    let address = "127.0.0.1:9997";
    let (tx, rx) = mpsc::channel::<String>(10);
    let state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let notify = StdArc::new(Notify::new());
    
    let client = Client::new(
        "TestClient".to_string(),
        address.to_string(),
        rx,
        state.clone(),
        notify.clone(),
        0,
        10, // Allow retries
    );
    
    let client_task = tokio::spawn(async move {
        let _ = client.run().await;
    });
    
    // Wait a moment to let the client struggle
    tokio::time::sleep(Duration::from_secs(_WAIT_TIME)).await;

    // Start the server
    let listener = TcpListener::bind(address).await.expect("Failed to bind server");
    tokio::time::sleep(Duration::from_secs(_WAIT_TIME)).await;

    // Create listener in server
    let (mut socket, _) = listener.accept().await.expect("Failed to accept connection");
    tokio::time::sleep(Duration::from_secs(_WAIT_TIME)).await;

    // Send a test message
    let message = "Hello, world!".to_string();
    tx.send(message.clone()).await.expect("Failed to send message");

    let mut buffer = vec![0; 1024];
    let bytes_read = socket.read(&mut buffer).await.expect("Failed to read message");

    // Deserialise and verify message
    let received_message: String =
        serialiser::deserialise_message(&buffer[..bytes_read]).expect("Deserialization failed");
    assert_eq!(received_message, message);

    // Cleanup
    state.store(ContainerState::ShuttingDown as usize, Ordering::SeqCst);
    notify.notify_waiters();
    client_task.await.expect("Client task panicked");
}


#[tokio::test]
async fn test_client_is_restartable() {
    let address = "127.0.0.1:9996";
    let (tx, rx1) = mpsc::channel::<String>(10);
    let state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let notify = StdArc::new(Notify::new());
    
    let listener = TcpListener::bind(address).await.expect("Failed to bind server");
    let client = Client::new(
        "TestClient".to_string(),
        address.to_string(),
        rx1,
        state.clone(),
        notify.clone(),
        0,
        3,
    );
    
    let client_task = tokio::spawn(async move {
        let _ = client.run().await;
    });
    
    // Create listener in server
    let (mut socket, _) = listener.accept().await.expect("Failed to accept connection");
    tokio::time::sleep(Duration::from_secs(_WAIT_TIME)).await;

    // Send a test message
    let message = "Hello, world!".to_string();
    tx.send(message.clone()).await.expect("Failed to send message");

    let mut buffer = vec![0; 1024];
    let bytes_read = socket.read(&mut buffer).await.expect("Failed to read message");

    // Deserialise and verify message
    let received_message: String =
        serialiser::deserialise_message(&buffer[..bytes_read]).expect("Deserialization failed");
    assert_eq!(received_message, message);
    
    // Shut down client
    state.store(ContainerState::ShuttingDown as usize, Ordering::SeqCst);
    notify.notify_waiters();
    client_task.await.expect("Client did not shut down gracefully");
    
    // Create a new client to restart connection on same address
    // This is because the previous client was lost when moved to new thread
    state.store(ContainerState::Running as usize, Ordering::SeqCst);
    let (tx2, rx2) = mpsc::channel::<String>(10);
    let client2 = Client::new(
        "TestClient".to_string(),
        address.to_string(),
        rx2,
        state.clone(),
        notify.clone(),
        0,
        3,
    );

    let restarted_task = tokio::spawn(async move {
        let _ = client2.run().await;
    });
    
    // Reinstate listener in server
    let (mut socket, _) = listener.accept().await.expect("Failed to accept connection");
    tokio::time::sleep(Duration::from_secs(_WAIT_TIME)).await;

    // Send a test message
    let message2 = "Hello, world again!".to_string();
    tx2.send(message2.clone()).await.expect("Failed to send message");

    let mut buffer = vec![0; 1024];
    let bytes_read = socket.read(&mut buffer).await.expect("Failed to read message");

    // Deserialise and verify message
    let received_message2: String =
        serialiser::deserialise_message(&buffer[..bytes_read]).expect("Deserialization failed");
    assert_eq!(received_message2, message2);
    
    // Shut down client
    state.store(ContainerState::ShuttingDown as usize, Ordering::SeqCst);
    notify.notify_waiters();
    restarted_task.await.expect("Client did not shut down gracefully");
}


#[tokio::test]
async fn test_client_sends_messages() {
    let address = "127.0.0.1:9995";
    let (tx, rx) = mpsc::channel::<String>(10);
    let state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let notify = StdArc::new(Notify::new());

    let listener = TcpListener::bind(address).await.expect("Failed to bind server");
    let client = Client::new(
        "TestClient".to_string(),
        address.to_string(),
        rx,
        state.clone(),
        notify.clone(),
        0,
        3,
    );

    let client_task = tokio::spawn(async move {
        let _ = client.run().await;
    });

    let (mut socket, _) = listener.accept().await.expect("Failed to accept connection");

    // Wait a moment to ensure connections have stabilised
    tokio::time::sleep(Duration::from_secs(_WAIT_TIME)).await;

    // Send a test message
    let message = "Hello, world!".to_string();
    tx.send(message.clone()).await.expect("Failed to send message");

    let mut buffer = vec![0; 1024];
    let bytes_read = socket.read(&mut buffer).await.expect("Failed to read message");

    // Deserialize and verify message
    let received_message: String =
        serialiser::deserialise_message(&buffer[..bytes_read]).expect("Deserialization failed");
    assert_eq!(received_message, message);

    // Cleanup
    state.store(ContainerState::ShuttingDown as usize, Ordering::SeqCst);
    notify.notify_waiters();
    client_task.await.expect("Client task failed");
}


#[tokio::test]
async fn test_client_shuts_down_gracefully() {
    let address = "127.0.0.1:9994";
    let listener = TcpListener::bind(address).await.expect("Failed to bind server");

    let (_tx, rx) = mpsc::channel::<ContainerMessage>(10);
    let state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let notify = StdArc::new(Notify::new());

    let client = Client::new(
        "TestClient".to_string(),
        address.to_string(),
        rx,
        state.clone(),
        notify.clone(),
        0,
        3,
    );

    let client_task = tokio::spawn(async move {
        let _ = client.run().await;
    });

    let (_socket, _) = listener.accept().await.expect("Failed to accept connection");

    // Wait a moment to ensure connections have stabilised
    tokio::time::sleep(Duration::from_secs(_WAIT_TIME)).await;

    // Initiate shutdown
    state.store(ContainerState::ShuttingDown as usize, Ordering::SeqCst);
    notify.notify_waiters();

    // Wait for the client to shut down
    let result = client_task.await;
    assert!(result.is_ok(), "Client did not shut down gracefully");
}


#[tokio::test]
async fn test_client_does_not_blow_up_on_invaid_message_serialisation() {
    // TODO: I'm not entiirely sure how to do this...
    // tx enforces the type and the client enforces that the type is serialisable
    // Which means I'd have to directly corrupt the message without losing its type?
    
    // let address = "127.0.0.1:9993";
    // let listener = TcpListener::bind(address).await.expect("Failed to bind server");
    // let (tx, rx) = mpsc::channel::<ContainerMessage>(10);
    // let state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    // let notify = StdArc::new(Notify::new());
    // let client = Client::new(
    //     "TestClient".to_string(),
    //     address.to_string(),
    //     rx,
    //     state.clone(),
    //     notify.clone(),
    //     0,
    //     3,
    // );
    // let client_task = tokio::spawn(async move {
    //     let _ = client.run().await;
    // });
    // let (_socket, _) = listener.accept().await.expect("Failed to accept connection");
    // tokio::time::sleep(Duration::from_secs(5)).await;
    // // Send invalid data
    // let invalid_message = "Bosh";
    // tx.send(invalid_message).await.expect("Failed to send message");
    // // Ensure client does not crash
    // tokio::time::sleep(Duration::from_secs(5)).await;
    // state.store(ContainerState::ShuttingDown as usize, Ordering::SeqCst);
    // notify.notify_waiters();
    // client_task.await.expect("Client task panicked");
}


#[tokio::test]
async fn test_client_retries_on_invaid_message_serialisation() {
    // See above
    
    // let address = "127.0.0.1:9992";
    // let listener = TcpListener::bind(address).await.expect("Failed to bind server");
    // let (tx, rx) = mpsc::channel::<ContainerMessage>(10);
    // let state = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    // let notify = StdArc::new(Notify::new());
    // let client = Client::new(
    //     "TestClient".to_string(),
    //     address.to_string(),
    //     rx,
    //     state.clone(),
    //     notify.clone(),
    //     0,
    //     3,
    // );
    // let client_task = tokio::spawn(async move {
    //     let _ = client.run().await;
    // });
}
