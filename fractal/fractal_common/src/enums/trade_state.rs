// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use serde::{Deserialize, Serialize};

// Local


#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TradeState {
    Pending = 0,
    Open = 1,
    Closed = 2,
    Abandoned = 3
}

impl TradeState {
    pub fn to_string(&self) -> String {
        match self {
            TradeState::Pending => "PENDING".to_string(),
            TradeState::Open => "OPEN".to_string(),
            TradeState::Closed => "CLOSED".to_string(),
            TradeState::Abandoned => "ABANDONED".to_string()
        }
    }
}
