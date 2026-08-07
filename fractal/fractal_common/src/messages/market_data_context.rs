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
use serde::{Deserialize, Serialize};

// Local
use crate::messages::price_series_registry::PriceSeriesRegistry;
use crate::messages::feature_set_registry::FeatureSetRegistry;


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MarketDataContext {
    timestamp_ms: u64,
    price_series_registry: PriceSeriesRegistry,
    feature_set_registry: FeatureSetRegistry
}

impl MarketDataContext {
    pub fn new(
        timestamp_ms: u64, 
        price_series_registry: PriceSeriesRegistry, 
        feature_set_registry: FeatureSetRegistry
    ) -> Self {
        Self {
            timestamp_ms,
            price_series_registry,
            feature_set_registry
        }
    }
    
    pub fn get_timestamp_ms(&self) -> u64 {
        self.timestamp_ms
    }
    
    pub fn get_price_series_registry(&self) -> &PriceSeriesRegistry {
        &self.price_series_registry
    }
    
    pub fn get_feature_set_registry(&self) -> &FeatureSetRegistry {
        &self.feature_set_registry
    }
}
