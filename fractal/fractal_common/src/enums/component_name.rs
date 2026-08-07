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

