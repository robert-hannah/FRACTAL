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
use fractal_common::messages::executed_trades_update::ExecutedTradesUpdate;
use fractal_common::messages::validated_trade::ValidatedTrade;
use fractal_common::traits::trade::Trade;

// Local


#[derive(Debug, Clone)]
pub struct TradeHistory {
    max_closed_trade_history: usize,
    pub last_update_timestamp_ms: u64,
    pub live_trades: Vec<ValidatedTrade>,
    pub recently_closed_trades: Vec<ValidatedTrade>
}

impl TradeHistory {
    pub fn new(max_closed_trade_history: usize) -> Self {
        Self {
            max_closed_trade_history,
            last_update_timestamp_ms: 0u64,
            live_trades: Vec::new(),
            recently_closed_trades: Vec::new()
        }
    }

    /// Merges an incoming update into this accumulated context copy.
    ///
    /// - Newly closed trades are removed from live and appended to the closed list.
    /// - Incoming live trades are upserted (updated if already present, added if new).
    /// - Oldest closed trades are pruned when total trade count exceeds `max_total`.
    pub fn merge_incoming_trades_update(&mut self, update: ExecutedTradesUpdate) {
        self.last_update_timestamp_ms = update.get_timestamp_ms();

        // Remove newly-closed trades from our live list, then accumulate them
        for closed in update.get_recently_closed_trades() {
            self.live_trades.retain(|t| t.get_uid() != closed.get_uid());
        }
        self.recently_closed_trades.extend(update.get_recently_closed_trades().iter().cloned());

        // Upsert incoming live trades
        for incoming in update.get_live_trades() {
            if let Some(existing) = self.live_trades.iter_mut().find(|t| t.get_uid() == incoming.get_uid()) {
                *existing = incoming.clone();
            } else {
                self.live_trades.push(incoming.clone());
            }
        }

        // Prune oldest closed trades until total is within limit
        while self.live_trades.len() + self.recently_closed_trades.len() > self.max_closed_trade_history {
            if self.recently_closed_trades.is_empty() {
                break;
            }
            let oldest_idx = self.recently_closed_trades
                .iter()
                .enumerate()
                .min_by_key(|(_, t)| t.get_time_of_close_ms().unwrap_or(u64::MAX))
                .map(|(i, _)| i)
                .unwrap();
            self.recently_closed_trades.remove(oldest_idx);
        }
    }
}
