// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;

// Package
use serde::{Serialize, Deserialize};

// Local
use crate::{enums::timescale::Timescale, SERIES_LENGTH};



#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FeatureSet {
    pub timestamp_ms:   u64,
    pub timescale:      Timescale,
    pub feature_map:    HashMap<String, HashMap<String, [f32; SERIES_LENGTH]>>,
    pub is_valid:       bool
}

impl FeatureSet {
    pub fn new(timestamp_ms: u64, timescale: Timescale) -> Self {
        Self {
            timestamp_ms,
            timescale,
            feature_map: HashMap::new(),
            is_valid: false
        }
    }

    // pub fn calculate(&mut self, close_prices: &[f32]) -> Result<(), String> {
    //     // Calculate the features based on the new price series
    //     // These return errors if they get bas results which get returned by this funciton. Neat!
    //     self.sma.calculate(&close_prices)?;
    //     self.ema.calculate(&close_prices)?;
    //     self.macd.calculate(&close_prices)?;
    //     // self.bollinger_bands.calculate(&closes);

    //     Ok(())
    // }
}
