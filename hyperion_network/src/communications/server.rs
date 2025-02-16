// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT2
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2024 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------
//   MEMBER OF HYPERION COMPONENT NETWORK
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc as StdArc;

// Package
use crate::communications::serialiser;
use crate::topics::component_message::ComponentMessage;
use crate::containerisation::component_state::ComponentState;

use tokio::sync::{mpsc, Notify};
use tokio::net::{TcpListener, TcpStream};
use tokio::io::AsyncReadExt;
use tokio::time::{sleep, Duration};


#[derive(Debug, Clone)]
pub struct Server {
    address: String,
    component_state: StdArc<AtomicUsize>,
    component_state_notify: StdArc<Notify>,
    server_tx: mpsc::Sender<ComponentMessage>
}

impl Server {
    pub fn new(address: String, server_tx: mpsc::Sender<ComponentMessage>, component_state: StdArc<AtomicUsize>, component_state_notify: StdArc<Notify>) -> Self {
        Self {
            address,
            component_state,
            component_state_notify,
            server_tx
        }
    }


    pub async fn run(&mut self) {
        let listener1 = TcpListener::bind(self.address.to_string()).await.unwrap();

        log::trace!("Server listening on {}", self.address);

        loop {
            // Check if shutdown has been initiated
            if ComponentState::from(self.component_state.load(Ordering::SeqCst)) == ComponentState::ShuttingDown {
                log::info!("Shutting down server {} gracefully...", self.address);
                break;
            }

            tokio::select! {
                Ok((stream, _)) = listener1.accept() => {
                    // Spawn a new task for each connection to handle them concurrently, clones itself in the process
                    // This may be a little janky but just to get it working for now
                    let mut handler = self.clone();
                    tokio::spawn(async move {
                        handler.handle_stream_notification(stream).await;
                    });
                },

                // Wait for the shutdown signal to be triggered
                _ = self.component_state_notify.notified() => {
                    log::info!("Server {} shutdown initiated", self.address);
                    break;
                }
            }
        }

        log::info!("Waiting for ongoing tasks to complete...");
        // Give time for all tasks to complete. You can use a timeout if necessary.
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        log::info!("Server {} shut down gracefully.", self.address);
    }


    // Function to handle indiviual client requests
    async fn handle_stream_notification(&mut self, mut stream: TcpStream) {
        let mut buf = [0; 1024];
        
        loop {
            tokio::select! {
                // Attempt to read from the stream
                read_result = stream.read(&mut buf) => {
                    match read_result {
                        Ok(n) if n == 0 => {
                            log::debug!("Connection closed by client.");
                            break;
                        }
                        Ok(n) => {
                            let message = serialiser::deserialise_message(&buf[..n]);
                            // Attempt to add message to tx channel with retries if necessary
                            if let Err(e) = self.add_to_tx_with_retry(message).await {
                                log::error!("Failed to add message to tx after retries: {:?}", e);
                                break;
                            }
                        }
                        Err(e) => {
                            log::error!("Failed to read from socket; err = {:?}", e);
                            break;
                        }
                    }
                }

                // Exit loop if shutdown signal is received
                _ = self.component_state_notify.notified() => {
                    log::info!("Shutdown signal received, closing connection.");
                    break;
                }
            }
        }
    }


    // Function to send messages with retries and backoff in case of failure
    async fn add_to_tx_with_retry(&mut self, message: ComponentMessage) -> Result<(), mpsc::error::TrySendError<ComponentMessage>> {
        let mut attempts = 0;
        let max_attempts = 3;

        loop {
            match self.server_tx.try_send(message.clone()) {
                Ok(_) => {
                    // log::debug!("Message forwarded to main successfully.");
                    return Ok(());
                }
                Err(mpsc::error::TrySendError::Full(_)) => {
                    attempts += 1;
                    if attempts >= max_attempts {
                        log::error!("Failed to add message to tx on {}, channel is full after {} attempts.", self.address, max_attempts);
                        return Err(mpsc::error::TrySendError::Full(message));
                    }
                    // Exponential backoff before retrying
                    sleep(Duration::from_millis(100 * 2u64.pow(attempts))).await;
                }
                Err(mpsc::error::TrySendError::Closed(_)) => {
                    log::error!("Tx channel is closed on {}. Cannot send message.", self.address);
                    return Err(mpsc::error::TrySendError::Closed(message));
                }
            }
        }
    }
}