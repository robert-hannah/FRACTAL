// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Context {
    latest_prices: PriceSeriesRegistry,
    latest_features: FeatureSetRegistry,
    total_account_value: f32,
    account_value_available: f32,
    value_in_trades: f32,
    value_in_pending_trades: f32,
    active_trade_count: u16,
    margin_call_percentage: f32
}

#[allow(dead_code)]
impl Context {
    pub fn new() -> Self {
        Self {
            latest_prices: PriceSeriesRegistry::default(),
            latest_features: FeatureSetRegistry::default(),
            total_account_value: 0f32,
            account_value_available: 0f32,
            value_in_trades: 0f32,
            value_in_pending_trades: 0f32,
            active_trade_count: 0,
            margin_call_percentage: 0f32
        }
    }
    
    pub fn timestamp_validity_check(&self) -> bool {
        self.latest_prices.get_time_of_validity_ms() == self.latest_features.get_time_of_validity_ms()
    }

    // Getters
    pub fn get_latest_prices(&self) -> &PriceSeriesRegistry {
        &self.latest_prices
    }
    pub fn get_latest_features(&self) -> &FeatureSetRegistry {
        &self.latest_features
    }

    // Setters
    pub fn set_latest_prices(&mut self, latest_prices: PriceSeriesRegistry) {
        self.latest_prices = latest_prices;
    }
    pub fn set_latest_features(&mut self, latest_features: FeatureSetRegistry) {
        self.latest_features = latest_features;
    }
}
