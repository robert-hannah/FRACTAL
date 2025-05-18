// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc as StdArc;

// Package
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;
// use fractal_common::messages::price::Price;

// Local
use crate::config::Config;


/// Responsibilities:
///     - Generate feature set registries from price history
#[derive(Clone, Debug)]
pub struct FeatureRegistryProvider {
    pub value: f64,
}

impl FeatureRegistryProvider {
    pub fn new(config: StdArc<Config>) -> Self {
        FeatureRegistryProvider {
            value: 0.0f64,
        }
    }

    /// Generate feature set registries from price history
    pub fn generate_feature_set_registry(&self) -> Option<FeatureSetRegistry> {
        None
    }

}
