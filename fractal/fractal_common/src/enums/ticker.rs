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


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Ticker {
    BTCUSD = 0,
    ETHUSD = 1,
    LTCUSD = 2,
    XRPUSD = 3
}

impl Ticker {
    pub fn to_string(&self) -> String {
        match self {
            Ticker::BTCUSD => "BTCUSD".to_string(),
            Ticker::ETHUSD => "ETHUSD".to_string(),
            Ticker::LTCUSD => "LTCUSD".to_string(),
            Ticker::XRPUSD => "XRPUSD".to_string()
        }
    }

    pub fn from_string(s: &str) -> Option<Self> {
        match s {
            "BTCUSD" => Some(Ticker::BTCUSD),
            "ETHUSD" => Some(Ticker::ETHUSD),
            "LTCUSD" => Some(Ticker::LTCUSD),
            "XRPUSD" => Some(Ticker::XRPUSD),
            _ => None
        }
    }
}
