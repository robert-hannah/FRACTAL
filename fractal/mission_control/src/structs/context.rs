// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
//
// Copyright 2026 Robert Hannah
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::{
    feature_set_registry::FeatureSetRegistry,
    market_data_context::MarketDataContext,
    price_series_registry::PriceSeriesRegistry,
    account_data_context::AccountDataContext,
    trade_overview_context::TradeOverviewContext,
    executed_trades_update::ExecutedTradesUpdate,
    validated_trade::ValidatedTrade
};
use fractal_common::enums::trade_state::TradeState;
use fractal_common::structs::uid::UID;
use fractal_common::traits::trade::Trade;

// Local
use crate::structs::runtime_metrics::RuntimeMetrics;
use crate::structs::trade_history::TradeHistory;
use crate::config::Context as ContextConfig;


#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Context {
    market_data_context: Option<MarketDataContext>,
    account_data: Option<AccountDataContext>,
    trade_overview: Option<TradeOverviewContext>,
    trade_history: TradeHistory,
    runtime_metrics: RuntimeMetrics
}

#[allow(dead_code)]
impl Context {
    pub fn new(config: ContextConfig) -> Self {
        Self {
            market_data_context: None,
            account_data: None,
            trade_overview: None,
            trade_history: TradeHistory::new(config.max_context_trades),
            runtime_metrics: RuntimeMetrics::new()
        }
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
    pub fn get_trade_history(&self) -> &TradeHistory {
        &self.trade_history
    }
    pub fn get_runtime_metrics(&self) -> &RuntimeMetrics {
        &self.runtime_metrics
    }

    // Setters
    pub fn set_market_data_context(&mut self, mdc: MarketDataContext) {
        log::trace!("Received MarketDataContext");
        self.market_data_context = Some(mdc);
    }
    pub fn set_account_data(&mut self, account_data: AccountDataContext) {
        log::trace!("Received AccountDataContext");
        self.account_data = Some(account_data);
    }
    pub fn set_trade_overview(&mut self, trade_overview: TradeOverviewContext) {
        log::trace!("Received TradeOverviewContext");
        self.trade_overview = Some(trade_overview);
    }
    pub fn merge_executed_trades_update(&mut self, update: ExecutedTradesUpdate) {
        log::trace!("Received ExecutedTradesUpdate");
        self.trade_history.merge_incoming_trades_update(update);
    }

    /// Returns the current TradeState of a live trade, or None if not present.
    /// Used before merging an update to detect new trades and state changes (e.g. PENDING → OPEN).
    pub fn get_live_trade_state(&self, uid: &UID) -> Option<TradeState> {
        self.trade_history.live_trades.iter()
            .find(|t| t.get_uid() == *uid)
            .map(|t| t.get_trade_state())
    }

    /// Feed a closed trade into RuntimeMetrics.
    pub fn process_closed_trade(&mut self, trade: ValidatedTrade) {
        self.runtime_metrics.trade_close_update(trade);
    }
}
