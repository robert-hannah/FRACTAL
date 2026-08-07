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

// Package
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum OHLC {
    Open = 0,
    High = 1,
    Low = 2,
    Close = 3,
    Volume = 4,
}

impl OHLC {
    pub const SIZE: usize = 5;

    pub const ALL: [OHLC; 5] = [OHLC::Open, OHLC::High, OHLC::Low, OHLC::Close, OHLC::Volume];

    pub fn to_index(&self) -> usize {
        *self as usize
    }

    pub fn to_string(&self) -> String {
        match self {
            OHLC::Open => "Open".to_string(),
            OHLC::High => "High".to_string(),
            OHLC::Low => "Low".to_string(),
            OHLC::Close => "Close".to_string(),
            OHLC::Volume => "Volume".to_string(),
        }
    }
}
