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
use crate::features::sma::SMA;

/// Represents an Exponential Moving Average (EMA) feature used for technical analysis
/// in the FRACTAL system. The EMA provides a smoothed price series that gives more
/// weight to recent data points, helping to identify market trends.
///
/// Each instance tracks the EMA values for a fixed-length series (`SERIES_LENGTH`)
/// using a specified `period` to determine the smoothing factor.
///
/// The initial EMA value is seeded using the corresponding Simple Moving Average (SMA).
#[derive(Debug, Clone)]
pub struct EMA {
    /// The name of this EMA instance, for logging and identification.
    name: String,

    // The timescale this EMA instance operates on.
    timescale: Timescale,

    /// The type of feature, used to classify this as an EMA.
    feature_type: FeatureType,

    /// The lookback period used to calculate the EMA.
    period: usize,

    /// The calculated EMA values for each candle in the series.
    ema: [f32; SERIES_LENGTH],
}

impl EMA {
    /// Creates a new EMA instance with the specified name and lookback period.
    ///
    /// # Arguments
    /// * `timescale`       - The time scale this MACD instance operates on.
    /// * `period`          - The number of periods used to calculate the smoothing factor.
    ///
    /// # Returns
    /// A new `EMA` struct with zero-initialized values.
    pub fn new(timescale: Timescale, period: usize) -> Self {
        Self {
            name: format!("EMA_{}_{}", period, timescale.to_string()).into(),
            timescale,
            feature_type: FeatureType::EMA,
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
    pub fn calc_ema_for_candle(&self, current_price: &f32, previous_ema: &f32) -> f32 {
        let k = 2.0 / (self.period as f32 + 1.0);
        (current_price * k) + (previous_ema * (1.0 - k))
    }

    pub fn calc_initial_ema_previous(&self, prices: &[f32]) -> Result<f32, String> {
        // Find the first EMA value using the SMA
        let sma_feature = SMA::new(self.timescale, self.period);
        match sma_feature.calc_sma_for_candle(prices) {
            Ok(ema) => return Ok(ema),
            Err(e) => {
                log::error!("Error calculating EMA: {}", e);
                return Err(e);
            }
        }
    }
}

impl Feature for EMA {
    /// Returns the feature type of this struct (`FeatureType::EMA`).
    fn get_feature_type(&self) -> &FeatureType {
        &self.feature_type
    }

    /// Returns the calculated EMA series.
    fn get_feature_map(&self) -> HashMap<String, [f32; SERIES_LENGTH]> {
        let mut feature = HashMap::new();
        feature.insert("EMA".to_string(), self.ema.clone());
        feature
    }

    fn get_name(&self) -> String {
        self.name.clone()
    }

    fn get_timescale(&self) -> Timescale {
        self.timescale
    }

    /// Calculates the full EMA series for a given slice of price data.
    ///
    /// # Arguments
    /// * `prices` - A slice of historical price data, with a length of at least
    ///   `SERIES_LENGTH + period`.
    ///
    /// # Returns
    /// * `Ok(())` if the EMA values were successfully calculated.
    /// * `Err(String)` if there was insufficient data or a calculation error.
    ///
    /// # Notes
    /// - The EMA series is calculated from oldest to most recent.
    /// - The first EMA is seeded using a Simple Moving Average over the period.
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

        // Seed the EMA using a simple moving average over the oldest window
        // This will unpack the result and auto return error if there is one. Neat!
        let mut previous_ema = self
            .calc_initial_ema_previous(&prices[SERIES_LENGTH - 1..SERIES_LENGTH + self.period])?;

        // Calculate the EMA values in reverse order (from oldest to newest)
        // SERIES_LENGTH-1..0
        for i in (0..SERIES_LENGTH).rev() {
            self.ema[i] = self.calc_ema_for_candle(&prices[i], &previous_ema);
            previous_ema = self.ema[i];
        }

        Ok(())
    }
}
