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


/// Overview of capital which has been assigned to trades
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TradeOverviewContext {
    timestamp_ms: u64,
    value_in_active_trades: f64,
    active_trade_count: u16,
    value_in_pending_trades: f64,
    pending_trade_count: u16,
    long_trades_active_or_pending_count: u16,
    short_trades_active_or_pending_count: u16,
    all_trades_active_or_pending_count: u16
}

impl TradeOverviewContext {
    pub fn new(
        value_in_active_trades: f64,
        active_trade_count: u16,
        value_in_pending_trades: f64,
        pending_trade_count: u16,
        long_trades_active_or_pending_count: u16,
        short_trades_active_or_pending_count: u16
    ) -> Self {
        Self {
            timestamp_ms: get_current_epoch_time_ms(),
            value_in_active_trades,
            active_trade_count,
            value_in_pending_trades,
            pending_trade_count,
            long_trades_active_or_pending_count,
            short_trades_active_or_pending_count,
            all_trades_active_or_pending_count: long_trades_active_or_pending_count + short_trades_active_or_pending_count
        }
    }
    
    // Getters
    pub fn get_timestamp_ms(&self) -> u64 {
        self.timestamp_ms
    }
    pub fn get_value_in_active_trades(&self) -> f64 {
        self.value_in_active_trades
    }
    pub fn get_active_trade_count(&self) -> u16 {
        self.active_trade_count
    }
    pub fn get_value_in_pending_trades(&self) -> f64 {
        self.value_in_pending_trades
    }
    pub fn get_pending_trade_count(&self) -> u16 {
        self.pending_trade_count
    }
    pub fn get_long_trades_active_or_pending_count(&self) -> u16 {
        self.long_trades_active_or_pending_count
    }
    pub fn get_short_trades_active_or_pending_count(&self) -> u16 {
        self.short_trades_active_or_pending_count
    }
    pub fn get_all_trades_active_or_pending_count(&self) -> u16 {
        self.all_trades_active_or_pending_count
    }
}
