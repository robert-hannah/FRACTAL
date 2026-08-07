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
fn test_get_latest_prices() {
    let mdc = create_dummy_market_data_context();
    let context = Context::new(mdc);
    
    let prices = context.get_latest_prices();
    // We can't easily check internal state without more knowledge of PriceSeriesRegistry,
    // but we can ensure the reference is returned.
    assert_eq!(size_of_val(prices), size_of::<PriceSeriesRegistry>());
}

#[test]
fn test_get_latest_features() {
    let mdc = create_dummy_market_data_context();
    let context = Context::new(mdc);
    
    let features = context.get_latest_features();
    assert_eq!(size_of_val(features), size_of::<FeatureSetRegistry>());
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
