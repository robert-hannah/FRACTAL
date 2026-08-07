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
use std::collections::VecDeque;
use fractal_common::enums::ohlc::OHLC;

// Package
use fractal_common::enums::timescale::Timescale;
use fractal_common::messages::price::Price;

// Local
use crate::component::MAX_CANDLE_HISTORY;


#[derive(Clone, Debug)]
pub struct PriceHistory {
    timescale: Timescale,
    all_price_data: VecDeque<Price>, // Additionally, good to avoid arrays here as this could lead to stack overflow
    current_candle_time: u64,
    validate_continuous_history_all: bool,
    validate_continuous_history_m1: bool,
}

impl PriceHistory {
    pub fn new(
        timescale: Timescale,
        validate_continuous_history_all: bool,
        validate_continuous_history_m1: bool
    ) -> Self {
        Self {
            timescale,
            all_price_data: VecDeque::with_capacity(MAX_CANDLE_HISTORY),
            current_candle_time: 0,
            validate_continuous_history_all,
            validate_continuous_history_m1
        }
    }

    /// Grab latest n prices/candles to be used in various validations
    pub fn get_latest_prices(&self, count: usize) -> Vec<Price> {
        log::trace!(
            "Fetching last {} prices for timescale: {} for data cleaning",
            count,
            self.timescale.to_string()
        );
        // to_vec performs deep copies <3
        self.all_price_data.iter().take(count).cloned().collect()
    }

    pub fn append_price(&mut self, mut price: Price) {
        // Round price timestamp to the nearest timescale
        price.round_down_timestamp(self.timescale);

        // Drop candles older than the current newest — handles network reordering and
        // reconnection bursts where the exchange replays historical candles on subscribe.
        if price.get_timestamp_ms() < self.current_candle_time {
            log::warn!(
                "Dropping stale candle: ts={} is behind current={} for timescale {:?}",
                price.get_timestamp_ms(),
                self.current_candle_time,
                self.timescale,
            );
            return;
        }

        if self.current_candle_time != price.get_timestamp_ms() {
            // Timestamps don't match, new candle
            self.current_candle_time = price.get_timestamp_ms();

            // Add new candle to the history
            // Remove the oldest candle if we have reached the max history size
            self.all_price_data.push_front(price.clone());
            if self.all_price_data.len() > MAX_CANDLE_HISTORY {
                self.all_price_data.pop_back();
            }
        } else {
            // Timestamps match, update the current candle
            // Not updating open as open will be for the M1 candle, not whatever ts this is
            if self.all_price_data[0].get(OHLC::High) < price.get(OHLC::High) {
                self.all_price_data[0].set(OHLC::High, price.get(OHLC::High));
            }
            if self.all_price_data[0].get(OHLC::Low) > price.get(OHLC::Low) {
                self.all_price_data[0].set(OHLC::Low, price.get(OHLC::Low));
            }
            self.all_price_data[0].set(OHLC::Close, price.get(OHLC::Close));
        }
    }

    /// Checks candles are complete and in order
    pub fn is_valid_history(&self) -> bool {
        // Check if the history is empty
        if self.all_price_data.is_empty() {
            log::warn!(
                "Price history is empty for timescale: {}",
                self.timescale.to_string()
            );
            return false;
        }

        if self.all_price_data.len() != MAX_CANDLE_HISTORY {
            log::warn!(
                "Price history for {}: {}/{}",
                self.timescale.to_string(),
                self.all_price_data.len(),
                MAX_CANDLE_HISTORY
            );
            return false;
        }

        // Check if full validation is enabled, if not, return true
        // Separate toggle applied to M1 - where the timings are most choppy
        if self.timescale == Timescale::M1 {
            if self.validate_continuous_history_m1 {
                self.validate_full_history()
            } else {
                log::warn!("Continuous history validation check disabled for M1 timescale.");
                true
            }
        }
        else {
            if self.validate_continuous_history_all {
                self.validate_full_history()
            } else {
                log::warn!("Continuous history validation check disabled for ALL timescales.");
                true
            }
        }
    }

    pub fn get_all_prices(&self) -> Option<[Price; MAX_CANDLE_HISTORY]> {
        if self.all_price_data.len() != MAX_CANDLE_HISTORY {
            return None;
        }

        Some(
            self.all_price_data
                .iter()
                .cloned()
                .collect::<Vec<Price>>()
                .try_into()
                .unwrap(), // Safe here because length is already checked
        )
    }

    fn validate_full_history(&self) -> bool {
        let time_delta = self.timescale.as_secs() as u64 * 1000;
        for i in 1..self.all_price_data.len() {
            // Check the candle timestamps are continuous
            // Will disable this for test data as it's not always continuous
            if self.all_price_data[i].get_timestamp_ms()
                != self.all_price_data[i - 1].get_timestamp_ms() - time_delta
            {
                log::warn!(
                    "Price history timestamps are not continuous for timescale: {}",
                    self.timescale.to_string()
                );
                return false;
            }

            // Check if the candle is valid
            if !self.all_price_data[i - 1].is_valid() {
                log::warn!("Candle carried an invalid flag");
                return false;
            }
        }

        // The loop checks indices [0..len-2] via [i-1]; check the oldest candle explicitly
        if !self.all_price_data[self.all_price_data.len() - 1].is_valid() {
            log::warn!("Candle carried an invalid flag");
            return false;
        }

        true
    }
}
