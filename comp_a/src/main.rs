
// Standard
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::Arc as StdArc;

// Package
use common::utilities::logger::initialise_logger;
use common::messages::container_message::ContainerMessage;
use common::utilities::load_config;
use hyperion_network::containerisation::hyperion_container::HyperionContainer;
use hyperion_network::containerisation::hyperion_container_factory;
use hyperion_network::messages::container_directive::ContainerDirective as ContD;
use hyperion_network::messages::component_directive::ComponentDirective as CompD;

use log::LevelFilter;
use tokio::sync::mpsc;

// Local
mod comp_a;
mod config;
use comp_a::CompA;
use config::Config;


#[tokio::main]
async fn main() {

    // Read Component config  # TODO: Condense to one line?
    let config_path_buffer: PathBuf = load_config::resolve_path("../config/comp_a.xml").expect("Config path couldn't be found");
    let config: StdArc<Config> = load_config::load_config::<Config>(config_path_buffer).expect("Config coudl not be loaded");

    // Initialise logger
    initialise_logger(Some(LevelFilter::Debug)).unwrap();  // TODO: Get from config

    // Build a HyperionContainer from network config to encapsulate Component
    let container: HyperionContainer<ContainerMessage> = hyperion_container_factory::create::<ContainerMessage, Config, CompA>(config).await;

    // Get container sender
    

    // Create comms to and from component

    loop {
        log::info!("Enter a command or press h for help.");
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let command = input.trim();

        // Send/do commands asynchronously
        match command {
            "h" => {
                println!("Commands:");
                println!("start         - Component state set to active");
                println!("suspend       - Component state set to dormant");
                println!("min c         - Retry any broken minor connections");
                println!("maj c         - Retry any broken major connections");
                println!("c .           - Retry any broken network connections");
                println!("shutdown      - Graceful container shutdown");
                println!("shutdown .    - Graceful container network shutdown")
            }
            "start" => {
                if let Err(e) = tx_in.send(ContainerMessage::ComponentDirectiveMsg(CompD::SetToActive)).await {
                    println!("Failed to send command: {}", e);
                }
            }
            "suspend" => {
                if let Err(e) = tx_in.send(ContainerMessage::ComponentDirectiveMsg(CompD::SetToDormant)).await {
                    println!("Failed to send command: {}", e);
                }
            }
            "min c" => {
                if let Err(e) = tx_in.send(ContainerMessage::ContainerDirectiveMsg(ContD::RetryMinorConnections)).await {
                    println!("Failed to send command: {}", e);
                }
            }
            "maj c" => {
                if let Err(e) = tx_in.send(ContainerMessage::ContainerDirectiveMsg(ContD::RetryMajorConnections)).await {
                    println!("Failed to send command: {}", e);
                }
            }
            "c ." => {
                if let Err(e) = tx_in.send(ContainerMessage::ContainerDirectiveMsg(ContD::RetryAllConnections)).await {
                    println!("Failed to send command: {}", e);
                }
            }
            "shutdown" => {
                if let Err(e) = tx_in.send(ContainerMessage::ContainerDirectiveMsg(ContD::Shutdown)).await {
                    // TODO: this loop will need to break too! How will the container communicate when to do that?
                    println!("Failed to send command: {}", e);
                }
            }
            "shutdown ." => {
                if let Err(e) = tx_in.send(ContainerMessage::ContainerDirectiveMsg(ContD::SystemShutdown)).await {
                    println!("Failed to send command: {}", e);
                }
            }

            _ => println!("Unknown command: {}", command),
        }

        // // Check buffer for messages from component
        // while let Some(command) = rx_out.recv().await {
        //     match command {
        //         ContainerMessage::ComponentDirectiveMsg(CompD::Start) => { log::warn!("Unexpected start commnand recieved from Comp A") }
        //         ContainerMessage::ComponentDirectiveMsg(CompD::Stop) => {log::warn!("Unexpected start commnand recieved from Comp A") }
        //         ContainerMessage::ComponentDirectiveMsg(CompD::Restart) => {log::warn!("Unexpected restart commnand recieved from Comp A") }
        //         _ => {
        //             log::warn!("Other message recieved back into main: {:?}", command);
        //         }
        //     }
        // }
    }
}
