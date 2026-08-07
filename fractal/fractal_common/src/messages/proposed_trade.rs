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
use crate::enums::ticker::Ticker;
use crate::enums::trade_direction::TradeDirection;
use crate::traits::trade::Trade;
use crate::structs::uid::UID;
use crate::utilities::time_utilities::get_current_epoch_time_ms;
use crate::utilities::uid_generator::UIDGenerator;


/// ProposedTrade is a trade proposed to be executed by a trading agent within SignalEngine.
/// This IS NOT a valid trade.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ProposedTrade {
    uid: UID,
    time_of_candle_ms: u64,         // Time on the candle
    time_of_signal_ms: u64,         // Time of proposed trade signal
    ticker: Ticker,
    trade_direction: TradeDirection,
    target_entry_price: f64,
    stop_loss_value: f64,
    stop_loss_percentage: f64,
    take_profit_value: f64,
    take_profit_percentage: f64,
    risk_reward_ratio: f64,
    signal_agent_name: String
}

impl ProposedTrade {
    pub fn new(
        time_of_candle_ms: u64,
        ticker: Ticker,
        trade_direction: TradeDirection,
        target_entry_price: f64,
        signal_agent_name: &str
    ) -> Self {
        Self {
            uid: UIDGenerator::create_uid(ticker, trade_direction),
            time_of_candle_ms,
            time_of_signal_ms: get_current_epoch_time_ms(),
            ticker,
            trade_direction,
            target_entry_price,
            stop_loss_value: 0f64,
            stop_loss_percentage: 0f64,
            take_profit_value: 0f64,
            take_profit_percentage: 0f64,
            risk_reward_ratio: 0f64,
            signal_agent_name: signal_agent_name.to_string()
        }
    }

    pub fn set_trade_bounds(&mut self, stop_loss_value: f64, take_profit_value: f64) {
        if self.target_entry_price <= 0.0 {
            log::error!("ProposedTrade {}: target_entry_price is zero or negative — trade bounds rejected", self.uid);
            return;
        }

        self.stop_loss_value = stop_loss_value;
        self.take_profit_value = take_profit_value;

        let risk  = (self.target_entry_price - stop_loss_value).abs();
        let reward = (take_profit_value - self.target_entry_price).abs();

        if risk == 0.0 {
            log::error!("ProposedTrade {}: stop_loss equals entry price — risk is zero, percentages and RR not set", self.uid);
            return;
        }

        self.stop_loss_percentage  = risk / self.target_entry_price;        // How much of our original position we can lose
        self.take_profit_percentage = reward / self.target_entry_price;     // How much of our original position we can gain
        self.risk_reward_ratio = reward / risk;
    }
}

impl Trade for ProposedTrade {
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
