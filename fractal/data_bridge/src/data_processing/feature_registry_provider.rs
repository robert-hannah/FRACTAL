// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;

// Package
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;
use fractal_common::messages::price::Price;
use fractal_common::enums::timescale::Timescale;
use fractal_common::enums::ticker::Ticker;

// Local
use crate::component::SERIES_LENGTH;
use crate::component::MAX_CANDLE_HISTORY;


/// Responsibilities:
///     - Generate feature set registries from price history
#[derive(Clone, Debug)]
pub struct FeatureRegistryProvider {
    ticker: Ticker
}

impl FeatureRegistryProvider {
    pub fn new(ticker: Ticker) -> Self {
        Self {
            ticker
        }
    }

    /// Generate feature set registries from price history
    pub fn generate_feature_set_registry(&self, all_prices: HashMap<Timescale, [Price; MAX_CANDLE_HISTORY]>, time_of_validity_ms: u64) -> Option<FeatureSetRegistry> {
        
        // TODO:
        // 1. Data from config must be read into the struct
        // 2. Use this to build the features we need
        // 3. Build features by timescale
        // 4. Punt into a registry
        // 5. Return the registry
        
        None
    }

}
