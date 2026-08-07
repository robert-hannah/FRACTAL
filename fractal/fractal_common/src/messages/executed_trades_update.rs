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

// Local
use crate::messages::validated_trade::ValidatedTrade;
use crate::utilities::time_utilities::get_current_epoch_time_ms;


/// Snapshot of all currently active/pending trades plus any trades that closed or were
/// abandoned this tick. Closed/abandoned trades appear in exactly one publish, then are
/// dropped from subsequent updates so MissionControl knows when a trade is finished.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutedTradesUpdate {
    timestamp_ms: u64,
    /// Active and pending positions with live unrealised P&L populated
    live_trades: Vec<ValidatedTrade>,
    /// Trades that closed or were abandoned this tick (appear once, then gone)
    recently_closed_trades: Vec<ValidatedTrade>
}

impl ExecutedTradesUpdate {
    pub fn new(live_trades: Vec<ValidatedTrade>, recently_closed_trades: Vec<ValidatedTrade>) -> Self {
        Self {
            timestamp_ms: get_current_epoch_time_ms(),
            live_trades,
            recently_closed_trades
        }
    }

    /// Returns an empty update with no trades, suitable for initialising context state.
    pub fn new_empty() -> Self {
        Self {
            timestamp_ms: 0,
            live_trades: Vec::new(),
            recently_closed_trades: Vec::new()
        }
    }

    pub fn get_timestamp_ms(&self) -> u64 {
        self.timestamp_ms
    }

    pub fn get_live_trades(&self) -> &Vec<ValidatedTrade> {
        &self.live_trades
    }

    pub fn get_recently_closed_trades(&self) -> &Vec<ValidatedTrade> {
        &self.recently_closed_trades
    }
}
