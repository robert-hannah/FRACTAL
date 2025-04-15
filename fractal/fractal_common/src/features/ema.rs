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
pub struct EMA {
    feature_type: FeatureType,
    period: usize,
    ema: [f32; SERIES_LENGTH]
}

impl EMA {
    pub fn new(period: usize) -> Self {
        Self {
            feature_type: FeatureType::EMA,
            period,
            ema: [0.0; SERIES_LENGTH],
        }
    }
}

impl Feature for EMA {
    fn get_feature_type(&self) -> &FeatureType {
        &self.feature_type
    }

    fn get_feature(&self) -> &[f32; SERIES_LENGTH] {
        &self.ema
    }

    fn calculate(&mut self, prices: &[f32; SERIES_LENGTH]) {
        if prices.len() < SERIES_LENGTH {
            log::warn!("Not enough data to calculate EMA. Required: {}, Provided: {}", SERIES_LENGTH, prices.len());
            return;
        }

        let k = 2.0 / (self.period as f32 + 1.0);
        self.ema[0] = prices[0]; // Initialize the first EMA value to the first price

        for i in 1..prices.len() {
            self.ema[i] = (prices[i] - self.ema[i - 1]) * k + self.ema[i - 1];
        }
    }
}
