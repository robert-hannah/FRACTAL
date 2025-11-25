// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use serde::{Deserialize, Serialize};

// Local
use crate::enums::ticker::Ticker;
use crate::enums::trade_direction::TradeDirection;


#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TradeProposal {
    time_of_validity_ms: u64,
    ticker: Ticker,
    trade_direction: TradeDirection,
    price_at_time_of_signal: f32,
    stop_loss: f32,
    take_profit: f32,
    risk_reward_ratio: f32,
    agent_name: String
}

impl TradeProposal {
    pub fn new(
        time_of_validity_ms: u64,
        ticker: Ticker,
        trade_direction: TradeDirection,
        price_at_time_of_signal: f32,
        stop_loss: f32,
        take_profit: f32,
        risk_reward_ratio: f32,
        agent_name: String
    ) -> Self {
        Self {
            time_of_validity_ms,
            ticker,
            trade_direction,
            price_at_time_of_signal,
            stop_loss,
            take_profit,
            risk_reward_ratio,
            agent_name
        }
    }

    pub fn set_trade_bounds(&mut self, stop_loss: f32, take_profit: f32) {
        // TODO: Calc risk/reward ratio here
        self.stop_loss = stop_loss;
        self.take_profit = take_profit;
    }
}
