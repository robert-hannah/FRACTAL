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
use tokio::sync::{mpsc, Notify};
use tokio::time::{sleep, Duration};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

// Local
use crate::communications::serialiser;
use crate::topics::component_message::ComponentMessage;
use crate::containerisation::component_state::ComponentState;


pub struct Client {
    address: String,
    component_state: StdArc<AtomicUsize>,
    component_state_notify: StdArc<Notify>,
    retries: u8,
    max_retries: u8,
    client_rx: mpsc::Receiver<ComponentMessage>
}

impl Client {
    pub fn new(address: String, client_rx: mpsc::Receiver<ComponentMessage>, component_state: StdArc<AtomicUsize>, component_state_notify: StdArc<Notify>) -> Self {
        Self {
            address,
            component_state,
            component_state_notify,
            retries: 0,
            max_retries: 5,
            client_rx
        }
    }

    pub async fn run(&mut self) {
        loop {
            if ComponentState::from(self.component_state.load(Ordering::SeqCst)) == ComponentState::ShuttingDown {
                log::info!("Client {} shutting down...", self.address);
                break;
            }

            match TcpStream::connect(self.address.to_string()).await {
                Ok(mut stream) => {
                    log::trace!("Client connected on {}", self.address);
                    self.retries = 0; // Reset retry counter after successful connection

                    loop {
                        if ComponentState::from(self.component_state.load(Ordering::SeqCst)) == ComponentState::ShuttingDown {
                            log::info!("Client {} is shutting down connection...", self.address);
                            break;
                        }

                        tokio::select! {
                            // Listen for incoming messages from tokio mpsc channel
                            // Using select and tokio as messages can be sent instantly
                            // Using crossbeam requires a timeout in the loop and tight loops are bad for CPU
                            Some(msg) = self.client_rx.recv() => {
                                let request = serialiser::serialise_message(&msg);
                                
                                // Send message
                                match stream.write_all(&request).await {
                                    Ok(_) => {
                                        // log::debug!("Message sent!");
                                    }
                                    Err(e) => {
                                        log::error!("Failed to send message: {:?}", e);
                                        break; // Exit the loop to reconnect
                                    }
                                }
                            },

                            // Wait for the shutdown signal to be triggered
                            _ = self.component_state_notify.notified() => {
                                log::info!("Client {} shutdown initiated", self.address);
                                break;
                            }
                        }
                    }
                }
                Err(e) => {
                    self.retries += 1;
                    log::error!("Failed to connect to server: {:?} on {}. Attempt {}/{}", e, self.address, self.retries, self.max_retries);

                    if self.retries >= self.max_retries {
                        log::error!("Max retries reached. Shutting down client {}.", self.address);
                        // Logic being, if TCP fails here there's something greater afoot...
                        log::debug!("Shutdown signal received");
                        self.component_state.store(ComponentState::ShuttingDown as usize, Ordering::SeqCst);
                        self.component_state_notify.notify_one(); // Notify threads that comp state has changed
                        sleep(Duration::from_secs(5)).await;
                        self.component_state.store(ComponentState::Closed as usize, Ordering::SeqCst);
                        break;
                    }

                    // Exponential backoff or a fixed sleep before retrying
                    sleep(Duration::from_secs(2u64.pow(self.retries as u32))).await;
                }
            }
        }
    }
}
