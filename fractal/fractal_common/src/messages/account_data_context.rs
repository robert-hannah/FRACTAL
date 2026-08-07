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
use crate::utilities::time_utilities::get_current_epoch_time_ms;


#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct AccountDataContext {
    timestamp_ms: u64,
    capital_total_value: f64,       // Full account value, including capital deployed
    capital_available: f64,         // Money available to open new positions
    capital_deployed: f64,          // Money in open positions (pre-leverage)
    current_leverage: f64,          // Multiplier applied to open positions
    full_notional_exposure: f64,    // Money in trades * leverage
    equity: f64,                    // Total_account_value + unrealised_pnl
    margin_rate: f64,               // Defined by broker, typically 2%
    unrealised_pnl: f64,            // Floating P&L on open positions — affects equity in real time
    used_margin: f64,               // Actual margin locked up by broker by open positions, leverage and margin rate
    margin_level: f64,              // (equity / used_margin) * 100 — THE key risk metric, e.g. 1347% = very safe, 110% = danger zone
    margin_call_level: f64          // Broker threshold, typically 100% (store as a config constant really)
}

impl AccountDataContext {
    pub fn new(
        capital_total_value: f64,
        capital_deployed: f64,
        current_leverage: f64,
        full_notional_exposure: f64,  // Best to fetch this than calculate it
        equity: f64,
        margin_rate: f64,
        unrealised_pnl: f64,
        used_margin: f64,
        margin_level: f64,
        margin_call_level: f64
    ) -> Self {
        Self {
            timestamp_ms: get_current_epoch_time_ms(),
            capital_total_value,
            capital_available: capital_total_value - capital_deployed,
            capital_deployed,
            current_leverage,
            full_notional_exposure,
            equity,
            margin_rate,
            unrealised_pnl,
            used_margin,
            margin_level,
            margin_call_level
        }
    }

    // Getters
    pub fn get_timestamp_ms(&self) -> u64 {
        self.timestamp_ms
    }
    pub fn get_capital_total_value(&self) -> f64 {
        self.capital_total_value
    }
    pub fn get_capital_available(&self) -> f64 {
        self.capital_available
    }
    pub fn get_capital_deployed(&self) -> f64 {
        self.capital_deployed
    }
    pub fn get_current_leverage(&self) -> f64 {
        self.current_leverage
    }
    pub fn get_full_notional_exposure(&self) -> f64 {
        self.full_notional_exposure
    }
    pub fn get_equity(&self) -> f64 {
        self.equity
    }
    pub fn get_margin_rate(&self) -> f64 {
        self.margin_rate
    }
    pub fn get_unrealised_pnl(&self) -> f64 {
        self.unrealised_pnl
    }
    pub fn get_used_margin(&self) -> f64 {
        self.used_margin
    }
    pub fn get_margin_level(&self) -> f64 {
        self.margin_level
    }
    pub fn get_margin_call_level(&self) -> f64 {
        self.margin_call_level
    }
}
