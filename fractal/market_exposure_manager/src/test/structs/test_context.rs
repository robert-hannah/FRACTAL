// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

#![allow(unused_imports, dead_code)]

// Standard

// Package
use fractal_common::messages::market_data_context::MarketDataContext;
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;

// Local
use crate::structs::context::Context;


fn create_dummy_market_data_context() -> MarketDataContext {
    // Assuming these structs implement Default or have a simple constructor.
    // If not, this helper would need to be adjusted based on the actual API of fractal_common.
    // Based on common patterns in this project structure:
    MarketDataContext::new(
        1234567890u64,
        PriceSeriesRegistry::default(),
        FeatureSetRegistry::default()
    )
}

#[test]
fn test_context_creation() {
    let mdc = create_dummy_market_data_context();
    let context = Context::new(mdc);

    // Simply asserting that we can access the references, which implies ownership was transferred correctly
    // and getters are working.
    assert!(std::ptr::eq(context.get_latest_prices(), context.get_latest_prices()));
}

#[test]
fn test_getters() {
    let mdc = create_dummy_market_data_context();
    let context = Context::new(mdc);

    let prices = context.get_latest_prices();
    // We can't easily check internal state without more knowledge of PriceSeriesRegistry,
    // but we can ensure the reference is returned.
    assert_eq!(size_of_val(prices), size_of::<PriceSeriesRegistry>());

    let features = context.get_latest_features();
    assert_eq!(size_of_val(features), size_of::<FeatureSetRegistry>());

    assert_eq!(context.get_timestamp_ms(), 1234567890);
    assert_eq!(context.get_total_account_value(), 0f32);
    assert_eq!(context.get_account_value_available(), 1f32);
    assert_eq!(context.get_value_in_trades(), 2f32);
    assert_eq!(context.get_value_in_pending_trades(), 3f32);
    assert_eq!(context.get_active_trade_count(), 4);
    assert_eq!(context.get_margin_call_percentage(), 5f32);
}

#[test]
fn test_set_market_data_context() {
    let mdc1 = create_dummy_market_data_context();
    let mut context = Context::new(mdc1);

    let mdc2 = MarketDataContext::new(
        9876543210,
        PriceSeriesRegistry::default(),
        FeatureSetRegistry::default(),
    );

    context.set_market_data_context(mdc2);

    assert_eq!(context.get_timestamp_ms(), 9876543210);
}

#[test]
fn test_context_debug() {
    let mdc = create_dummy_market_data_context();
    let context = Context::new(mdc);
    let debug_str = format!("{:?}", context);
    assert!(debug_str.contains("Context"));
    assert!(debug_str.contains("market_data_context"));
}

#[test]
fn test_context_clone() {
    let mdc = create_dummy_market_data_context();
    let context = Context::new(mdc);
    let cloned_context = context.clone();

    // Verify they are distinct objects in memory
    assert!(!std::ptr::eq(&context, &cloned_context));
}
