// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
//
// Copyright 2026 Robert Hannah
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
// -----------------------------------------------------------------------------------------------------------------

// Modules
mod data_processing;
mod features;
mod component;
mod config;
mod test;

// Standard
use std::sync::Arc as StdArc;
use std::sync::atomic::{AtomicUsize, Ordering};

// Package
use fractal_common::messages::container_message::ContainerMessage;
use hyperion_framework::containerisation::container_state::ContainerState;
use hyperion_framework::containerisation::hyperion_container::HyperionContainer;
use hyperion_framework::containerisation::hyperion_container_factory;
use hyperion_framework::heartbeat::handler::FnHandler;
use hyperion_framework::messages::component_directive::ComponentDirective;
use hyperion_framework::messages::container_directive::ContainerDirective;
use hyperion_framework::utilities::tx_sender::add_to_tx_with_retry;

use tokio::io::{AsyncBufReadExt, BufReader, stdin};
use tokio::sync::{Notify, mpsc};
use tokio::task;
use tokio::time::{Duration, sleep};

// Local
use component::Component;
use config::Config;


#[tokio::main]
async fn main() {
    // Create container status and notify
    let container_state: StdArc<AtomicUsize> =
        StdArc::new(AtomicUsize::new(ContainerState::Running as usize));
    let container_state_notify: StdArc<Notify> = StdArc::new(Notify::new());

    // Build HyperionContainer from configs, start comms, and wrap Component
    let (main_tx, main_rx) = mpsc::channel::<ContainerMessage>(32);
    let mut container: HyperionContainer<ContainerMessage> =
        hyperion_container_factory::create::<Component, Config, ContainerMessage>(
            "data_orchestrator/config/configuration.xml",
            "data_orchestrator/config/network_topology.xml",
            container_state.clone(),
            container_state_notify.clone(),
            main_rx,
            Some(Box::new(FnHandler::new({
                let state = container_state.clone();
                let notify = container_state_notify.clone();
                move || {
                    log::error!("DataOrchestrator: lost contact with MissionControl — halting data pipeline.");
                    state.store(ContainerState::ShuttingDown as usize, Ordering::SeqCst);
                    notify.notify_waiters();
                }
            }))),
            None,
        )
        .await;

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
                    _ => println!("Unknown command: {}", command)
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
