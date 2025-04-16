// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};

// Local
use crate::enums::feature_type::FeatureType;
use crate::features::traits::Feature;
use crate::SERIES_LENGTH;


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MACD {
    feature_type: FeatureType,
    macd: [f32; SERIES_LENGTH],
    signal: [f32; SERIES_LENGTH],
    histogram: [f32; SERIES_LENGTH],
}

impl MACD {
    pub fn new() -> Self {
        Self {
            feature_type: FeatureType::MACD,
            macd: [0.0; SERIES_LENGTH],
            signal: [0.0; SERIES_LENGTH],
            histogram: [0.0; SERIES_LENGTH],
        }
    }

    pub fn calculate_ema(prices: &[f32; SERIES_LENGTH], period: usize) -> [f32; SERIES_LENGTH] {
        let k = 2.0 / (period as f32 + 1.0);
        let mut ema = [0.0; SERIES_LENGTH];
        ema[0] = prices[0]; // Initialize the first EMA value to the first price
        for i in 1..prices.len() {
            ema[i] = (prices[i] - ema[i - 1]) * k + ema[i - 1];
        }
        ema
    }
}

impl Feature for MACD {
    fn get_feature_type(&self) -> &FeatureType {
        &self.feature_type
    }

    fn get_feature(&self) -> &[f32; SERIES_LENGTH] {
        &self.macd
    }

    fn calculate(&mut self, prices: &[f32; SERIES_LENGTH]) {
        if prices.len() < SERIES_LENGTH {
            log::warn!("Not enough data to calculate MACD. Required: {}, Provided: {}", SERIES_LENGTH, prices.len());
            return;
        }

        // Calculate the MACD line
        let ema12 = MACD::calculate_ema(prices, 12);
        let ema26 = MACD::calculate_ema(prices, 26);
        self.macd[0] = ema12[0] - ema26[0];

        // Calculate the signal line
        let signal_ema = MACD::calculate_ema(&self.macd, 9);
        self.signal[0] = signal_ema[0];

        // Calculate the histogram
        self.histogram[0] = self.macd[0] - self.signal[0];
    }
}
