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
use crate::config::CSVReaderParams;


pub struct CSVReader {
    container_state: StdArc<AtomicUsize>,
    price_tx: Sender<Price>,
    file_path: String,
    delimiter: char,
    fast_forward_minute_count: usize,
    delay_ms: u64
}

impl CSVReader {
    pub fn new(
        container_state: StdArc<AtomicUsize>,
        csv_reader_params: CSVReaderParams,
        price_tx: Sender<Price>
    ) -> Self {
        Self {
            container_state,
            price_tx,
            file_path: csv_reader_params.file_path,
            delimiter: csv_reader_params.delimiter,
            fast_forward_minute_count: csv_reader_params.fast_forward_minute_count,
            delay_ms: csv_reader_params.delay_ms
        }
    }

    // ------------------------------------------------------------
    // Helper: build a CSV reader + parsed header map
    // ------------------------------------------------------------
    fn make_reader(&self) -> (csv::Reader<File>, HashMap<String, usize>) {
        let file = File::open(self.file_path.clone())
            .expect(&format!("Failed to open file: {}", self.file_path));

        let mut rdr = csv::ReaderBuilder::new()
            .has_headers(true)
            .delimiter(self.delimiter as u8)
            .from_reader(file);

        let headers = rdr.headers().expect("Failed to read CSV headers").clone();

        let header_map = headers
            .iter()
            .enumerate()
            .map(|(i, h)| (h.to_string(), i))
            .collect::<HashMap<_, _>>();

        (rdr, header_map)
    }

    // ------------------------------------------------------------
    // NEW: Read the first N prices in one batch
    // ------------------------------------------------------------
    pub fn get_initial_price_batch(&self) -> Vec<Price> {
        let (mut rdr, header_map) = self.make_reader();

        macro_rules! parse_field {
            ($rec:expr, $key:expr) => {
                $rec.get(*header_map.get($key).expect(&format!("Missing header: {}", $key)))
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_default()
            };
        }

        let mut result = Vec::with_capacity(self.fast_forward_minute_count);

        for (i, record) in rdr.records().enumerate() {
            if i >= self.fast_forward_minute_count {
                break;
            }

            let record = record.expect("Failed to parse CSV row");

            let price = Price::new(
                parse_field!(record, "timestamp_ms"),
                parse_field!(record, "open"),
                parse_field!(record, "close"),
                parse_field!(record, "high"),
                parse_field!(record, "low"),
                parse_field!(record, "volume"),
                parse_field!(record, "trades")
            );

            result.push(price);
        }

        result
    }

    // ------------------------------------------------------------
    // Main loop: start streaming AFTER the fast-forward batch
    // ------------------------------------------------------------
    pub async fn start_interface_loop(&self) {
        // Initial delay before starting the interface loop to allow DataOrchestrator to settle
        sleep(Duration::from_millis(1_000)).await;
        log::info!("CSVReader: Starting interface loop");

        let (mut rdr, header_map) = self.make_reader();

        macro_rules! parse_field {
            ($rec:expr, $key:expr) => {
                $rec.get(*header_map.get($key).expect(&format!("Missing header: {}", $key)))
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_default()
            };
        }

        // Skip the fast-forward records
        let records = rdr.records().skip(self.fast_forward_minute_count);

        for (_i, result) in records.enumerate() {
            if self.container_state.load(Ordering::SeqCst) == ContainerState::ShuttingDown as usize {
                log::info!("CSVReader: Detected shutdown, exiting loop.");
                break;
            }

            let record = match result {
                Ok(r) => r,
                Err(e) => {
                    log::warn!("Failed to read record: {}", e);
                    continue;
                }
            };

            let price = Price::new(
                parse_field!(record, "timestamp_ms"),
                parse_field!(record, "open"),
                parse_field!(record, "close"),
                parse_field!(record, "high"),
                parse_field!(record, "low"),
                parse_field!(record, "volume"),
                parse_field!(record, "trades")
            );

            // Normal streaming delay
            sleep(Duration::from_millis(self.delay_ms)).await;

            self.send_price(price).await;
        }
    }

    async fn send_price(&self, price: Price) {
        add_to_tx_with_retry(&self.price_tx, &price, "CSVReader", "PriceEntry").await;
    }
}
