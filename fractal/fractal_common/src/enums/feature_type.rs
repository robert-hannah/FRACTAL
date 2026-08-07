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

// Package
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FeatureType {
    SMA = 0,
    EMA = 1,
    MACD = 2,
    RSI = 3,
    ATR = 4,
}

impl FeatureType {
    pub fn from_string(value: &str) -> Option<FeatureType> {
        match value {
            "SMA" => Some(FeatureType::SMA),
            "EMA" => Some(FeatureType::EMA),
            "MACD" => Some(FeatureType::MACD),
            "RSI" => Some(FeatureType::RSI),
            "ATR" => Some(FeatureType::ATR),
            _ => None,
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            FeatureType::SMA => "SMA".to_string(),
            FeatureType::EMA => "EMA".to_string(),
            FeatureType::MACD => "MACD".to_string(),
            FeatureType::RSI => "RSI".to_string(),
            FeatureType::ATR => "ATR".to_string(),
        }
    }
}
