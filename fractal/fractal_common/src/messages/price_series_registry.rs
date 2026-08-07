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

// Package
use serde::{Deserialize, Serialize};

// Local
use crate::SERIES_LENGTH;
use crate::enums::ticker::Ticker;
use crate::enums::timescale::Timescale;
use crate::messages::price_series::PriceSeries;


#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PriceSeriesRegistry {
    ticker: Ticker,
    is_valid: bool,           // Are all series complete
    series_length: usize,     // Length of a PriceSeries (all should be the same)
    time_of_validity_ms: u64, // Time of creation
    data: HashMap<Timescale, PriceSeries>,
}

impl Default for PriceSeriesRegistry {
    fn default() -> Self {
        let data: HashMap<Timescale, PriceSeries> =
            Timescale::ALL.map(|ts| (ts, PriceSeries::default())).into();

        Self {
            ticker: Ticker::XRPUSD,
            is_valid: false,
            series_length: SERIES_LENGTH,
            time_of_validity_ms: 0,
            data,
        }
    }
}

impl PriceSeriesRegistry {
    pub fn new(
        ticker: Ticker,
        is_valid: bool,
        series_length: usize,
        time_of_validity_ms: u64,
        data: HashMap<Timescale, PriceSeries>,
    ) -> Self {
        Self {
            ticker,
            is_valid,
            series_length,
            time_of_validity_ms,
            data,
        }
    }

    pub fn get_price_series(&self, timescale: &Timescale) -> Option<PriceSeries> {
        self.data.get(timescale).cloned()
    }
    pub fn get_time_of_validity_ms(&self) -> u64 {
        self.time_of_validity_ms
    }
    pub fn get_ticker(&self) -> Ticker {
        self.ticker
    }
    pub fn get_series_length(&self) -> usize {
        self.series_length
    }
}
