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
use fractal_common::messages::validated_trade::ValidatedTrade;

// Local


#[derive(Debug, Clone)]
pub struct RuntimeMetrics {
    total_runtime_realised_pnl: f64,
    best_trade_pnl: f64,
    worst_trade_pnl: f64,
    closed_trade_count: u16,
    won_trades: u16,
    win_rate: f64
}

impl RuntimeMetrics {
    pub fn new() -> Self {
        Self {
            total_runtime_realised_pnl: 0.0,
            best_trade_pnl: 0.0,
            worst_trade_pnl: 0.0,
            closed_trade_count: 0,
            won_trades: 0,
            win_rate: 0.0
        }
    }

    pub fn get_total_runtime_realised_pnl(&self) -> f64 {
        self.total_runtime_realised_pnl
    }
    pub fn get_best_trade_pnl(&self) -> f64 {
        self.best_trade_pnl
    }
    pub fn get_worst_trade_pnl(&self) -> f64 {
        self.worst_trade_pnl
    }
    pub fn get_win_rate(&self) -> f64 {
        self.win_rate
    }
    pub fn get_closed_trade_count(&self) -> u16 {
        self.closed_trade_count
    }
    
    pub fn trade_close_update(&mut self, trade: ValidatedTrade) {
        let trade_size_value = trade.get_trade_size_value();

        self.closed_trade_count += 1;
        self.total_runtime_realised_pnl += trade_size_value;
        if trade_size_value > self.best_trade_pnl {
            self.best_trade_pnl = trade_size_value;
        }
        if trade_size_value < self.worst_trade_pnl {
            self.worst_trade_pnl = trade_size_value;
        }
        if trade_size_value > 0.0 {
            self.won_trades += 1;
        }
        self.win_rate = (self.won_trades as f64) / (self.closed_trade_count as f64);
    }
}
