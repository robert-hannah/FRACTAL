// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::cmp::max;
use std::collections::HashMap;

// Package
use fractal_common::enums::feature_type::FeatureType;
use fractal_common::enums::timescale::Timescale;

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
#[derive(Debug, Clone)]
pub struct MACD {
    /// The name of this MACD instance, for logging and identification.
    name: String,

    // The timescale this MACD instance operates on.
    timescale: Timescale,

    /// Feature type (MACD)
    feature_type: FeatureType,

    /// Period for the short-term EMA (typically 12).
    macd_period_a: usize,

    /// Period for the long-term EMA (typically 26).
    macd_period_b: usize,

    /// Period for the EMA of the MACD line (typically 9).
    signal_period: usize,

    /// The MACD line (EMA_A - EMA_B)
    macd: [f32; SERIES_LENGTH],

    /// The signal line (EMA of MACD line)
    signal: [f32; SERIES_LENGTH],

    /// The histogram (MACD - Signal)
    histogram: [f32; SERIES_LENGTH],
}

impl MACD {
    /// Constructs a new MACD instance with zero-initialized MACD, signal, and histogram arrays.
    ///
    /// # Arguments
    /// * `timescale`       - The timescale this MACD instance operates on.
    /// * `macd_period_a`   - The short-term EMA period (e.g., 12).
    /// * `macd_period_b`   - The long-term EMA period (e.g., 26).
    /// * `signal_period`   - The signal line EMA period (e.g., 9).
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
                "MACD_{}_{}_{}_{}",
                macd_period_a,
                macd_period_b,
                signal_period,
                timescale.to_string()
            )
            .into(),
            timescale,
            feature_type: FeatureType::MACD,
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
    /// Returns the feature type enum variant corresponding to this feature.
    ///
    /// # Returns
    /// A reference to `FeatureType::MACD`.
    fn get_feature_type(&self) -> &FeatureType {
        &self.feature_type
    }

    /// Returns the computed MACD feature.
    fn get_feature_map(&self) -> HashMap<String, [f32; SERIES_LENGTH]> {
        let mut feature = HashMap::new();
        feature.insert("MACD".to_string(), self.macd.clone());
        feature.insert("SIGNAL".to_string(), self.signal.clone());
        feature.insert("HISTOGRAM".to_string(), self.histogram.clone());
        feature
    }

    fn get_name(&self) -> String {
        self.name.clone()
    }

    fn get_timescale(&self) -> Timescale {
        self.timescale
    }

    /// Calculates the MACD line, signal line, and histogram from a slice of historical price data.
    ///
    /// # Arguments
    /// * `prices` - A slice of `f32` containing historical price data.
    ///             Must have a length of at least `SERIES_LENGTH + max(macd_period_a, macd_period_b, signal_period)`.
    ///
    /// # Returns
    /// * `Ok(())` if the calculation succeeds.
    /// * `Err(String)` if:
    ///     - the input data is too short,
    ///     - or an internal EMA calculation fails,
    ///     - or slice-to-array conversion fails.
    fn calculate(&mut self, prices: &[f32; MAX_CANDLE_HISTORY]) -> Result<(), String> {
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

        // Calculate the MACD line using two EMAs
        // A is typically 12, B is typically 26
        let ema_a: EMA = EMA::new(self.timescale, self.macd_period_a);
        let ema_b: EMA = EMA::new(self.timescale, self.macd_period_b);

        // To calculate the signal line, we need to calculate the EMA of the MACD line which is the difference between EMA_A and EMA_B
        // So we need extra MACD values so we can calculate the EMA for the first (oldest) candle
        let start_point_count: usize = SERIES_LENGTH + self.signal_period; // THIS IS COUNT, NOT INDEX!
        // -1 as first value must be an index, not count. Loops are inclusive -> exclusive
        let mut previous_ema_a = ema_a.calc_initial_ema_previous(
            &prices[start_point_count - 1..start_point_count + self.macd_period_a],
        )?;
        let mut previous_ema_b = ema_b.calc_initial_ema_previous(
            &prices[start_point_count - 1..start_point_count + self.macd_period_b],
        )?;

        // Calculate the MACD line
        let mut macd: Vec<f32> = vec![0.0; start_point_count];
        for i in (0..start_point_count).rev() {
            previous_ema_a = ema_a.calc_ema_for_candle(&prices[i], &previous_ema_a);
            previous_ema_b = ema_b.calc_ema_for_candle(&prices[i], &previous_ema_b);
            macd[i] = previous_ema_a - previous_ema_b
        }

        // Although this is index, it's technically within an exlusive loop so all good
        self.macd = macd[0..SERIES_LENGTH]
            .try_into()
            .map_err(|_| "Slice conversion failed")?;

        // Calculate EMA of MACD line (signal)
        let signal_ema: EMA = EMA::new(self.timescale, self.signal_period);
        let mut previous_signal_ema =
            signal_ema.calc_initial_ema_previous(&macd[SERIES_LENGTH - 1..start_point_count])?;
        for i in (0..SERIES_LENGTH).rev() {
            previous_signal_ema = signal_ema.calc_ema_for_candle(&macd[i], &previous_signal_ema);
            self.signal[i] = previous_signal_ema
        }

        for i in 0..SERIES_LENGTH {
            self.histogram[i] = self.macd[i] - self.signal[i];
        }

        Ok(())
    }
}
