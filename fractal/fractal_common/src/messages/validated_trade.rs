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
use crate::enums::{
    ticker::Ticker,
    trade_direction::TradeDirection,
    trade_state::TradeState
};
use crate::messages::proposed_trade::ProposedTrade;
use crate::structs::uid::UID;
use crate::traits::trade::Trade;
use crate::utilities::time_utilities::get_current_epoch_time_ms;


#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct ValidatedTrade {
    // Trade identification
    uid: UID,
    is_valid: bool,

    // Trade details
    trade_size_value: f64,
    trade_size_with_leverage_value: f64,
    time_of_candle_ms: u64,             // Time on the candle
    time_of_signal_ms: u64,             // Time of proposed trade signal
    time_of_validation_ms: u64,         // Time trade was marked for execution
    time_of_execution_ms: Option<u64>,  // The time the trade was executed
    time_of_close_ms: Option<u64>,      // The time the trade was closed
    ticker: Ticker,
    trade_direction: TradeDirection,
    target_entry_price: f64,
    actual_entry_price: Option<f64>,
    stop_loss_value: f64,
    stop_loss_percentage: f64,
    take_profit_value: f64,
    take_profit_percentage: f64,
    actual_exit_price: Option<f64>,
    risk_reward_ratio: f64,
    signal_agent_name: String,

    // Trade status
    trade_state: TradeState,
    trade_result_value: f64,
    trade_result_percentage: f64
}

impl Debug for ValidatedTrade {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "\n     ###  ValidatedTrade of UID {}  ###\
            \n          -> Ticker: {:?}\
            \n          -> Trade direction: {:?}\
            \n          -> Value in trade: £{:.2}\
            \n          -> Target entry price: ${:.2}\
            \n          -> Stop loss price: ${:.2}\
            \n          -> Take profit price: ${:.2}\
            \n          -> Signal agent: {}\
            \n          -> Time of signal: {}\
            \n",
            self.uid,
            self.ticker,
            self.trade_direction,
            self.trade_size_value,
            self.target_entry_price,
            self.stop_loss_value,
            self.take_profit_value,
            self.signal_agent_name,
            self.time_of_signal_ms
        )
    }
}

impl ValidatedTrade {
    pub fn new(
        is_valid: bool,
        trade_size_value: f64,
        trade_size_with_leverage_value: f64,
        proposed_trade: &ProposedTrade,
        trade_state: TradeState,
        trade_result_value: f64,
        trade_result_percentage: f64
    ) -> Self {
        Self {
            uid: proposed_trade.get_uid(),
            is_valid,
            trade_size_value,
            trade_size_with_leverage_value,
            time_of_candle_ms: proposed_trade.get_time_of_candle_ms(),
            time_of_signal_ms: proposed_trade.get_time_of_signal_ms(),
            time_of_validation_ms: get_current_epoch_time_ms(),
            time_of_execution_ms: None,
            time_of_close_ms: None,
            ticker: proposed_trade.get_ticker(),
            trade_direction: proposed_trade.get_trade_direction(),
            target_entry_price: proposed_trade.get_target_entry_price(),
            actual_entry_price: None,
            stop_loss_value: proposed_trade.get_stop_loss_value(),
            stop_loss_percentage: proposed_trade.get_stop_loss_percentage(),
            take_profit_value: proposed_trade.get_take_profit_value(),
            take_profit_percentage: proposed_trade.get_take_profit_percentage(),
            actual_exit_price: None,
            risk_reward_ratio: proposed_trade.get_risk_reward_ratio(),
            signal_agent_name: proposed_trade.get_signal_agent_name().to_string(),
            trade_state,
            trade_result_value,
            trade_result_percentage
        }
    }

    pub fn get_is_valid(&self) -> bool {
        self.is_valid
    }
    pub fn get_trade_size_value(&self) -> f64 {
        self.trade_size_value
    }
    pub fn get_trade_size_with_leverage_value(&self) -> f64 {
        self.trade_size_with_leverage_value
    }
    pub fn get_time_of_validation_ms(&self) -> u64 {
        self.time_of_validation_ms
    }
    pub fn get_time_of_execution_ms(&self) -> Option<u64> {
        self.time_of_execution_ms
    }
    pub fn get_time_of_close_ms(&self) -> Option<u64> {
        self.time_of_close_ms
    }
    pub fn get_time_since_trade_signal_ms(&self) -> u64 {
        // Time since the signal was produced
        get_current_epoch_time_ms() - self.time_of_signal_ms
    }
    pub fn get_time_since_trade_validity_ms(&self) -> u64 {
        // Time since trade was marked for execution
        get_current_epoch_time_ms() - self.time_of_validation_ms
    }
    pub fn get_time_since_trade_execution_ms(&self) -> Option<u64> {
        if let Some(time_of_execution_ms) = self.time_of_execution_ms {
            Some(get_current_epoch_time_ms() - time_of_execution_ms)
        } else {
            None
        }
    }
    pub fn get_time_since_trade_close_ms(&self) -> Option<u64> {
        if let Some(time_of_close_ms) = self.time_of_close_ms {
            Some(get_current_epoch_time_ms() - time_of_close_ms)
        } else {
            None
        }
    }
    pub fn get_price_drift(&self, current_price: f64) -> f64 {
        // Positive if we are over the target price, negative if we are under
        current_price - self.target_entry_price
    }
    pub fn get_actual_entry_price(&self) -> Option<f64> {
        self.actual_entry_price
    }
    pub fn get_actual_exit_price(&self) -> Option<f64> {
        self.actual_exit_price
    }
    pub fn get_trade_state(&self) -> TradeState {
        self.trade_state
    }
    pub fn get_trade_result_value(&self) -> f64 {
        self.trade_result_value
    }
    pub fn get_trade_result_percentage(&self) -> f64 {
        self.trade_result_percentage
    }

    // Setters
    pub fn set_trade_state(&mut self, state: TradeState) {
        self.trade_state = state;
    }
    pub fn set_trade_result_value(&mut self, value: f64) {
        self.trade_result_value = value;
    }
    pub fn set_trade_result_percentage(&mut self, pct: f64) {
        self.trade_result_percentage = pct;
    }
    pub fn set_time_of_execution_ms(&mut self, time: Option<u64>) {
        if let Some(time) = time {
            self.time_of_execution_ms = Some(time);
        } else {
            self.time_of_execution_ms = Some(get_current_epoch_time_ms());
        }
    }
    pub fn set_time_of_close_ms(&mut self, time: Option<u64>) {
        if let Some(time) = time {
            self.time_of_close_ms = Some(time);
        } else {
            self.time_of_close_ms = Some(get_current_epoch_time_ms());
        }
    }
    pub fn set_trade_size_with_leverage_value(&mut self, value: f64) {
        self.trade_size_with_leverage_value = value;
    }
    pub fn set_actual_entry_price(&mut self, price: f64) {
        self.actual_entry_price = Some(price);
    }
    pub fn set_actual_exit_price(&mut self, price: f64) {
        self.actual_exit_price = Some(price);
    }
}

impl Trade for ValidatedTrade {
    fn get_uid(&self) -> UID {
        self.uid.clone()
    }
    fn get_time_of_candle_ms(&self) -> u64 {
        self.time_of_candle_ms
    }
    fn get_time_of_signal_ms(&self) -> u64 {
        self.time_of_signal_ms
    }
    fn get_ticker(&self) -> Ticker {
        self.ticker
    }
    fn get_trade_direction(&self) -> TradeDirection {
        self.trade_direction
    }
    fn get_target_entry_price(&self) -> f64 {
        self.target_entry_price
    }
    fn get_stop_loss_value(&self) -> f64 {
        self.stop_loss_value
    }
    fn get_stop_loss_percentage(&self) -> f64 {
        self.stop_loss_percentage
    }
    fn get_take_profit_value(&self) -> f64 {
        self.take_profit_value
    }
    fn get_take_profit_percentage(&self) -> f64 {
        self.take_profit_percentage
    }
    fn get_risk_reward_ratio(&self) -> f64 {
        self.risk_reward_ratio
    }
    fn get_signal_agent_name(&self) -> &str {
        &self.signal_agent_name
    }
}
