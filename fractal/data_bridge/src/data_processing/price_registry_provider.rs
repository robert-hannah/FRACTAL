// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc as StdArc;

// Package
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;
// use fractal_common::messages::price::Price;

// Local
use crate::config::Config;


/// Responsibilities:
///     - Generate price series registries from price history
#[derive(Clone, Debug)]
pub struct PriceRegistryProvider {
    pub value: f64
}

impl PriceRegistryProvider {
    pub fn new(config: StdArc<Config>) -> Self {
        PriceRegistryProvider {
            value: 0.0f64,
        }
    }

    /// Generate price series registries from price history
    pub fn generate_price_series_registry(&self) -> Option<PriceSeriesRegistry> {
        None
    }
}
