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

// Package
use serde::{Deserialize, Serialize};

// Local
use crate::SERIES_LENGTH;
use crate::enums::ohlc::OHLC;
use crate::enums::timescale::Timescale;
use crate::messages::price::Price;
use crate::utilities::time_utilities;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PriceSeries {
    series_length: usize,
    timescale: Timescale,
    newest_candle_time_ms: u64,
    oldest_candle_time_ms: u64,
    // "prices" is estimated to be about 1KB if SERIS_LENGTH is 32
    // Max for each thread is usually 1MB but can gho up to 8MB
    // Not worrying about stack overflow here
    prices: [Price; SERIES_LENGTH],
}

impl Default for PriceSeries {
    fn default() -> Self {
        // Generate an array of SERIES_LENGTH default prices
        let prices: [Price; SERIES_LENGTH] = [Price::default(); SERIES_LENGTH];
        Self {
            series_length: SERIES_LENGTH,
            timescale: Timescale::M1,
            newest_candle_time_ms: time_utilities::get_current_epoch_time_ms(),
            oldest_candle_time_ms: time_utilities::get_current_epoch_time_ms(),
            prices,
        }
    }
}

impl PriceSeries {
    pub fn new(timescale: Timescale, prices: [Price; SERIES_LENGTH]) -> Self {
        Self {
            series_length: SERIES_LENGTH,
            timescale,
            newest_candle_time_ms: prices[0].get_timestamp_ms(),
            oldest_candle_time_ms: prices[prices.len() - 1].get_timestamp_ms(),
            prices,
        }
    }

    pub fn get_price_type(&self, price_type: OHLC) -> [f64; SERIES_LENGTH] {
        let mut prices = [0.0; SERIES_LENGTH];
        for i in 0..SERIES_LENGTH {
            prices[i] = self.prices[i].get(price_type);
        }
        prices
    }
    pub fn get_series_length(&self) -> usize {
        self.series_length
    }
    pub fn get_prices(&self) -> &[Price; SERIES_LENGTH] {
        &self.prices
    }
    pub fn get_timescale(&self) -> Timescale {
        self.timescale
    }
    pub fn get_newest_candle_time_ms(&self) -> u64 {
        self.newest_candle_time_ms
    }
    pub fn get_oldest_candle_time_ms(&self) -> u64 {
        self.oldest_candle_time_ms
    }
}
