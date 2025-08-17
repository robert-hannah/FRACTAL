// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;

// Package
use fractal_common::enums::feature_type::FeatureType;
use fractal_common::enums::timescale::Timescale;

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

    // The timescale this EMA instance operates on.
    timescale: Timescale,

    /// Enum describing the type of feature (SMA in this case).
    feature_type: FeatureType,

    /// The number of candles used in the moving average calculation.
    period: usize,

    /// The resulting SMA values for each candle in the fixed-length series.
    sma: [f32; SERIES_LENGTH],
}

impl SMA {
    /// Creates a new `SMA` feature with the given name and averaging period.
    ///
    /// # Arguments
    ///
    /// * `timescale`   - The time scale this MACD instance operates on.
    /// * `period`      - The number of candles over which to average each value.
    ///
    /// # Returns
    ///
    /// A new `SMA` instance with an empty feature array.
    pub fn new(timescale: Timescale, period: usize) -> Self {
        Self {
            name: format!("SMA_{}_{}", period, timescale.to_string()).into(),
            timescale,
            feature_type: FeatureType::SMA,
            period,
            sma: [0.0; SERIES_LENGTH],
        }
    }

    /// Computes the SMA value for a single candle, based on a slice of prices.
    ///
    /// # Arguments
    ///
    /// * `prices` - A slice of `f32` values, at least `self.period` long.
    ///
    /// # Returns
    ///
    /// * `Ok(f32)` - The average price over the given period.
    /// * `Err(String)` - If the slice is too short to compute the SMA.
    pub fn calc_sma_for_candle(&self, prices: &[f32]) -> Result<f32, String> {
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

        let sum: f32 = prices[0..self.period].iter().sum();
        Ok(sum / self.period as f32)
    }
}

impl Feature for SMA {
    /// Returns the type of this feature (SMA).
    fn get_feature_type(&self) -> &FeatureType {
        &self.feature_type
    }

    /// Returns the computed SMA values.
    fn get_feature_map(&self) -> HashMap<String, [f32; SERIES_LENGTH]> {
        let mut feature = HashMap::new();
        feature.insert("SMA".to_string(), self.sma.clone());
        feature
    }

    fn get_name(&self) -> String {
        self.name.clone()
    }

    fn get_timescale(&self) -> Timescale {
        self.timescale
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
    fn calculate(&mut self, prices: &[f32; MAX_CANDLE_HISTORY]) -> Result<(), String> {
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
