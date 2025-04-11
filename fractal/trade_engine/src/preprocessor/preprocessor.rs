// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;


pub struct Preprocessor {
    pub latest_prices:      PriceSeriesRegistry,
    pub latest_features:    FeatureSetRegistry
}


impl Preprocessor {
    pub fn attempt_run() -> bool {
        if latest_prices.time_of_validity == latest_features.time_of_validity {
            true
        } else  {
            false
        }
    }
}

// Component should probs own a mega struct which contains this and the trading pit
// Compornent owns the context???