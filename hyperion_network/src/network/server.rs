// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
// use std::sync::atomic::{AtomicUsize, Ordering};
// use std::sync::Arc as StdArc;

// Package
use tokio::sync::{mpsc, Notify};
// use tokio::net::{TcpListener, TcpStream};
// use tokio::io::AsyncReadExt;
// use tokio::time::{sleep, Duration};

// Local


#[derive(Debug, Clone)]
pub struct Server<T> {
    address: String,
    // container_state: StdArc<AtomicUsize>,
    // container_state_notify: StdArc<Notify>,
    server_tx: mpsc::Sender<T>
}