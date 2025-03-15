// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::{Arc as StdArc, atomic::{AtomicUsize, Ordering}};

// Package
use serde::{Serialize, de::DeserializeOwned};
use tokio::sync::{mpsc, Notify};
use tokio::net::{TcpListener, TcpStream};
use tokio::io::AsyncReadExt;
use tokio::time::{sleep, Duration};
use tokio::task::JoinSet;

// Local
use crate::network::serialiser;
use crate::containerisation::container_state::ContainerState;


#[derive(Debug, Clone)]
pub struct Server<T> {
    address: String,
    server_tx: mpsc::Sender<T>,
    container_state: StdArc<AtomicUsize>,
    container_state_notify: StdArc<Notify>
}

// ========================================================================
//    A Server will ONLY receive messages
// ========================================================================

impl<T> Server<T>
where T: Clone + Send + Serialize + DeserializeOwned + Sync + 'static {
    // ========================================================================
    //    Create new Server
    // ========================================================================
    pub fn new(address: String, server_tx: mpsc::Sender<T>, container_state: StdArc<AtomicUsize>, container_state_notify: StdArc<Notify>) -> StdArc<Self> {
        StdArc::new(Self {
            address,
            server_tx,
            container_state,
            container_state_notify,
        })
    }

    // These functions are static as they only handle StdArc<Server<T>>. This is because self is a server and not a StdArc<Server<T>>.
    // Using StdArc on objects for multi-threaded async tasks is overall a good idea though, maintains atomicity. It's just a bit of an ugly implementation. 

    // ========================================================================
    //    STATIC: Run multi-thread async Server
    // ========================================================================
    pub async fn run(arc_server: StdArc<Self>) -> Result<(), Box<dyn std::error::Error>> {
        let listener = TcpListener::bind(arc_server.address.clone()).await?;  // Connect to port
        log::trace!("Server listening on {}", arc_server.address);

        let mut join_set = JoinSet::new();  // Track spawned tasks

        loop {
            tokio::select! {     // Loop fires on incoming messages from listener or shutdown signal
                result = listener.accept() => {
                    match result {
                        Ok((mut stream, _)) => {
                            // Clones an Arc pointer, increasing the reference count instead of doing a deep copy of the class
                            // Doing this as String and Sender are expensive to clone and StdArc::clone is far more atomic
                            let handler = StdArc::clone(&arc_server);
                            join_set.spawn(async move {
                                Server::handle_stream_notification(&handler, &mut stream).await;
                            });
                        },
                        
                        Err(e) => {
                            log::error!("Failed to accept connection: {:?}", e);
                            continue;  // Keep listening instead of crashing
                        }
                    }
                },

                // Listen for state changes
                _ = arc_server.container_state_notify.notified() => {
                    // Check if state has been set to ShuttingDown
                    if ContainerState::from(arc_server.container_state.load(Ordering::SeqCst)) == ContainerState::ShuttingDown {
                        log::info!("Server {} graceful shutdown initiated", arc_server.address);
                        drop(listener);     // Extra explicit way to drop the connection
                        break;              // Breaks out of listening loop
                    }
                }
            }
        }

        log::info!("Waiting for ongoing tasks to complete...");
        while join_set.join_next().await.is_some() {}   // Ensures all client handlers die before shutdown
        log::info!("Server {} shut down gracefully.", arc_server.address);

        arc_server.container_state.store(ContainerState::Closed as usize, Ordering::SeqCst);
        arc_server.container_state_notify.notify_waiters();

        Ok(())
    }


    // ========================================================================
    //    STATIC: Deserialise incoming messages from clients
    // ========================================================================
    async fn handle_stream_notification(arc_server: &StdArc<Self>, stream: &mut TcpStream) {
        let mut buf = [0; 1024];
        
        loop {
            tokio::select! {
                // Attempt to read from the stream
                read_result = stream.read(&mut buf) => {
                    match read_result {
                        Ok(n) => {
                            // Attempt to deserialise message
                            match serialiser::deserialise_message(&buf[..n]) {
                                Ok(msg) => {
                                    // Process message if all good
                                    if let Err(e) = Server::add_to_tx_with_retry(&arc_server, &msg).await {
                                        log::error!("Failed to add message to tx after retries: {:?}", e);
                                        break;
                                    }
                                }
                                Err(e) => {
                                    log::error!("Failed to deserialise message: {:?}", e);
                                    continue;
                                }
                            }
                        }

                        Err(e) => {
                            log::error!("Failed to read from socket; err = {:?}", e);
                            break;
                        }
                    }
                }
            }
        }
    }


    // ========================================================================
    //    STATIC: Send message from Server up to Container with retries
    // ========================================================================
    async fn add_to_tx_with_retry(arc_server: &StdArc<Self>, message: &T) -> Result<(), mpsc::error::TrySendError<T>> {
        let mut attempts = 0;
        let max_attempts = 3;

        loop {
            // Attempt to push message to tx channel
            match arc_server.server_tx.try_send(message.clone()) {
                Ok(_) => {
                    // log::debug!("Message forwarded to main successfully.");
                    return Ok(());
                }
                // Capture all error cases
                Err(mpsc::error::TrySendError::Full(_)) => {
                    attempts += 1;
                    if attempts >= max_attempts {
                        log::error!("Failed to add message to TX channel on Server {}, channel is full after {} attempts.", arc_server.address, max_attempts);
                        return Err(mpsc::error::TrySendError::Full(message.clone()));
                    }
                    // Exponential backoff before retrying
                    sleep(Duration::from_millis(100 * 2u64.pow(attempts))).await;
                }
                Err(mpsc::error::TrySendError::Closed(_)) => {
                    log::error!("TX channel is closed on {}. Cannot send message.", arc_server.address);
                    return Err(mpsc::error::TrySendError::Closed(message.clone()));
                }
            }
        }
    }
}
