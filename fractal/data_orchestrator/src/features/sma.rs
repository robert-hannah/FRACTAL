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
use fractal_common::enums::ohlc::OHLC;
use fractal_common::enums::timescale::Timescale;
use fractal_common::messages::price::Price;

// Local
use crate::component::MAX_CANDLE_HISTORY;
use crate::component::SERIES_LENGTH;
use crate::features::feature::Feature;

/// A simple moving average (SMA) feature used for technical analysis of candlestick data.
///
/// The `SMA` struct stores a fixed-length buffer of computed simple moving averages
/// over a specified time period. It implements the [`Feature`] trait and is used
/// within the FRACTAL framework as a pluggable technical indicator.
///
/// The SMA is computed using a sliding window over the input `prices`, averaging the
/// values in each window of size `period`.
#[derive(Debug, Clone)]
pub struct SMA {
    /// Name of the feature (used for logging and display purposes).
    name: String,

    // The timescale this SMA instance operates on.
    timescale: Timescale,

    /// The number of candles used in the moving average calculation.
    period: usize,

    /// The resulting SMA values for each candle in the fixed-length series.
    sma: [f64; SERIES_LENGTH],
}

impl SMA {
    /// Creates a new `SMA` feature with the given name and averaging period.
    ///
    /// # Arguments
    ///
    /// * `timescale`   - The timescale this SMA instance operates on.
    /// * `period`      - The number of candles over which to average each value.
    ///
    /// # Returns
    ///
    /// A new `SMA` instance with an empty feature array.
    pub fn new(timescale: Timescale, period: usize) -> Self {
        Self {
            name: format!("SMA_{}", period).into(),
            timescale,
            period,
            sma: [0.0; SERIES_LENGTH],
        }
    }

    /// Computes the SMA value for a single candle, based on a slice of prices.
    ///
    /// # Arguments
    ///
    /// * `prices` - A slice of `f64` values, at least `self.period` long.
    ///
    /// # Returns
    ///
    /// * `Ok(f64)` - The average price over the given period.
    /// * `Err(String)` - If the slice is too short to compute the SMA.
    pub fn calc_sma_for_candle(&self, prices: &[f64]) -> Result<f64, String> {
        if prices.len() < (self.period) {
            let error = format!(
                "Not enough data to calculate {}. Required: {}, Provided: {}",
                self.name,
                self.period,
                prices.len()
            );
            log::error!("{}", error);
            return Err(error);
        }

        let sum: f64 = prices[0..self.period].iter().sum();
        Ok(sum / self.period as f64)
    }
}

impl Feature for SMA {
    fn get_name(&self) -> String {
        self.name.clone()
    }

    fn get_timescale(&self) -> Timescale {
        self.timescale
    }

    /// Returns the computed SMA values.
    fn get_feature_map(&self) -> HashMap<String, [f64; SERIES_LENGTH]> {
        let mut feature = HashMap::new();
        feature.insert("SMA".to_string(), self.sma.clone());
        feature
    }

    /// Computes the full SMA series from the provided historical price data.
    ///
    /// The input `prices` must be at least `period + SERIES_LENGTH` elements long,
    /// to allow for full computation of all SMA values in the buffer.
    ///
    /// # Arguments
    ///
    /// * `prices` - A slice of historical prices, ordered from newest to oldest.
    ///
    /// # Returns
    ///
    /// * `Ok(())` - If the SMA series was successfully computed.
    /// * `Err(String)` - If the input does not contain enough data.
    fn calculate(&mut self, prices: &[Price; MAX_CANDLE_HISTORY]) -> Result<(), String> {
        // SMA operates on close prices only; shadow the OHLC input with a close-price array.
        let prices: [f64; MAX_CANDLE_HISTORY] = std::array::from_fn(|i| prices[i].get(OHLC::Close));

        if prices.len() < (self.period + SERIES_LENGTH) {
            let error = format!(
                "Not enough data to calculate {}. Required: {}, Provided: {}",
                self.name,
                self.period + SERIES_LENGTH,
                prices.len()
            );
            log::error!("{}", error);
            return Err(error);
        }

        for i in 0..self.sma.len() {
            // This will send errors upwards if there is one
            self.sma[i] = self.calc_sma_for_candle(&prices[i..(i + self.period)])?;
        }

        Ok(())
    }
}
