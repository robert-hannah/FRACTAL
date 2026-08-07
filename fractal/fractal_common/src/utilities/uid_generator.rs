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
use std::sync::atomic::{AtomicU32, Ordering};

// Package

// Local
use crate::structs::uid::UID;
use crate::enums::ticker::Ticker;
use crate::enums::trade_direction::TradeDirection;

// Static
static COUNTER: AtomicU32 = AtomicU32::new(1);

pub struct UIDGenerator;

impl UIDGenerator {
    pub fn create_uid(ticker: Ticker, trade_direction: TradeDirection) -> UID {
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        UID::new(ticker, trade_direction, id)
    }
}
