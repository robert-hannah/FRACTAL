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
use std::cmp::max;
use std::collections::HashMap;

// Package
use fractal_common::enums::ohlc::OHLC;
use fractal_common::enums::timescale::Timescale;
use fractal_common::messages::price::Price;

// Local
use crate::component::MAX_CANDLE_HISTORY;
use crate::component::SERIES_LENGTH;
use crate::features::ema::EMA;
use crate::features::feature::Feature;

/// Represents the MACD (Moving Average Convergence Divergence) indicator,
/// composed of the MACD line, signal line, and histogram.
///
/// This feature is used to identify momentum shifts and potential reversals
/// in market price action within the FRACTAL system.
///
/// Both the fast (A) and slow (B) EMAs are seeded from the oldest available price history,
/// anchored at the depth of the longer period (EMA_B), then propagated forward across the
/// full history before the output window. The signal EMA is similarly seeded from the oldest
/// available MACD values and propagated forward. This maximises convergence across all three
/// layers and matches the behaviour of standard charting platforms such as TradingView.
#[derive(Debug, Clone)]
pub struct MACD {
    /// The name of this MACD instance, for logging and identification.
    name: String,

    // The timescale this MACD instance operates on.
    timescale: Timescale,

    /// Period for the short-term EMA (typically 12).
    macd_period_a: usize,

    /// Period for the long-term EMA (typically 26).
    macd_period_b: usize,

    /// Period for the EMA of the MACD line (typically 9).
    signal_period: usize,

    /// The MACD line (EMA_A - EMA_B)
    macd: [f64; SERIES_LENGTH],

    /// The signal line (EMA of MACD line)
    signal: [f64; SERIES_LENGTH],

    /// The histogram (MACD - Signal)
    histogram: [f64; SERIES_LENGTH],
}

impl MACD {
    /// Constructs a new MACD instance with zero-initialized MACD, signal, and histogram arrays.
    ///
    /// # Arguments
    /// * `timescale`       - The timescale this MACD instance operates on.
    /// * `macd_period_a`   - The short-term EMA period (e.g. 12).
    /// * `macd_period_b`   - The long-term EMA period (e.g. 26).
    /// * `signal_period`   - The signal line EMA period (e.g. 9).
    ///
    /// # Returns
    /// A new `MACD` struct ready for calculation.
    pub fn new(
        timescale: Timescale,
        macd_period_a: usize,
        macd_period_b: usize,
        signal_period: usize,
    ) -> Self {
        Self {
            name: format!(
                "MACD_{}_{}_{}",
                macd_period_a,
                macd_period_b,
                signal_period,
            ).into(),
            timescale,
            macd_period_a,
            macd_period_b,
            signal_period,
            macd: [0.0; SERIES_LENGTH],
            signal: [0.0; SERIES_LENGTH],
            histogram: [0.0; SERIES_LENGTH],
        }
    }
}

impl Feature for MACD {
    fn get_name(&self) -> String {
        self.name.clone()
    }

    fn get_timescale(&self) -> Timescale {
        self.timescale
    }

    /// Returns the computed MACD feature.
    fn get_feature_map(&self) -> HashMap<String, [f64; SERIES_LENGTH]> {
        let mut feature = HashMap::new();
        feature.insert("MACD".to_string(), self.macd.clone());
        feature.insert("SIGNAL".to_string(), self.signal.clone());
        feature.insert("HISTOGRAM".to_string(), self.histogram.clone());
        feature
    }

    /// Calculates the MACD line, signal line, and histogram from a slice of historical price data.
    ///
    /// prices[0] is the newest candle; prices[MAX_CANDLE_HISTORY - 1] is the oldest.
    ///
    /// # Arguments
    /// * `prices` - A fixed-length array of close prices.
    ///             Must have a length of at least `SERIES_LENGTH + max(macd_period_a, macd_period_b, signal_period)`.
    ///             More history improves convergence — all available candles are used for warmup.
    ///
    /// # Returns
    /// * `Ok(())` if the calculation succeeds.
    /// * `Err(String)` if:
    ///     - the input data is too short,
    ///     - or an internal EMA calculation fails,
    ///     - or slice-to-array conversion fails.
    ///
    /// # Notes
    /// - EMA_A and EMA_B are both seeded at the depth of the longer period (EMA_B) and
    ///   propagated forward across the full price history before the output window.
    /// - The signal EMA is seeded from the oldest available MACD values and propagated
    ///   forward across all remaining MACD history before the output window.
    /// - Convergence warnings are logged independently for each layer: the MACD line EMAs
    ///   are checked against 2×/3× macd_period_b; the signal EMA against 2×/3× signal_period.
    fn calculate(&mut self, prices: &[Price; MAX_CANDLE_HISTORY]) -> Result<(), String> {
        // MACD operates on close prices only; shadow the OHLC input with a close-price array.
        let prices: [f64; MAX_CANDLE_HISTORY] = std::array::from_fn(|i| prices[i].get(OHLC::Close));

        let max_period = max(
            self.macd_period_a,
            max(self.macd_period_b, self.signal_period),
        );
        if prices.len() < (max_period + SERIES_LENGTH) {
            let error = format!(
                "Not enough data to calculate {}. Required: {}, Provided: {}",
                self.name,
                max_period + SERIES_LENGTH,
                prices.len()
            );
            log::error!("{}", error);
            return Err(error);
        }

        let n = prices.len();

        // Convergence warnings — checked independently per layer, each against its own period.
        //
        // Layer 1: MACD line EMAs (limited by the longer period, EMA_B).
        // macd_ema_warmup = steps between EMA seed and the output window.
        let macd_ema_warmup = n.saturating_sub(self.macd_period_b + SERIES_LENGTH);
        if macd_ema_warmup < 2 * self.macd_period_b {
            log::error!(
                "{}: insufficient MACD EMA warmup — only {} steps available before output window, \
                 need at least {} (2× period_b) for reliable convergence. \
                 MACD line values may be significantly seed-biased.",
                self.name, macd_ema_warmup, 2 * self.macd_period_b
            );
        } else if macd_ema_warmup < 3 * self.macd_period_b {
            log::warn!(
                "{}: limited MACD EMA warmup — {} steps available before output window; \
                 {} (3× period_b) recommended for full convergence. \
                 MACD line values may show slight seed bias.",
                self.name, macd_ema_warmup, 3 * self.macd_period_b
            );
        }

        // Layer 2: signal EMA (EMA of the MACD line, period = signal_period).
        // signal_warmup = steps between the signal seed and the output window.
        let signal_warmup = n.saturating_sub(self.macd_period_b + self.signal_period + SERIES_LENGTH);
        if signal_warmup < 2 * self.signal_period {
            log::error!(
                "{}: insufficient signal EMA warmup — only {} steps available before output window, \
                 need at least {} (2× signal_period) for reliable convergence. \
                 Signal values may be significantly seed-biased.",
                self.name, signal_warmup, 2 * self.signal_period
            );
        } else if signal_warmup < 3 * self.signal_period {
            log::warn!(
                "{}: limited signal EMA warmup — {} steps available before output window; \
                 {} (3× signal_period) recommended for full convergence. \
                 Signal values may show slight seed bias.",
                self.name, signal_warmup, 3 * self.signal_period
            );
        }

        // Calculate the MACD line using two EMAs
        // A is typically 12, B is typically 26
        let ema_a: EMA = EMA::new(self.timescale, self.macd_period_a);
        let ema_b: EMA = EMA::new(self.timescale, self.macd_period_b);

        // Seed both EMAs at the oldest depth dictated by the longer period (EMA_B).
        // EMA_A is anchored at the same point using period_a candles, so both EMAs
        // start propagating from the same position in history.
        // To calculate the signal line, we need to calculate the EMA of the MACD line which is the difference between EMA_A and EMA_B.
        // seed_start is the index into prices where both EMA seeds begin (oldest available for EMA_B).
        let seed_start = n - self.macd_period_b; // index of oldest EMA_B seed price
        let mut previous_ema_a = ema_a.calc_initial_ema_previous(
            &prices[seed_start..seed_start + self.macd_period_a],
        )?;
        let mut previous_ema_b = ema_b.calc_initial_ema_previous(
            &prices[seed_start..],
        )?;

        // Calculate the MACD line across the full available history.
        // macd_buf[0] = newest MACD value, macd_buf[seed_start - 1] = oldest.
        // Using a Vec of length n so the signal seed can index into the oldest MACD values.
        let mut macd_buf: Vec<f64> = vec![0.0; n];
        for i in (0..seed_start).rev() {
            previous_ema_a = ema_a.calc_ema_for_candle(&prices[i], &previous_ema_a);
            previous_ema_b = ema_b.calc_ema_for_candle(&prices[i], &previous_ema_b);
            macd_buf[i] = previous_ema_a - previous_ema_b
        }

        // Although this is index, it's technically within an exclusive loop, so all good
        self.macd = macd_buf[0..SERIES_LENGTH]
            .try_into()
            .map_err(|_| "Slice conversion failed")?;

        // Calculate EMA of MACD line (signal)
        // Seed from the oldest signal_period values in the full MACD buffer, giving maximum
        // warmup steps before the output window — same principle as the EMA fix above.
        let signal_ema: EMA = EMA::new(self.timescale, self.signal_period);
        let signal_seed_start = seed_start - self.signal_period; // oldest signal_period MACD values
        let mut previous_signal_ema = signal_ema.calc_initial_ema_previous(
            &macd_buf[signal_seed_start..seed_start],
        )?;

        // Propagate signal EMA forward across all remaining MACD history.
        // Only store values once i falls within the output window (i < SERIES_LENGTH).
        for i in (0..signal_seed_start).rev() {
            previous_signal_ema = signal_ema.calc_ema_for_candle(&macd_buf[i], &previous_signal_ema);
            if i < SERIES_LENGTH {
                self.signal[i] = previous_signal_ema;
            }
        }

        for i in 0..SERIES_LENGTH {
            self.histogram[i] = self.macd[i] - self.signal[i];
        }

        Ok(())
    }
}
