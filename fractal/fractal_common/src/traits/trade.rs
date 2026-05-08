// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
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
