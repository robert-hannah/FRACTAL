// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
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
    value_in_active_trades: f32,
    active_trade_count: u16,
    value_in_pending_trades: f32,
    pending_trade_count: u16,
    long_trades_active_or_pending_count: u16,
    short_trades_active_or_pending_count: u16,
    all_trades_active_or_pending_count: u16,
    total_runtime_realised_pnl: f32,
    best_trade_pnl: f32,
    worst_trade_pnl: f32,
    win_rate: f32,
    closed_trade_count: u16
}

impl TradeOverviewContext {
    pub fn new(
        value_in_active_trades: f32,
        active_trade_count: u16,
        value_in_pending_trades: f32,
        pending_trade_count: u16,
        long_trades_active_or_pending_count: u16,
        short_trades_active_or_pending_count: u16,
    ) -> Self {
        Self {
            timestamp_ms: get_current_epoch_time_ms(),
            value_in_active_trades,
            active_trade_count,
            value_in_pending_trades,
            pending_trade_count,
            long_trades_active_or_pending_count,
            short_trades_active_or_pending_count,
            all_trades_active_or_pending_count: long_trades_active_or_pending_count + short_trades_active_or_pending_count,
            total_runtime_realised_pnl: 0.0,
            best_trade_pnl: 0.0,
            worst_trade_pnl: 0.0,
            win_rate: 0.0,
            closed_trade_count: 0
        }
    }
    
    // Getters
    pub fn get_timestamp_ms(&self) -> u64 {
        self.timestamp_ms
    }
    pub fn get_value_in_active_trades(&self) -> f32 {
        self.value_in_active_trades
    }
    pub fn get_active_trade_count(&self) -> u16 {
        self.active_trade_count
    }
    pub fn get_value_in_pending_trades(&self) -> f32 {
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
    pub fn get_total_runtime_realised_pnl(&self) -> f32 {
        self.total_runtime_realised_pnl
    }
    pub fn get_best_trade_pnl(&self) -> f32 {
        self.best_trade_pnl
    }
    pub fn get_worst_trade_pnl(&self) -> f32 {
        self.worst_trade_pnl
    }
    pub fn get_win_rate(&self) -> f32 {
        self.win_rate
    }
    pub fn get_closed_trade_count(&self) -> u16 {
        self.closed_trade_count
    }

    // Setters
    // This message needs setters as it should be created by MarketProxy but updated by MissionControl
    pub fn set_total_runtime_realised_pnl(&mut self, total_runtime_realised_pnl: f32) {
        self.total_runtime_realised_pnl = total_runtime_realised_pnl;
    }
    pub fn set_best_trade_pnl(&mut self, best_trade_pnl: f32) {
        self.best_trade_pnl = best_trade_pnl;
    }
    pub fn set_worst_trade_pnl(&mut self, worst_trade_pnl: f32) {
        self.worst_trade_pnl = worst_trade_pnl;
    }
    pub fn set_win_rate(&mut self, win_rate: f32) {
        self.win_rate = win_rate;
    }
    pub fn set_closed_trade_count(&mut self, closed_trade_count: u16) {
        self.closed_trade_count = closed_trade_count;
    }
}
