// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::fmt::Debug;

// Package
use serde::{Deserialize, Serialize};
use serde_json::to_string as to_json_string;

// Local


#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RegistryHistoryStore<T> {
    records: Vec<T>,
}

impl<T> RegistryHistoryStore<T>
where
    T: Clone + Serialize + Debug,
{
    pub fn new() -> Self {
        Self {
            records: Vec::new(),
        }
    }

    pub fn add_record(&mut self, record: T) {
        self.records.push(record);
    }

    pub fn write_to_json(
        &self,
        name: &str,
        ticker: &str,
        time: &str,
    ) -> Result<(), std::io::Error> {
        // let cwd = std::env::current_dir()?;
        // println!("Current working directory: {:?}", cwd);

        let file_path = format!("../out/data_orchestrator/{}_{}_{}.json", name, ticker, time);
        let json_data = to_json_string(&self)?;
        std::fs::write(file_path, json_data)?;
        Ok(())
    }
}
