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
pub enum ComponentName {
    BacktestEngine          = 0,
    DataOrchestrator        = 1,
    SignalEngine            = 2,
    MarketExposureManager   = 3,
    MissionControl          = 4,
    MarketProxy             = 5
}

impl ComponentName {
    pub fn to_string(&self) -> String {
        match self {
            ComponentName::BacktestEngine => "BacktestEngine".to_string(),
            ComponentName::DataOrchestrator => "DataOrchestrator".to_string(),
            ComponentName::SignalEngine => "SignalEngine".to_string(),
            ComponentName::MarketExposureManager => "MarketExposureManager".to_string(),
            ComponentName::MissionControl => "MissionControl".to_string(),
            ComponentName::MarketProxy => "MarketProxy".to_string()
        }
    }
}

