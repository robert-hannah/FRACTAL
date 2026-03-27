// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL)  ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use serde::{Deserialize, Serialize};

// Local
use crate::utilities::time_utilities::get_current_epoch_time_ms;


#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct AccountDataContext {
    timestamp_ms: u64,
    total_account_value: f32,       // Full account value, including capital deployed
    account_value_available: f32,   // Money available to open new positions
    capital_deployed: f32,          // Money in open positions (pre-leverage)
    current_leverage: f32,          // Multiplier applied to open positions
    full_notional_exposure: f32,    // Money in trades * leverage
    equity: f32,                    // Total_account_value + unrealised_pnl
    margin_rate: f32,               // Defined by broker, typically 2%
    unrealised_pnl: f32,            // Floating P&L on open positions — affects equity in real time
    used_margin: f32,               // Actual margin locked up by broker by open positions, leverage and margin rate
    margin_level: f32,              // (equity / used_margin) * 100 — THE key risk metric, e.g. 1347% = very safe, 110% = danger zone
    margin_call_level: f32          // Broker threshold, typically 100% (store as a config constant really)
}

impl AccountDataContext {
    pub fn new(
        total_account_value: f32,
        capital_deployed: f32,
        current_leverage: f32,
        full_notional_exposure: f32,  // Best to fetch this than calculate it
        equity: f32,
        margin_rate: f32,
        unrealised_pnl: f32,
        used_margin: f32,
        margin_level: f32,
        margin_call_level: f32
    ) -> Self {
        Self {
            timestamp_ms: get_current_epoch_time_ms(),
            total_account_value,
            account_value_available: total_account_value - capital_deployed,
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
    pub fn get_total_account_value(&self) -> f32 {
        self.total_account_value
    }
    pub fn get_account_value_available(&self) -> f32 {
        self.account_value_available
    }
    pub fn get_capital_deployed(&self) -> f32 {
        self.capital_deployed
    }
    pub fn get_current_leverage(&self) -> f32 {
        self.current_leverage
    }
    pub fn get_full_notional_exposure(&self) -> f32 {
        self.full_notional_exposure
    }
    pub fn get_equity(&self) -> f32 {
        self.equity
    }
    pub fn get_margin_rate(&self) -> f32 {
        self.margin_rate
    }
    pub fn get_unrealised_pnl(&self) -> f32 {
        self.unrealised_pnl
    }
    pub fn get_used_margin(&self) -> f32 {
        self.used_margin
    }
    pub fn get_margin_level(&self) -> f32 {
        self.margin_level
    }
    pub fn get_margin_call_level(&self) -> f32 {
        self.margin_call_level
    }
}
