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
use crate::features::sma::SMA;

/// Represents an Exponential Moving Average (EMA) feature used for technical analysis
/// in the FRACTAL system. The EMA provides a smoothed price series that gives more
/// weight to recent data points, helping to identify market trends.
///
/// Each instance tracks the EMA values for a fixed-length series (`SERIES_LENGTH`)
/// using a specified `period` to determine the smoothing factor.
///
/// The initial EMA is seeded from the SMA of the oldest `period` candles in the full
/// available history, then Wilder's-style smoothing is propagated forward across all
/// remaining candles before the output window. This maximises convergence and matches
/// the behaviour of standard charting platforms such as TradingView.
#[derive(Debug, Clone)]
pub struct EMA {
    /// The name of this EMA instance, for logging and identification.
    name: String,

    // The timescale this EMA instance operates on.
    timescale: Timescale,

    /// The lookback period used to calculate the EMA.
    period: usize,

    /// The calculated EMA values for each candle in the series.
    ema: [f64; SERIES_LENGTH],
}

impl EMA {
    /// Creates a new EMA instance with the specified name and lookback period.
    ///
    /// # Arguments
    /// * `timescale`       - The timescale this EMA instance operates on.
    /// * `period`          - The number of periods used to calculate the smoothing factor.
    ///
    /// # Returns
    /// A new `EMA` struct with zero-initialised values.
    pub fn new(timescale: Timescale, period: usize) -> Self {
        Self {
            name: format!("EMA_{}", period).into(),
            timescale,
            period,
            ema: [0.0; SERIES_LENGTH],
        }
    }

    /// Calculates the EMA for a single candle using the given current price
    /// and the previous EMA value.
    ///
    /// # Arguments
    /// * `current_price` - The current candle’s closing price.
    /// * `previous_ema` - The EMA value from the previous candle.
    ///
    /// # Returns
    /// The calculated EMA value for the current candle.
    ///
    /// # Formula
    /// EMA = (Price × k) + (Previous_EMA × (1 − k)),
    /// where k = 2 / (period + 1)
    /// and Previous_EMA is the SMA value for the period candles as an initialiser, and then the previous EMA after that
    pub fn calc_ema_for_candle(&self, current_price: &f64, previous_ema: &f64) -> f64 {
        let k = 2.0 / (self.period as f64 + 1.0);
        (current_price * k) + (previous_ema * (1.0 - k))
    }

    pub fn calc_initial_ema_previous(&self, prices: &[f64]) -> Result<f64, String> {
        // Find the first EMA value using the SMA
        let sma_feature = SMA::new(self.timescale, self.period);
        match sma_feature.calc_sma_for_candle(prices) {
            Ok(ema) => Ok(ema),
            Err(e) => {
                log::error!("Error calculating EMA: {}", e);
                Err(e)
            }
        }
    }
}

impl Feature for EMA {
    fn get_name(&self) -> String {
        self.name.clone()
    }

    fn get_timescale(&self) -> Timescale {
        self.timescale
    }

    /// Returns the calculated EMA series.
    fn get_feature_map(&self) -> HashMap<String, [f64; SERIES_LENGTH]> {
        let mut feature = HashMap::new();
        feature.insert("EMA".to_string(), self.ema.clone());
        feature
    }

    /// Calculates the full EMA series for a given slice of price data.
    ///
    /// prices[0] is the newest candle; prices[MAX_CANDLE_HISTORY - 1] is the oldest.
    ///
    /// # Arguments
    /// * `prices` - A fixed-length array of close prices, with a length of at least
    ///   `SERIES_LENGTH + period`.
    ///
    /// # Returns
    /// * `OK(())` if the EMA values were successfully calculated.
    /// * `Err(String)` if there was insufficient data or a calculation error.
    ///
    /// # Notes
    /// - The EMA is seeded from the SMA of the oldest `period` candles in the full history.
    /// - Smoothing is then propagated forward (old → new) across all remaining candles.
    /// - Values are only written to the output array once i falls within the output window
    ///   (i < SERIES_LENGTH), giving the maximum possible warmup before any result is stored.
    /// - A warning is logged if the available warmup steps fall below 3× or 2× the period,
    ///   as convergence may be insufficient for the EMA to fully forget its seed value.
    fn calculate(&mut self, prices: &[Price; MAX_CANDLE_HISTORY]) -> Result<(), String> {
        // EMA operates on close prices only; shadow the OHLC input with a close-price array.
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

        let n = prices.len();

        // Convergence warnings: EMA needs roughly 2–3× period warmup steps to forget its seed.
        // warmup_steps = candles between the seed window and the output window.
        let warmup_steps = n.saturating_sub(self.period + SERIES_LENGTH);
        if warmup_steps < 2 * self.period {
            log::error!(
                "{}: insufficient warmup — only {} steps available before output window, \
                 need at least {} (2× period) for reliable convergence. \
                 EMA values may be significantly seed-biased.",
                self.name, warmup_steps, 2 * self.period
            );
        } else if warmup_steps < 3 * self.period {
            log::warn!(
                "{}: limited warmup — {} steps available before output window; \
                 {} (3× period) recommended for full convergence. \
                 Values may show slight seed bias.",
                self.name, warmup_steps, 3 * self.period
            );
        }

        // Seed the EMA using a simple moving average over the oldest `period` prices in history.
        // This will unpack the result and auto return error if there is one. Neat!
        let mut previous_ema = self.calc_initial_ema_previous(&prices[n - self.period..])?;

        // Propagate EMA forward (high index = old, low index = new) across all available history.
        // Only store values once i falls within the output window (i < SERIES_LENGTH).
        // Everything before that is pure warmup — the further from the seed, the more converged.
        for i in (0..n - self.period).rev() {
            let ema_val = self.calc_ema_for_candle(&prices[i], &previous_ema);
            previous_ema = ema_val;
            if i < SERIES_LENGTH {
                self.ema[i] = ema_val;
            }
        }

        Ok(())
    }
}
