// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};

// Local
use crate::messages::feature_set::FeatureSet;
use crate::messages::timescale::Timescale;
use crate::messages::ticker::Ticker;

// Consts
const MAX_FEATURE_SERIES: usize = Timescale::COUNT;


#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct FeatureSetRegistry {
    pub ticker:                 Ticker,
    pub is_valid:               bool,             // Are all series complete
    pub time_of_validity_ms:    u64,   // Time of creation
    pub data:                   [FeatureSet; MAX_FEATURE_SERIES]
}

impl Default for FeatureSetRegistry {
    fn default() -> Self {
        // Generate an array of FeatureSet
        let data: [FeatureSet; MAX_FEATURE_SERIES] = [FeatureSet::default(); MAX_FEATURE_SERIES];
        Self {
            ticker: Ticker::BTCUSD,
            is_valid: false,
            time_of_validity_ms: 0,
            data
        }
    }
}
