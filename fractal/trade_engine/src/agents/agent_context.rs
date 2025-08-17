// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;

#[derive(Clone, Debug)]
pub struct AgentContext {
    latest_prices: PriceSeriesRegistry,
    latest_features: FeatureSetRegistry,
}

impl Default for AgentContext {
    fn default() -> Self {
        AgentContext {
            latest_prices: PriceSeriesRegistry::default(),
            latest_features: FeatureSetRegistry::default(),
        }
    }
}

impl AgentContext {
    pub fn validity_check(&self) -> bool {
        // If timestamps match, good to run ATP
        log::debug!(
            "Context validity check: latest_prices.time_of_validity_ms: {}, latest_features.time_of_validity_ms: {}",
            self.latest_prices.get_time_of_validity_ms(),
            self.latest_features.get_time_of_validity_ms()
        );
        self.latest_prices.get_time_of_validity_ms()
            == self.latest_features.get_time_of_validity_ms()
    }

    // Getters
    // pub fn get_latest_prices(&self) -> &PriceSeriesRegistry {
    //     &self.latest_prices
    // }
    // pub fn get_latest_features(&self) -> &FeatureSetRegistry {
    //     &self.latest_features
    // }

    // Setters
    pub fn set_latest_prices(&mut self, latest_prices: PriceSeriesRegistry) {
        self.latest_prices = latest_prices;
    }
    pub fn set_latest_features(&mut self, latest_features: FeatureSetRegistry) {
        self.latest_features = latest_features;
    }
}
