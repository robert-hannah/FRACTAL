  // -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc as StdArc;

// Package
use fractal_common::messages::container_message::ContainerMessage;
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;
use hyperion_framework::messages::container_directive::ContainerDirective;
use hyperion_framework::messages::component_directive::ComponentDirective;
use hyperion_framework::containerisation::container_state::ContainerState;
use hyperion_framework::containerisation::hyperion_container::HyperionContainer;
use hyperion_framework::containerisation::hyperion_container_factory;
use hyperion_framework::utilities::tx_sender::add_to_tx_with_retry;

use tokio::io::{AsyncBufReadExt, BufReader, stdin};
use tokio::sync::{mpsc, Notify};
use tokio::time::{sleep, Duration};
use tokio::task;

// Local
mod data_processing;
mod features;
mod interfaces;
mod test;
mod component;
mod config;
use component::Component;
use config::Config;


#[tokio::main]
async fn main() {
    // Create container status and notify
    let container_state: StdArc<AtomicUsize> = StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let container_state_notify: StdArc<Notify> = StdArc::new(Notify::new());

    // Build HyperionContainer from configs, start comms, and wrap Component
    let (main_tx, main_rx) = mpsc::channel::<ContainerMessage>(32);
    let mut container: HyperionContainer<Component, ContainerMessage> = 
        hyperion_container_factory::create::<Component, Config, ContainerMessage>(
            "data_bridge/config/configuration.xml", 
            "data_bridge/config/network_topology.xml", 
            container_state.clone(), 
            container_state_notify.clone(), 
            main_rx
        ).await;

    // Run HyperionContainer and nested Component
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
                        println!("write         - Write component data to file");
                        println!("c.            - Delete and respawn all connections");
                        println!("s             - Graceful container shutdown");
                        println!("s.            - Graceful container network shutdown");
                        println!("p             - Send a PriceSeriesRegistry message");
                    }
                    "start" => {
                        add_to_tx_with_retry(&main_tx, &ContainerMessage::ComponentDirectiveMsg(ComponentDirective::SetToActive), "Command line", "Container main").await;
                    }
                    "suspend" => {
                        add_to_tx_with_retry(&main_tx, &ContainerMessage::ComponentDirectiveMsg(ComponentDirective::SetToDormant), "Command line", "Container main").await;
                    }
                    "write" => {
                        add_to_tx_with_retry(&main_tx, &ContainerMessage::ComponentDirectiveMsg(ComponentDirective::WriteToFile), "Command line", "Container main").await;
                    }
                    "c." => {
                        add_to_tx_with_retry(&main_tx, &ContainerMessage::ContainerDirectiveMsg(ContainerDirective::RetryAllConnections), "Command line", "Container main").await;
                    }
                    "s" => {
                        add_to_tx_with_retry(&main_tx, &ContainerMessage::ContainerDirectiveMsg(ContainerDirective::Shutdown), "Command line", "Container main").await;
                    }
                    "s." => {
                        add_to_tx_with_retry(&main_tx, &ContainerMessage::ContainerDirectiveMsg(ContainerDirective::SystemShutdown), "Command line", "Container main").await;
                    }
                    "p" => {
                        add_to_tx_with_retry(&main_tx, &ContainerMessage::PriceSeriesRegistryMsg(PriceSeriesRegistry::default()), "Command line", "Container main").await;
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
