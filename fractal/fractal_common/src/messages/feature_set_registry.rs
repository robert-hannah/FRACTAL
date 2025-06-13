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
use crate::enums::ticker::Ticker;
use crate::enums::timescale::Timescale;
use crate::messages::feature_set::FeatureSet;
use crate::SERIES_LENGTH;


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FeatureSetRegistry {
    ticker:                 Ticker,
    is_valid:               bool,       // Are all series complete
    series_length:          usize,      // Length of a PriceSeries (all should be the same)
    time_of_validity_ms:    u64,        // Time of creation
    data:                   HashMap<Timescale, FeatureSet>
}

impl Default for FeatureSetRegistry {
    fn default() -> Self {
        let data: HashMap<Timescale, FeatureSet> = Timescale::ALL
            .map(|ts| (ts, FeatureSet::default())).into();

        Self {
            ticker: Ticker::XRPUSD,
            is_valid: false,
            series_length: SERIES_LENGTH,
            time_of_validity_ms: 0,
            data,
        }
    }
}

impl FeatureSetRegistry {
    pub fn new(ticker: Ticker, is_valid: bool, time_of_validity_ms: u64, data: HashMap<Timescale, FeatureSet>) -> Self {
        Self {
            ticker,
            is_valid,
            series_length: SERIES_LENGTH,
            time_of_validity_ms,
            data
        }
    }

    pub fn get_feature_set(&self, timescale: Timescale) -> FeatureSet {
        self.data.get(&timescale).unwrap().clone()
    }
    pub fn get_time_of_validity_ms(&self) -> u64 {
        self.time_of_validity_ms
    }
    pub fn get_ticker(&self) -> Ticker {
        self.ticker
    }
    pub fn get_series_length(&self) -> usize{
        self.series_length
    }
}
