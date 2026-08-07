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
use std::fmt::Display;

// Package
use serde::{Deserialize, Serialize};

// Local
use crate::enums::ticker::Ticker;
use crate::enums::trade_direction::TradeDirection;


#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct UID {
    identifier: String,
    count_value: u32,
    ticker: Ticker,
    trade_direction: TradeDirection
}

impl Display for UID {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.identifier)
    }
}

impl UID {
    pub fn new(ticker: Ticker, trade_direction: TradeDirection, count_value: u32) -> Self {
        let identifier = format!(
            "{}-{}-{}", 
            ticker.to_string(), 
            trade_direction.to_string(true), 
            count_value
        );
        Self {
            identifier,
            count_value,
            ticker,
            trade_direction
        }
    }
}
