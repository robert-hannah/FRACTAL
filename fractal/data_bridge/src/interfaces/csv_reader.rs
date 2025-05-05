// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc as StdArc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::fs::File;

// Package
use fractal_common::messages::price::Price;
use hyperion_framework::utilities::tx_sender::add_to_tx_with_retry;
use hyperion_framework::containerisation::container_state::ContainerState;

use tokio::sync::mpsc::Sender;
use tokio::time::{sleep, Duration};

// Local
use crate::config::Config;
// use crate::interfaces::interface_command::InterfaceCommand;


pub struct CSVReader {
    container_state: StdArc<AtomicUsize>,
    // command_rx: Receiver<InterfaceCommand>,
    price_tx: Sender<Price>,
    file_path: String,
    delimiter: char,
    delay_ms: u64
}

impl CSVReader {
    pub fn new(
        container_state: StdArc<AtomicUsize>,
        config: StdArc<Config>,
        // command_rx: Receiver<InterfaceCommand>,
        price_tx: Sender<Price>
    ) -> Self {
        Self {
            container_state,
            // command_rx,
            price_tx,
            file_path: config.component.csv_reader_params.file_path.clone(),
            delimiter: config.component.csv_reader_params.delimiter,
            delay_ms: config.component.csv_reader_params.delay_ms
        }
    }

    pub async fn start_interface_loop(&self) {
        log::info!("CSVReader: Starting interface loop");

        let file = File::open(self.file_path.clone()).expect(&format!("Failed to open file: {}", self.file_path));

        let mut rdr = csv::ReaderBuilder::new()
            .has_headers(true)
            .delimiter(self.delimiter as u8)
            .from_reader(file);

        for (i, record) in rdr.deserialize::<Price>().enumerate() {
            if self.container_state.load(Ordering::SeqCst) == ContainerState::ShuttingDown as usize {
                log::info!("CSVReader: Detected shutdown, exiting loop.");
                break;
            }
            
            let price_data = record.expect(&format!("Failed to deserialise record at line {}", i));
            self.send_price(price_data).await;
            sleep(Duration::from_millis(self.delay_ms)).await;
        }
    }

    async fn send_price(&self, price: Price) {
        add_to_tx_with_retry(&self.price_tx, &price, "CSVReader", "PriceEntry").await;
    }
}
