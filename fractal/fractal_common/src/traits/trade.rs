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
use std::fmt::Debug;

// Package
use serde::{Deserialize, Serialize};

// Local
use crate::enums::ticker::Ticker;
use crate::enums::trade_direction::TradeDirection;
use crate::structs::uid::UID;

// Traits
pub trait Trade:
    Debug
    + 'static
    + Send
    + Sync
    + Serialize
    + for<'de> Deserialize<'de>   // This is needed for trait deserialisation
    + Clone
    + PartialEq
{
    fn get_uid(&self) -> UID;
    fn get_time_of_candle_ms(&self) -> u64;
    fn get_time_of_signal_ms(&self) -> u64;
    fn get_ticker(&self) -> Ticker;
    fn get_trade_direction(&self) -> TradeDirection;
    fn get_target_entry_price(&self) -> f64;
    fn get_stop_loss_value(&self) -> f64;
    fn get_stop_loss_percentage(&self) -> f64;
    fn get_take_profit_value(&self) -> f64;
    fn get_take_profit_percentage(&self) -> f64;
    fn get_risk_reward_ratio(&self) -> f64;
    fn get_signal_agent_name(&self) -> &str;
}
