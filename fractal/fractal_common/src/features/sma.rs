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
pub struct SMA {
    feature_type: FeatureType,
    period: usize,
    sma: [f32; SERIES_LENGTH]
}

impl SMA {
    pub fn new(period: usize) -> Self {
        Self {
            feature_type: FeatureType::SMA,
            period,
            sma: [0.0; SERIES_LENGTH],
        }
    }
}

impl Feature for SMA {
    fn get_feature_type(&self) -> &FeatureType {
        &self.feature_type
    }

    fn get_feature(&self) -> &[f32; SERIES_LENGTH] {
        &self.sma
    }

    fn calculate(&mut self, prices: &[f32; SERIES_LENGTH]) {
        if prices.len() < self.period {
            log::warn!("Not enough data to calculate SMA. Required: {}, Provided: {}", self.period, prices.len());
            return;
        }

        let sum: f32 = prices.iter().take(self.period).sum();
        self.sma[0] = sum / self.period as f32;

        for i in self.period..prices.len() {
            self.sma[i] = (self.sma[i - 1] * (self.period as f32 - 1.0) + prices[i]) / self.period as f32;
        }
    }
}
