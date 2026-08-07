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

/// The Relative Strength Index (RSI) is a momentum oscillator that measures the speed
/// and change of price movements, typically used to identify overbought or oversold conditions.
///
/// RSI values range from 0 to 100, and are calculated using the average gains and losses over a specified period.
/// Common thresholds for interpreting RSI are:
/// - Overbought: RSI > 70
/// - Oversold: RSI < 30
///
/// This implementation uses Wilder's smoothing method (the original and standard RSI calculation),
/// which applies exponential smoothing with a factor of `1/period` to the running average gain and loss.
/// This matches the values produced by TradingView and most charting platforms.
///
/// The seed is bootstrapped from a simple average of the oldest `period` deltas in the available history,
/// then Wilder's smoothing is propagated forward across all remaining candles before the output window.
/// With MAX_CANDLE_HISTORY = 250, this gives ~200+ warmup steps before any output value is written,
/// ensuring the smoothing has fully converged.
///
/// The formula is:
///
/// ```text
/// RSI = 100 - (100 / (1 + RS))
/// where RS = avg_gain / avg_loss
/// and   avg_gain = prev_avg_gain * (period - 1) / period + current_gain / period
/// ```
///
/// A neutral RSI value is typically around 50, indicating neither overbought nor oversold conditions.
#[derive(Debug, Clone)]
pub struct RSI {
    /// The human-readable name of this RSI instance.
    name: String,

    // The timescale this RSI instance operates on.
    timescale: Timescale,

    /// The lookback period used to calculate RSI (typically 14).
    period: usize,

    /// The resulting RSI values for each candle in the fixed-length series.
    rsi: [f64; SERIES_LENGTH],
}

impl RSI {
    /// Constructs a new `RSI` feature with the specified lookback period.
    ///
    /// # Arguments
    ///
    /// * `timescale`       - The timescale this RSI instance operates on.
    /// * `period`          - The number of periods (typically 14) used in the RSI calculation. This defines the smoothing window.
    ///
    /// # Returns
    ///
    /// A new `RSI` instance initialised with the given `name` and `period`.
    pub fn new(timescale: Timescale, period: usize) -> Self {
        Self {
            name: format!("RSI_{}", period).into(),
            timescale,
            period,
            rsi: [0.0; SERIES_LENGTH],
        }
    }
}

impl Feature for RSI {
    fn get_name(&self) -> String {
        self.name.clone()
    }

    fn get_timescale(&self) -> Timescale {
        self.timescale
    }

    /// Returns the computed RSI values.
    ///
    /// This function provides access to the computed RSI values stored in the `rsi` array.
    ///
    /// # Returns
    ///
    /// A `HashMap` where the key is `"RSI"` and the value is the array of computed RSI values.
    fn get_feature_map(&self) -> HashMap<String, [f64; SERIES_LENGTH]> {
        let mut feature = HashMap::new();
        feature.insert("RSI".to_string(), self.rsi.clone());
        feature
    }

    /// Computes the RSI values for the given price data using Wilder's smoothing method.
    ///
    /// This function calculates the RSI for a series of historical price data by seeding an initial
    /// average gain/loss from the oldest available data, then propagating Wilder's exponential smoothing
    /// forward across all remaining candles before writing the newest SERIES_LENGTH output values.
    ///
    /// prices[0] is the newest candle; prices[MAX_CANDLE_HISTORY - 1] is the oldest.
    ///
    /// # Arguments
    ///
    /// * `prices` - A fixed-length array of close prices. The length must be at least `period + SERIES_LENGTH + 1`
    ///   to ensure there is enough data for the seed and the full output window.
    ///
    /// # Returns
    ///
    /// `Ok(())` if the RSI values are successfully computed, or `Err(String)` if the input data is insufficient.
    fn calculate(&mut self, prices: &[Price; MAX_CANDLE_HISTORY]) -> Result<(), String> {
        // RSI operates on close prices only; shadow the OHLC input with a close-price array.
        let prices: [f64; MAX_CANDLE_HISTORY] = std::array::from_fn(|i| prices[i].get(OHLC::Close));

        // Ensure there is enough data to calculate the RSI
        if prices.len() < (self.period + SERIES_LENGTH + 1) {
            let error = format!(
                "Not enough data to calculate {}. Required: {}, Provided: {}",
                self.name,
                self.period + SERIES_LENGTH,
                prices.len()
            );
            log::error!("{}", error);
            return Err(error);
        }

        let n = prices.len();

        // Step 1: Seed - compute a simple average gain/loss over the oldest `period` deltas.
        // prices[0] = newest, prices[n-1] = oldest, so the oldest deltas are at the high-index end.
        let mut avg_gain = 0.0f64;
        let mut avg_loss = 0.0f64;
        for i in (n - 1 - self.period)..(n - 1) {
            let change = prices[i] - prices[i + 1]; // prices[i] is newer than prices[i + 1]
            if change > 0.0 {
                avg_gain += change; // Accumulate gains
            } else {
                avg_loss += change.abs(); // Accumulate losses
            }
        }
        avg_gain /= self.period as f64;
        avg_loss /= self.period as f64;

        // Step 2: Wilder's smoothing - propagate forward from the seed toward the newest candle.
        // alpha = 1/period is Wilder's smoothing factor, equivalent to EMA with that alpha.
        // The loop counts down from high index (old) to 0 (new), matching the prices array layout.
        // RSI values are only written once i falls within the output window (i < SERIES_LENGTH),
        // giving ~200+ warmup steps before any output is produced, ensuring full convergence.
        let alpha = 1.0 / self.period as f64;
        let mut rsi_buf = [0.0f64; SERIES_LENGTH];

        for i in (0..(n - 1 - self.period)).rev() {
            let change = prices[i] - prices[i + 1]; // prices[i] is newer than prices[i + 1]

            // Apply Wilder's smoothing to the running average gain and loss
            avg_gain = avg_gain * (1.0 - alpha) + change.max(0.0) * alpha;
            avg_loss = avg_loss * (1.0 - alpha) + (-change).max(0.0) * alpha;

            // Calculate and store the RSI value based on average gain and loss
            if i < SERIES_LENGTH {
                rsi_buf[i] = if avg_loss == 0.0 && avg_gain == 0.0 {
                    50.0 // Neutral RSI
                } else if avg_loss == 0.0 {
                    100.0 // Overbought RSI (if there's no loss, RSI is 100)
                } else if avg_gain == 0.0 {
                    0.0 // Oversold RSI (if there's no gain, RSI is 0)
                } else {
                    let rs = avg_gain / avg_loss;
                    100.0 - (100.0 / (1.0 + rs)) // Standard RSI formula
                };
            }
        }

        self.rsi = rsi_buf;
        Ok(())
    }
}
