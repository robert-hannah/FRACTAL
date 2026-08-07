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

/// The Average True Range (ATR) is a volatility indicator that measures the average
/// magnitude of price movement over a specified period. Unlike most of the other
/// features in this component, ATR consumes the full OHLC candle (high, low and the
/// previous close) rather than close prices alone.
///
/// ATR is always non-negative and is expressed in the same units as price (it is an
/// absolute measure of range, not a bounded oscillator). Larger values indicate higher
/// volatility; values near zero indicate a quiet, range-bound market.
///
/// The True Range (TR) for a candle is the greatest of:
/// - the current high minus the current low,
/// - the absolute difference between the current high and the previous close,
/// - the absolute difference between the current low and the previous close.
///
/// Including the previous close captures gaps between candles that a simple high-low
/// range would miss.
///
/// This implementation uses Wilder's smoothing method (the original and standard ATR
/// calculation), which applies exponential smoothing with a factor of `1/period` to the
/// running average true range. This matches the values produced by TradingView and most
/// charting platforms.
///
/// The seed is bootstrapped from a simple average of the oldest `period` true ranges in
/// the available history, then Wilder's smoothing is propagated forward across all
/// remaining candles before the output window. With MAX_CANDLE_HISTORY = 250, this gives
/// ~200+ warmup steps before any output value is written, ensuring the smoothing has fully
/// converged.
///
/// The formula is:
///
/// ```text
/// TR    = max(high - low, |high - prev_close|, |low - prev_close|)
/// ATR   = prev_ATR * (period - 1) / period + TR / period
/// ```
#[derive(Debug, Clone)]
pub struct ATR {
    /// The human-readable name of this ATR instance.
    name: String,

    // The timescale this ATR instance operates on.
    timescale: Timescale,

    /// The lookback period used to calculate ATR (typically 14).
    period: usize,

    /// The resulting ATR values for each candle in the fixed-length series.
    atr: [f64; SERIES_LENGTH],
}

impl ATR {
    /// Constructs a new `ATR` feature with the specified lookback period.
    ///
    /// # Arguments
    ///
    /// * `timescale`       - The timescale this ATR instance operates on.
    /// * `period`          - The number of periods (typically 14) used in the ATR calculation. This defines the smoothing window.
    ///
    /// # Returns
    ///
    /// A new `ATR` instance initialised with the given `timescale` and `period`.
    pub fn new(timescale: Timescale, period: usize) -> Self {
        Self {
            name: format!("ATR_{}", period).into(),
            timescale,
            period,
            atr: [0.0; SERIES_LENGTH],
        }
    }

    /// Computes the True Range for a single candle given the current high and low and the
    /// previous (older) candle's close.
    ///
    /// True Range is the greatest of the current high-low range and the two gap-adjusted
    /// ranges relative to the previous close. It is always non-negative.
    fn true_range(high: f64, low: f64, prev_close: f64) -> f64 {
        let high_low = high - low;
        let high_prev_close = (high - prev_close).abs();
        let low_prev_close = (low - prev_close).abs();
        high_low.max(high_prev_close).max(low_prev_close)
    }
}

impl Feature for ATR {
    fn get_name(&self) -> String {
        self.name.clone()
    }

    fn get_timescale(&self) -> Timescale {
        self.timescale
    }

    /// Returns the computed ATR values.
    ///
    /// # Returns
    ///
    /// A `HashMap` where the key is `"ATR"` and the value is the array of computed ATR values.
    fn get_feature_map(&self) -> HashMap<String, [f64; SERIES_LENGTH]> {
        let mut feature = HashMap::new();
        feature.insert("ATR".to_string(), self.atr.clone());
        feature
    }

    /// Computes the ATR values for the given OHLC data using Wilder's smoothing method.
    ///
    /// This function calculates the ATR for a series of historical candles by seeding an
    /// initial average true range from the oldest available data, then propagating Wilder's
    /// exponential smoothing forward across all remaining candles before writing the newest
    /// SERIES_LENGTH output values.
    ///
    /// prices[0] is the newest candle; prices[MAX_CANDLE_HISTORY - 1] is the oldest. The True
    /// Range of a candle depends on the previous (older) candle's close, so the oldest candle
    /// has no defined True Range and is used only as the first "previous close".
    ///
    /// # Arguments
    ///
    /// * `prices` - A fixed-length array of OHLC candles. The length must be at least
    ///   `period + SERIES_LENGTH + 1` to ensure there is enough data for the seed and the
    ///   full output window (the `+ 1` accounts for the previous close of the oldest True Range).
    ///
    /// # Returns
    ///
    /// `Ok(())` if the ATR values are successfully computed, or `Err(String)` if the input data is insufficient.
    fn calculate(&mut self, prices: &[Price; MAX_CANDLE_HISTORY]) -> Result<(), String> {
        // Ensure there is enough data to calculate the ATR
        if prices.len() < (self.period + SERIES_LENGTH + 1) {
            let error = format!(
                "Not enough data to calculate {}. Required: {}, Provided: {}",
                self.name,
                self.period + SERIES_LENGTH + 1,
                prices.len()
            );
            log::error!("{}", error);
            return Err(error);
        }

        let n = prices.len();

        // Step 1: Seed - compute a simple average true range over the oldest `period` candles.
        // prices[0] = newest, prices[n-1] = oldest. The True Range of candle i depends on the
        // close of candle i + 1 (the older neighbour), so the oldest True Ranges sit at the
        // high-index end, in the range (n - 1 - period)..(n - 1).
        let mut avg_tr = 0.0f64;
        for i in (n - 1 - self.period)..(n - 1) {
            avg_tr += Self::true_range(
                prices[i].get(OHLC::High),
                prices[i].get(OHLC::Low),
                prices[i + 1].get(OHLC::Close), // prices[i + 1] is older than prices[i]
            );
        }
        avg_tr /= self.period as f64;

        // Step 2: Wilder's smoothing - propagate forward from the seed toward the newest candle.
        // alpha = 1/period is Wilder's smoothing factor, equivalent to an EMA with that alpha.
        // The loop counts down from high index (old) to 0 (new), matching the prices array layout.
        // ATR values are only written once i falls within the output window (i < SERIES_LENGTH),
        // giving ~200+ warmup steps before any output is produced, ensuring full convergence.
        let alpha = 1.0 / self.period as f64;
        let mut atr_buf = [0.0f64; SERIES_LENGTH];

        for i in (0..(n - 1 - self.period)).rev() {
            let tr = Self::true_range(
                prices[i].get(OHLC::High),
                prices[i].get(OHLC::Low),
                prices[i + 1].get(OHLC::Close), // prices[i + 1] is older than prices[i]
            );

            // Apply Wilder's smoothing to the running average true range
            avg_tr = avg_tr * (1.0 - alpha) + tr * alpha;

            // Store the ATR value once within the output window
            if i < SERIES_LENGTH {
                atr_buf[i] = avg_tr;
            }
        }

        self.atr = atr_buf;
        Ok(())
    }
}
