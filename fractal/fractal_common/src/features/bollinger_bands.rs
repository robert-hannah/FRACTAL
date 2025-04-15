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
pub struct BollingerBands {
    feature_type: FeatureType,
    period: usize,
    std_dev: f32,
    upper_band: [f32; SERIES_LENGTH],
    lower_band: [f32; SERIES_LENGTH],
}

impl BollingerBands {
    pub fn new(period: usize, std_dev: f32) -> Self {
        Self {
            feature_type: FeatureType::BollingerBands,
            period,
            std_dev,
            upper_band: [0.0; SERIES_LENGTH],
            lower_band: [0.0; SERIES_LENGTH],
        }
    }
}

impl Feature for BollingerBands {
    fn get_feature_type(&self) -> &FeatureType {
        &self.feature_type
    }

    fn get_feature(&self) -> &[f32; SERIES_LENGTH] {
        &self.upper_band
    }

    fn calculate(&mut self, prices: &[f32; SERIES_LENGTH]) {
        if prices.len() < SERIES_LENGTH {
            log::warn!("Not enough data to calculate Bollinger Bands. Required: {}, Provided: {}", SERIES_LENGTH, prices.len());
            return;
        }

        // Calculate the moving average
        let mut sum = 0.0;
        for i in 0..self.period {
            sum += prices[i];
        }
        let moving_average = sum / self.period as f32;

        // Calculate the standard deviation
        let mut variance_sum = 0.0;
        for i in 0..self.period {
            variance_sum += (prices[i] - moving_average).powi(2);
        }
        let variance = variance_sum / self.period as f32;
        let std_dev = variance.sqrt();

        // Calculate the upper and lower bands
        self.upper_band[0] = moving_average + (std_dev * self.std_dev);
        self.lower_band[0] = moving_average - (std_dev * self.std_dev);
    }
}
