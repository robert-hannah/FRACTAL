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
