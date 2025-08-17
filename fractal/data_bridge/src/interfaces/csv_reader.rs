// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;
use std::fs::File;
use std::sync::Arc as StdArc;
use std::sync::atomic::{AtomicUsize, Ordering};

// Package
use fractal_common::messages::price::Price;
use hyperion_framework::containerisation::container_state::ContainerState;
use hyperion_framework::utilities::tx_sender::add_to_tx_with_retry;

use tokio::sync::mpsc::Sender;
use tokio::time::{Duration, sleep};

// Local
use crate::config::Config;
// use crate::interfaces::interface_command::InterfaceCommand;

pub struct CSVReader {
    container_state: StdArc<AtomicUsize>,
    // command_rx: Receiver<InterfaceCommand>,
    price_tx: Sender<Price>,
    file_path: String,
    delimiter: char,
    fast_forward: bool,
    fast_forward_minute_count: usize,
    delay_ms: u64,
}

impl CSVReader {
    pub fn new(
        container_state: StdArc<AtomicUsize>,
        config: StdArc<Config>,
        // command_rx: Receiver<InterfaceCommand>,
        price_tx: Sender<Price>,
    ) -> Self {
        Self {
            container_state,
            // command_rx,
            price_tx,
            file_path: config.component.csv_reader_params.file_path.clone(),
            delimiter: config.component.csv_reader_params.delimiter,
            fast_forward: config.component.csv_reader_params.fast_forward,
            fast_forward_minute_count: config.component.csv_reader_params.fast_forward_minute_count,
            delay_ms: config.component.csv_reader_params.delay_ms,
        }
    }

    pub async fn start_interface_loop(&self) {
        log::info!("CSVReader: Starting interface loop");

        let file = File::open(self.file_path.clone())
            .expect(&format!("Failed to open file: {}", self.file_path));

        let mut rdr = csv::ReaderBuilder::new()
            .has_headers(true)
            .delimiter(self.delimiter as u8)
            .from_reader(file);

        // Get headers so you know the keys
        let headers = rdr.headers().expect("Failed to read CSV headers").clone();

        let header_map: HashMap<&str, usize> =
            headers.iter().enumerate().map(|(i, h)| (h, i)).collect();

        macro_rules! parse_field {
            ($rec:expr, $map:expr, $key:expr) => {
                $rec.get(*$map.get($key).expect(&format!("Missing header: {}", $key)))
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_default()
            };
        }

        for (i, result) in rdr.records().enumerate() {
            if self.container_state.load(Ordering::SeqCst) == ContainerState::ShuttingDown as usize
            {
                log::info!("CSVReader: Detected shutdown, exiting loop.");
                break;
            }

            let record = match result {
                Ok(r) => r,
                Err(e) => {
                    log::warn!("Failed to read record at line {}: {}", i, e);
                    continue;
                }
            };

            let price = Price::new(
                parse_field!(record, header_map, "timestamp_ms"),
                parse_field!(record, header_map, "open"),
                parse_field!(record, header_map, "close"),
                parse_field!(record, header_map, "high"),
                parse_field!(record, header_map, "low"),
                parse_field!(record, header_map, "volume"),
                parse_field!(record, header_map, "trades"),
            );

            if self.fast_forward && i < self.fast_forward_minute_count {
                log::info!(
                    "CSVReader: Fast forwarding through records: {}/{}",
                    i,
                    self.fast_forward_minute_count
                );
                sleep(Duration::from_nanos(1)).await;
            } else {
                sleep(Duration::from_millis(self.delay_ms)).await;
            }

            self.send_price(price).await;
        }
    }

    async fn send_price(&self, price: Price) {
        add_to_tx_with_retry(&self.price_tx, &price, "CSVReader", "PriceEntry").await;
    }
}
