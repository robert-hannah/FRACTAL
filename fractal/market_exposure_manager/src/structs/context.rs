// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;
use fractal_common::messages::market_data_context::MarketDataContext;
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;

// Local


#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Context {
    market_data_context: MarketDataContext,
    total_account_value: f32,
    account_value_available: f32,
    value_in_trades: f32,
    value_in_pending_trades: f32,
    active_trade_count: u16,
    margin_call_percentage: f32
}

#[allow(dead_code)]
impl Context {
    pub fn new(market_data_context: MarketDataContext) -> Self {
        Self {
            market_data_context,
            total_account_value: 0f32,
            account_value_available: 1f32,
            value_in_trades: 2f32,
            value_in_pending_trades: 3f32,
            active_trade_count: 4,
            margin_call_percentage: 5f32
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
    pub fn get_total_account_value(&self) -> f32 {
        self.total_account_value
    }
    pub fn get_account_value_available(&self) -> f32 {
        self.account_value_available
    }
    pub fn get_value_in_trades(&self) -> f32 {
        self.value_in_trades
    }
    pub fn get_value_in_pending_trades(&self) -> f32 {
        self.value_in_pending_trades
    }
    pub fn get_active_trade_count(&self) -> u16 {
        self.active_trade_count
    }
    pub fn get_margin_call_percentage(&self) -> f32 {
        self.margin_call_percentage
    }

    // Setters
    pub fn set_market_data_context(&mut self, mdc: MarketDataContext) {
        // log::debug!("Received MarketDataContext");
        self.market_data_context = mdc;
    }
}
