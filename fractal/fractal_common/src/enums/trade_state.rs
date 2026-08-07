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
