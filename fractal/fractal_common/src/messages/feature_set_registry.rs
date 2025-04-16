// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};

// Local
use crate::enums::ticker::Ticker;
use crate::enums::timescale::Timescale;
use crate::messages::feature_set::FeatureSet;
use crate::TIMESCALES_INVOLVED;


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FeatureSetRegistry {
    pub ticker:                 Ticker,
    pub is_valid:               bool,       // Are all series complete
    pub time_of_validity_ms:    u64,        // Time of creation
    pub data:                   [FeatureSet; TIMESCALES_INVOLVED]
}

impl FeatureSetRegistry {
    pub fn new() -> Self {
        // Generate an array of FeatureSet
        let data: [FeatureSet; TIMESCALES_INVOLVED] = 
            std::array::from_fn(|i| FeatureSet::new(Timescale::from_int(i).unwrap()));
        Self {
            ticker: Ticker::BTCUSD,
            is_valid: false,
            time_of_validity_ms: 0,
            data
        }
    }
}
