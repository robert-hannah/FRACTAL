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
