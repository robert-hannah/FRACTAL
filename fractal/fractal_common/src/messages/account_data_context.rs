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
    total_account_value: f32,
    account_value_available: f32,
    account_value_in_trades_excluding_margin: f32,
    account_value_in_trades_including_margin: f32,
    margin_call_percentage: f32,  // 1.0 == 100% = margin call triggered
    current_leverage: f32
}

impl AccountDataContext {
    pub fn new(
        total_account_value: f32,
        account_value_available: f32,
        account_value_in_trades_including_margin: f32,
        margin_call_percentage: f32,
        current_leverage: f32
    ) -> Self {
        Self {
            timestamp_ms: get_current_epoch_time_ms(),
            total_account_value,
            account_value_available,
            account_value_in_trades_excluding_margin: total_account_value - account_value_available,
            account_value_in_trades_including_margin,
            margin_call_percentage,
            current_leverage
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
    pub fn get_account_value_in_trades_excluding_margin(&self) -> f32 {
        self.account_value_in_trades_excluding_margin
    }
    pub fn get_account_value_in_trades_including_margin(&self) -> f32 {
        self.account_value_in_trades_including_margin
    }
    pub fn get_margin_call_percentage(&self) -> f32 {
        self.margin_call_percentage
    }
    pub fn get_current_leverage(&self) -> f32 {
        self.current_leverage
    }
}
