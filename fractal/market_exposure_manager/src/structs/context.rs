// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::{
    feature_set_registry::FeatureSetRegistry,
    market_data_context::MarketDataContext,
    price_series_registry::PriceSeriesRegistry,
    account_data_context::AccountDataContext,
    trade_overview_context::TradeOverviewContext
};

// Local


#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Context {
    max_context_timestamp_spread_ms: u64,
    market_data_context: Option<MarketDataContext>,
    account_data: Option<AccountDataContext>,
    trade_overview: Option<TradeOverviewContext>,
    all_trades_active_or_pending_count: Option<u16>  // This will be used to log trades before they make it to MarketProxy to try to prevent overtrading. How will work I don't know yet.
}

#[allow(dead_code)]
impl Context {
    pub fn new(max_context_timestamp_spread_ms: u64) -> Self {
        Self {
            max_context_timestamp_spread_ms,
            market_data_context: None,
            account_data: None,
            trade_overview: None,
            all_trades_active_or_pending_count: None
        }
    }

    // Contextual alignment
    pub fn check_timestamp_alignment(&self) -> Option<bool> {
        let (mdc, acc, tov) = (
            self.get_market_data_timestamp_ms()?,
            self.get_account_data_timestamp_ms()?,
            self.get_trade_overview_timestamp_ms()?,
        );

        let newest = mdc.max(acc).max(tov);
        let oldest = mdc.min(acc).min(tov);
        let spread = newest - oldest;

        if spread >= self.max_context_timestamp_spread_ms {
            log::warn!("Context timestamp spread too large: {}ms", spread);
        }

        Some(spread < self.max_context_timestamp_spread_ms)
    }

    // Getters
    pub fn get_market_data_timestamp_ms(&self) -> Option<u64> {
        Some(self.market_data_context.as_ref()?.get_timestamp_ms())
    }
    pub fn get_account_data_timestamp_ms(&self) -> Option<u64> {
        Some(self.account_data.as_ref()?.get_timestamp_ms())
    }
    pub fn get_trade_overview_timestamp_ms(&self) -> Option<u64> {
        Some(self.trade_overview.as_ref()?.get_timestamp_ms())
    }
    pub fn get_latest_prices(&self) -> Option<&PriceSeriesRegistry> {
        Some(self.market_data_context.as_ref()?.get_price_series_registry())
    }
    pub fn get_latest_features(&self) -> Option<&FeatureSetRegistry> {
        Some(self.market_data_context.as_ref()?.get_feature_set_registry())
    }
    pub fn get_account_data(&self) -> Option<&AccountDataContext> {
        self.account_data.as_ref()
    }
    pub fn get_trade_overview(&self) -> Option<&TradeOverviewContext> {
        self.trade_overview.as_ref()
    }
    pub fn get_all_trades_active_or_pending_count(&self) -> Option<u16> {
        self.all_trades_active_or_pending_count.as_ref().cloned()
    }

    // Setters
    pub fn set_market_data_context(&mut self, mdc: MarketDataContext) {
        log::debug!("Received MarketDataContext");
        self.market_data_context = Some(mdc);
    }
    pub fn set_account_data(&mut self, account_data: AccountDataContext) {
        log::debug!("Received AccountDataContext");
        self.account_data = Some(account_data);
    }
    pub fn set_trade_overview(&mut self, trade_overview: TradeOverviewContext) {
        log::debug!("Received TradeOverviewContext");
        self.trade_overview = Some(trade_overview);
    }
    pub fn set_all_trades_active_or_pending_count(&mut self, count: u16) {
        self.all_trades_active_or_pending_count = Some(count);
    }
}
