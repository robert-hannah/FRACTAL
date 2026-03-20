// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;
use fractal_common::messages::market_data_context::MarketDataContext;
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;

// Local


#[derive(Debug, Clone)]
pub struct Context {
    // Simple for now, leaving room for expansion
    market_data_context: MarketDataContext,
    
}

#[allow(dead_code)]
impl Context {
    pub fn new(market_data_context: MarketDataContext) -> Self {
        Self {
            market_data_context
        }
    }

    // Getters
    pub fn get_timestamp_ms(&self) -> u64 {
        self.market_data_context.get_timestamp_ms()
    }

    pub fn get_latest_prices(&self) -> &PriceSeriesRegistry {
        self.market_data_context.get_price_series_registry()
    }
    pub fn get_latest_features(&self) -> &FeatureSetRegistry {
        self.market_data_context.get_feature_set_registry()
    }

    // Setters
    pub fn set_market_data_context(&mut self, mdc: MarketDataContext) {
        // log::debug!("Received MarketDataContext");
        self.market_data_context = mdc;
    }
}
