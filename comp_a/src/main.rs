
// Standard
use std::io::{self, Write};

// Package
use common::utilities::logger::initialise_logger;
use common::messages::trade::Trade;
use common::messages::container_message::ContainerMessage;
use hyperion_network::containerisation::hyperion_container::HyperionContainer;
use hyperion_network::containerisation::hyperion_container_factory;

use log::LevelFilter;
use tokio::sync::mpsc;
use tokio::task;

// Local
mod comp_a;
mod interface_message;
use comp_a::CompA;
use interface_message::InterfaceMessage;


#[tokio::main]
async fn main() {
    // Create a container
    let container: HyperionContainer<ContainerMessage> = hyperion_container_factory::create::<ContainerMessage, CompA>().await;

    // Read config

    // Initialise logger
    initialise_logger(Some(LevelFilter::Debug)).unwrap();  // TODO: Put in config


    // My thoughts:

    // Could this all just be put in the container start up?
    // Read all configs
    // Build logger - so put the logger in hyperion!
    // Instantiate the component (generic type)
    // Comms type could be generic too right?
    // Start component
    
    // Have switch statement here and call functions within component via the container? - Nah it just send via tx_in
    // We also need a way of handling messages coming from the compoennt up to the container - Use rx_out and handle in main
    // So main just becomes command line input handling and outbound network comms? Inbound handled by container? Could outbound also be handled by container? No because it needs specifics on where to send the message. 

    // Ok but how are generic messages received by the server going to be forwarded to the component?

    // Create comms to and from component
    let (tx_in, rx_in) = mpsc::channel(32); // Asynchronous channel with a buffer size of 
    let (tx_out, mut rx_out) = mpsc::channel(32);
    let mut comp_a = CompA::new(rx_in, tx_out);

    // Spawn the component task
    task::spawn(async move {
        comp_a.run().await;
    });

    loop {
        log::info!("Enter a command or press h for help.");
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let command = input.trim();

        if command == "shutdown" {
            // TODO: Graceful shutdown
            if let Err(e) = tx_in.send(InterfaceMessage::Stop).await {
                println!("Failed to send command: {}", e);
            }
            break;
        }

        // Send/do commands asynchronously
        match command {
            "h" => {
                println!("Commands:");
                println!("start         - Start the component");
                println!("stop          - Stop the component");
                println!("shutdown      - Graceful container shutown");
                println!("-r comp       - Restart the component");
                println!("-r minor      - Retry all minor connections");
                println!("-r major      - Retry all major network connections");
                println!("-r .          - Retry all network connections");
                println!("mock          - Send a mock trade message");
            }
            "start" => {
                if let Err(e) = tx_in.send(InterfaceMessage::Start).await {
                    println!("Failed to send command: {}", e);
                }
            }
            "stop" => {
                if let Err(e) = tx_in.send(InterfaceMessage::Stop).await {
                    println!("Failed to send command: {}", e);
                }
            }
            "-r comp" => {
                if let Err(e) = tx_in.send(InterfaceMessage::Stop).await {
                    println!("Failed to send command: {}", e);
                }
                if let Err(e) = tx_in.send(InterfaceMessage::Start).await {
                    println!("Failed to send command: {}", e);
                }
            }
            "-r minor" => {
                println!("Restarted minor connections");
                // if let Err(e) = tx.send(ComponentCommand::RetryMinorConnections).await {
                //     println!("Failed to send command: {}", e);
                // }
            }
            "-r major" => {
                println!("Restarted major connections");
                // if let Err(e) = tx.send(ComponentCommand::RetryMajorConnections).await {
                //     println!("Failed to send command: {}", e);
                // }
            }
            "-r ." => {
                println!("Restarted all connections");
                // if let Err(e) = tx.send(ComponentCommand::RetryAllConnections).await {
                //     println!("Failed to send command: {}", e);
                // }
            }
            "mock" => {
                if let Err(e) = tx_in.send(InterfaceMessage::TradeMsg(Trade::default())).await {
                    println!("Failed to send command: {}", e);
                }
            }

            _ => println!("Unknown command: {}", command),
        }

        // Check buffer for messages from component
        while let Some(command) = rx_out.recv().await {
            match command {
                InterfaceMessage::Start => { log::warn!("Unexpected start commnand recieved from Comp A") }
                InterfaceMessage::Stop => {log::warn!("Unexpected start commnand recieved from Comp A") }
                InterfaceMessage::TradeMsg(trade) => {
                    println!("Receieved a trade message from CompA: {:?}", trade);
                }
            }
        }
    }
}
