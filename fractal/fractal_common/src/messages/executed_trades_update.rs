// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package

// Local
use crate::messages::validated_trade::ValidatedTrade;


/// Update on active, pending and recently closed trades
pub struct ExecutedTradesUpdate {
    timestamp_ms: u64,
    trades: Vec<ValidatedTrade>
}

impl ExecutedTradesUpdate {
    pub fn new(timestamp_ms: u64, trades: Vec<ValidatedTrade>) -> Self {
        Self { timestamp_ms, trades }
    }
    
    pub fn get_timestamp_ms(&self) -> u64 {
        self.timestamp_ms
    }
    
    pub fn get_trades(&self) -> &Vec<ValidatedTrade> {
        &self.trades
    }
}
