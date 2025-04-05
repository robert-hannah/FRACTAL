// Standard
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc as StdArc;

// Package
use common::messages::container_message::ContainerMessage;
use common::messages::trade::Trade;
use hyperion_network::messages::container_directive::ContainerDirective;
use hyperion_network::messages::component_directive::ComponentDirective;
use hyperion_network::containerisation::container_state::ContainerState;
use hyperion_network::containerisation::hyperion_container::HyperionContainer;
use hyperion_network::containerisation::hyperion_container_factory;
use hyperion_network::utilities::tx_sender::add_to_tx_with_retry;

use tokio::io::{AsyncBufReadExt, BufReader, stdin};
use tokio::sync::{mpsc, Notify};
use tokio::time::{sleep, Duration};
use tokio::task;

mod comp_a;
mod config;
use comp_a::CompA;
use config::Config;


#[tokio::main]
async fn main() {
    // Create container status and notify
    let container_state: StdArc<AtomicUsize> = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let container_state_notify: StdArc<Notify> = StdArc::new(Notify::new());

    // Build HyperionContainer from configs, start comms, and wrap Component
    let (main_tx, main_rx) = mpsc::channel::<ContainerMessage>(32);
    let mut container: HyperionContainer<CompA, ContainerMessage> = 
        hyperion_container_factory::create::<CompA, Config, ContainerMessage>(
            "config/comp_a.xml", 
            "config/network_topology.xml", 
            container_state.clone(), 
            container_state_notify.clone(), 
            main_rx
        ).await;

    // Run container and nested component
    task::spawn(async move {
        container.run().await;
    });

    // Command line interface start
    let mut reader = BufReader::new(stdin()).lines(); // Buffered async reader
    log::info!("Enter a command or press h for help.");
    loop {
        tokio::select! {
            Ok(Some(command)) = reader.next_line() => {  // Non-blocking input reading
                let command = command.trim();
                match command {
                    "h" => {
                        println!("Commands:");
                        println!("start         - Component state set to active");
                        println!("suspend       - Component state set to dormant");
                        println!("c .           - Delete and respawn all connections");
                        println!("s             - Graceful container shutdown");
                        println!("s .           - Graceful container network shutdown");
                        println!("t             - Send a test Trade message")
                    }
                    "start" => {
                        add_to_tx_with_retry(&main_tx, &ContainerMessage::ComponentDirectiveMsg(ComponentDirective::SetToActive), "Command line", "Container main").await;
                    }
                    "suspend" => {
                        add_to_tx_with_retry(&main_tx, &ContainerMessage::ComponentDirectiveMsg(ComponentDirective::SetToDormant), "Command line", "Container main").await;
                    }
                    "c ." => {
                        add_to_tx_with_retry(&main_tx, &ContainerMessage::ContainerDirectiveMsg(ContainerDirective::RetryAllConnections), "Command line", "Container main").await;
                    }
                    "s" => {
                        add_to_tx_with_retry(&main_tx, &ContainerMessage::ContainerDirectiveMsg(ContainerDirective::Shutdown), "Command line", "Container main").await;
                    }
                    "t" => {
                        add_to_tx_with_retry(&main_tx, &ContainerMessage::TradeMsg(Trade::default()), "Command line", "Container main").await;
                    }
                    _ => println!("Unknown command: {}", command),
                }
            }
            _ = container_state_notify.notified() => {
                if container_state.load(Ordering::SeqCst) == ContainerState::Closed as usize {
                    break;
                }
            }
        }
    }

    drop(reader);
    log::info!("Hyperion Container closed gracefully");
    sleep(Duration::from_millis(500)).await;
    std::process::exit(0);
}
