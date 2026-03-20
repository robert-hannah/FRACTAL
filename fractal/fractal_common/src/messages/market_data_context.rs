// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use serde::{Deserialize, Serialize};

// Local
use crate::messages::price_series_registry::PriceSeriesRegistry;
use crate::messages::feature_set_registry::FeatureSetRegistry;


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MarketDataContext {
    timestamp_ms: u64,
    price_series_registry: PriceSeriesRegistry,
    feature_set_registry: FeatureSetRegistry
}

impl MarketDataContext {
    pub fn new(
        timestamp_ms: u64, 
        price_series_registry: PriceSeriesRegistry, 
        feature_set_registry: FeatureSetRegistry
    ) -> Self {
        Self {
            timestamp_ms,
            price_series_registry,
            feature_set_registry
        }
    }
    
    pub fn get_timestamp_ms(&self) -> u64 {
        self.timestamp_ms
    }
    
    pub fn get_price_series_registry(&self) -> &PriceSeriesRegistry {
        &self.price_series_registry
    }
    
    pub fn get_feature_set_registry(&self) -> &FeatureSetRegistry {
        &self.feature_set_registry
    }
}
