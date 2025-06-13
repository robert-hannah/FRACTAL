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
use crate::features::feature::Feature;
use crate::component::SERIES_LENGTH;
use crate::component::MAX_CANDLE_HISTORY;


/// The Relative Strength Index (RSI) is a momentum oscillator that measures the speed
/// and change of price movements, typically used to identify overbought or oversold conditions.
///
/// RSI values range from 0 to 100, and are calculated using the average gains and losses over a specified period. 
/// Common thresholds for interpreting RSI are:
/// - Overbought: RSI > 70
/// - Oversold:  RSI < 30
/// 
/// This implementation calculates the RSI using a standard 14-period lookback window, which is typical for many 
/// trading strategies. The formula used is:
/// 
/// ```text
/// RSI = 100 - (100 / (1 + RS))
/// where RS = average gain / average loss
/// ```
/// 
/// A neutral RSI value is typically around 50, indicating neither overbought nor oversold conditions.
#[derive(Debug, Clone)]
pub struct RSI {
    /// The human-readable name of this RSI instance.
    name: String,

    // The timescale this RSI instance operates on.
    timescale: Timescale,

    /// Enum describing the type of this feature.
    feature_type: FeatureType,

    /// The lookback period used to calculate RSI (typically 14).
    period: usize,

    /// The resulting RSI values for each candle in the fixed-length series.
    rsi: [f32; SERIES_LENGTH],
}

impl RSI {
    /// Constructs a new `RSI` feature with the specified lookback period.
    ///
    /// # Arguments
    ///
    /// * `timescale`       - The time scale this MACD instance operates on.
    /// * `period`          - The number of periods (typically 14) used in the RSI calculation. This defines the lookback window.
    ///
    /// # Returns
    ///
    /// A new `RSI` instance initialized with the given `name` and `period`.
    pub fn new(timescale: Timescale, period: usize) -> Self {
        Self {
            name: format!("RSI_{}_{}", period, timescale.to_string()).into(),
            timescale,
            feature_type: FeatureType::RSI,
            period,
            rsi: [0.0; SERIES_LENGTH],
        }
    }
}

impl Feature for RSI {
    /// Returns the feature type of this RSI indicator.
    ///
    /// # Returns
    ///
    /// A reference to the `FeatureType::RSI` enum variant.
    fn get_feature_type(&self) -> &FeatureType {
        &self.feature_type
    }

    /// Returns the computed RSI values.
    ///
    /// This function provides access to the computed RSI values stored in the `rsi` array.
    ///
    /// # Returns
    ///
    /// A `HashMap` where the key is `"RSI"` and the value is the array of computed RSI values.
    fn get_feature_map(&self) -> HashMap<String, [f32; SERIES_LENGTH]> {
        let mut feature = HashMap::new();
        feature.insert("RSI".to_string(), self.rsi.clone());
        feature
    }

    fn get_name(&self) -> String {
        self.name.clone()
    }

    fn get_timescale(&self) -> Timescale {
        self.timescale
    }

    /// Computes the RSI values for the given price data.
    ///
    /// This function calculates the RSI for a series of historical price data using a rolling window approach.
    /// It computes the average gains and losses over the defined `period`, and then calculates the RSI for each
    /// period in the `prices` slice.
    ///
    /// # Arguments
    ///
    /// * `prices` - A slice of price data. The length of the slice must be at least `period + SERIES_LENGTH + 1`
    ///   to ensure there is enough data for the calculation.
    ///
    /// # Returns
    ///
    /// `Ok(())` if the RSI values are successfully computed, or `Err(String)` if the input data is insufficient.
    fn calculate(&mut self, prices: &[f32; MAX_CANDLE_HISTORY]) -> Result<(), String> {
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

        // Loop through the data and calculate RSI for each period
        for i in 0..SERIES_LENGTH {
            // Define the window of prices for the current period, including the next period for delta calculation
            let window = &prices[i..(i + self.period + 1)];
            let mut gains = 0.0;
            let mut losses = 0.0;

            // Calculate the gains and losses over the period
            for j in 0..self.period {
                let change = window[j] - window[j + 1];
                if change > 0.0 {
                    gains += change.abs(); // Accumulate gains
                } else {
                    losses += change.abs(); // Accumulate losses
                }
            }

            // Calculate the average gain and average loss
            let average_gain = gains / self.period as f32;
            let average_loss = losses / self.period as f32;

            // Calculate the RSI value based on average gain and loss
            self.rsi[i] = if average_loss == 0.0 && average_gain == 0.0 {
                50.0 // Neutral RSI
            } else if average_loss == 0.0 {
                100.0 // Overbought RSI (if there's no loss, RSI is 100)
            } else if average_gain == 0.0 {
                0.0 // Oversold RSI (if there's no gain, RSI is 0)
            } else {
                let rs = average_gain / average_loss;
                100.0 - (100.0 / (1.0 + rs)) // Standard RSI formula
            };
        }

        Ok(())
    }
}
