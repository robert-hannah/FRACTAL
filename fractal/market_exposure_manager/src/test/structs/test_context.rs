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
use std::time::{SystemTime, UNIX_EPOCH};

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

#[test]
fn test_context_creation() {
    let mut context = Context::new(500);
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
    let mut context = Context::new(500);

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
    let mut context = Context::new(500);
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
fn test_timestamp_misalignment() {
    // 1. Test Failure (Misalignment)
    // We create a Context with strict tolerance
    let mut context = Context::new(100);

    // Create an MDC with a very old timestamp
    let old_mdc = MarketDataContext::new(
        1000, // Very old timestamp
        PriceSeriesRegistry::default(),
        FeatureSetRegistry::default()
    );

    context.set_market_data_context(old_mdc);
    // These create structs with "now" timestamp
    context.set_account_data(create_dummy_account_data_context());
    context.set_trade_overview(create_dummy_trade_overview_context());

    // Spread should be (Now - 1000) which is >> 100ms
    assert_eq!(context.check_timestamp_alignment(), Some(false));
}

#[test]
fn test_timestamp_alignment() {
    // 2. Test Success
    // We need all timestamps to be close. Since helpers use "now", we need to provide an MDC that is also "now".
    let mut loose_context = Context::new(5000); // 5s tolerance to be safe in CI/Test envs

    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
    let fresh_mdc = MarketDataContext::new(
        now,
        PriceSeriesRegistry::default(),
        FeatureSetRegistry::default()
    );

    loose_context.set_market_data_context(fresh_mdc);
    loose_context.set_account_data(create_dummy_account_data_context());
    loose_context.set_trade_overview(create_dummy_trade_overview_context());

    assert_eq!(loose_context.check_timestamp_alignment(), Some(true));
}

#[test]
fn test_incomplete_data_for_alignment_check() {
    // 3. Test Incomplete Data
    let mut incomplete_context = Context::new(1000);
    incomplete_context.set_market_data_context(create_dummy_market_data_context());
    // Missing AccountData and TradeOverview
    assert_eq!(incomplete_context.check_timestamp_alignment(), None);
}

#[test]
fn test_context_debug() {
    let mut context = Context::new(500);
    context.set_market_data_context(create_dummy_market_data_context());
    let debug_str = format!("{:?}", context);
    assert!(debug_str.contains("Context"));
    assert!(debug_str.contains("market_data_context"));
    assert!(debug_str.contains("max_context_timestamp_spread_ms"));
}

#[test]
fn test_context_clone() {
    let mut context = Context::new(500);
    context.set_market_data_context(create_dummy_market_data_context());
    let cloned_context = context.clone();

    // Verify they are distinct objects in memory
    assert!(!std::ptr::eq(&context, &cloned_context));

    // Verify content matches
    assert_eq!(context.get_market_data_timestamp_ms(), cloned_context.get_market_data_timestamp_ms());
}
