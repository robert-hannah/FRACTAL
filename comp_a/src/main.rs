
// Standard
use std::io::{self, Write};

// Package
use common::utilities::logger::initialise_logger;
use common::messages::trade::Trade;

use tokio::sync::mpsc;
use tokio::task;

// Local
mod comp_a;
mod interface_message;
use comp_a::CompA;
use interface_message::InterfaceMessage;


#[tokio::main]
async fn main() {
    initialise_logger().unwrap();

    let (tx, rx) = mpsc::channel(32); // Asynchronous channel with a buffer size of 32
    let mut comp_a = CompA::new(rx);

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
            if let Err(e) = tx.send(InterfaceMessage::Stop).await {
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
                if let Err(e) = tx.send(InterfaceMessage::Start).await {
                    println!("Failed to send command: {}", e);
                }
            }
            "stop" => {
                if let Err(e) = tx.send(InterfaceMessage::Stop).await {
                    println!("Failed to send command: {}", e);
                }
            }
            "-r comp" => {
                if let Err(e) = tx.send(InterfaceMessage::Stop).await {
                    println!("Failed to send command: {}", e);
                }
                if let Err(e) = tx.send(InterfaceMessage::Start).await {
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
                if let Err(e) = tx.send(InterfaceMessage::TradeMsg(Trade::default())).await {
                    println!("Failed to send command: {}", e);
                }
            }

            _ => println!("Unknown command: {}", command),
        }
    }
}
