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
    ticker:                 Ticker,
    is_valid:               bool,       // Are all series complete
    time_of_validity_ms:    u64,        // Time of creation
    data:                   [FeatureSet; TIMESCALES_INVOLVED]
}

impl FeatureSetRegistry {
    pub fn new() -> Self {
        // Generate an array of FeatureSet
        let data: [FeatureSet; TIMESCALES_INVOLVED] = 
            std::array::from_fn(|i| FeatureSet::new(0, Timescale::from_int(i).unwrap()));
        Self {
            ticker: Ticker::BTCUSD,
            is_valid: false,
            time_of_validity_ms: 0,
            data
        }
    }

    // pub fn update_timescale(&mut self, close_prices: &[f32], timescale: Timescale, tov_ms: u64) {
    //     // Current features only use close prices so this simplifies things for now
    //     // Update feature with the new prices
    //     self.time_of_validity_ms = tov_ms;
    //     match self.data[timescale.to_index()].calculate(close_prices) {
    //         Ok(_) => {
    //             // If the calculation is successful, set the validity flag
    //             self.is_valid = true;
    //         },
    //         Err(e) => {
    //             // If the calculation fails, set the validity flag to false
    //             self.is_valid = false;
    //             log::error!("Error calculating features: {}", e);
    //         }
    //     }
    // }

    pub fn get_time_of_validity_ms(&self) -> u64 {
        self.time_of_validity_ms
    }
    pub fn get_ticker(&self) -> Ticker {
        self.ticker
    }
}
