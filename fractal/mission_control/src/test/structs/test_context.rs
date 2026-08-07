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

#![allow(unused_imports, dead_code)]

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
use crate::structs::context::Context;
use crate::config::Context as ContextConfig;


fn create_dummy_market_data_context() -> MarketDataContext {
    MarketDataContext::new(
        1234567890u64,
        PriceSeriesRegistry::default(),
        FeatureSetRegistry::default()
    )
}

fn create_dummy_account_data_context() -> AccountDataContext {
    // Timestamp is set to current time internally
    AccountDataContext::new(
        10000.0,
        5000.0,
        4.5,
        5000.0 * 4.5,
        10000.0,
        0.02,
        1.0,
        2.0,
        3.0,
        4.0
    )
}

fn create_dummy_trade_overview_context() -> TradeOverviewContext {
    // Timestamp is set to current time internally
    TradeOverviewContext::new(
        5000.0,
        2,
        0.0,
        0,
        1,
        1
    )
}

fn create_dummy_context_config() -> ContextConfig {
    ContextConfig {
        max_context_trades: 6
    }
}

#[test]
fn test_context_creation() {
    let mut context = Context::new(create_dummy_context_config());
    context.set_market_data_context(create_dummy_market_data_context());

    // Simply asserting that we can access the references, which implies ownership was transferred correctly
    // and getters are working.
    assert!(context.get_latest_prices().is_some());

    let p1 = context.get_latest_prices().unwrap();
    let p2 = context.get_latest_prices().unwrap();
    assert!(std::ptr::eq(p1, p2));
}

#[test]
fn test_getters_and_setters() {
    let mut context = Context::new(create_dummy_context_config());

    // --- Market Data ---
    context.set_market_data_context(create_dummy_market_data_context());

    let prices = context.get_latest_prices();
    assert!(prices.is_some());

    let features = context.get_latest_features();
    assert!(features.is_some());

    assert_eq!(context.get_market_data_timestamp_ms(), Some(1234567890));

    // --- Account Data ---
    assert!(context.get_account_data().is_none());
    context.set_account_data(create_dummy_account_data_context());

    let account_data = context.get_account_data();
    assert!(account_data.is_some());
    assert_eq!(account_data.unwrap().get_capital_total_value(), 10000.0);
    assert!(context.get_account_data_timestamp_ms().is_some());

    // --- Trade Overview ---
    assert!(context.get_trade_overview().is_none());
    context.set_trade_overview(create_dummy_trade_overview_context());

    let trade_overview = context.get_trade_overview();
    assert!(trade_overview.is_some());
    assert_eq!(trade_overview.unwrap().get_active_trade_count(), 2);
    assert!(context.get_trade_overview_timestamp_ms().is_some());
}

#[test]
fn test_set_market_data_context() {
    let mut context = Context::new(create_dummy_context_config());
    context.set_market_data_context(create_dummy_market_data_context());

    let mdc2 = MarketDataContext::new(
        9876543210,
        PriceSeriesRegistry::default(),
        FeatureSetRegistry::default(),
    );

    context.set_market_data_context(mdc2);

    assert_eq!(context.get_market_data_timestamp_ms(), Some(9876543210));
}

#[test]
fn test_context_clone() {
    let mut context = Context::new(create_dummy_context_config());
    context.set_market_data_context(create_dummy_market_data_context());
    let cloned_context = context.clone();

    // Verify they are distinct objects in memory
    assert!(!std::ptr::eq(&context, &cloned_context));

    // Verify content matches
    assert_eq!(context.get_market_data_timestamp_ms(), cloned_context.get_market_data_timestamp_ms());
}
