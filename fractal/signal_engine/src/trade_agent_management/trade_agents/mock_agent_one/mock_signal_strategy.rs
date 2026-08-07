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
use fractal_common::messages::proposed_trade::ProposedTrade;
use fractal_common::enums::{
    ohlc::OHLC,
    ticker::Ticker,
    timescale::Timescale,
    trade_direction::TradeDirection
};

// Local
use crate::structs::trade_signal_strategy::TradeSignalStrategy;
use crate::structs::context::Context;


#[derive(Debug)]
pub struct MockSignalStrategy { }

impl MockSignalStrategy {
    pub fn new() -> Self {
        Self { }
    }
}

impl TradeSignalStrategy for MockSignalStrategy {
    fn run_strategy(&self, context: &Context) -> Option<ProposedTrade> {
        let latest_price = context.get_latest_prices().get_price_series(&Timescale::M1)?.get_prices()[0];

        // Check if validity timestamp ends in a 6, cause why not
        if context.get_latest_features().get_time_of_validity_ms() % 10 == 6 {
            Some(ProposedTrade::new(
                latest_price.get_timestamp_ms(),
                Ticker::BTCUSD,
                TradeDirection::Long,
                latest_price.get(OHLC::Close),
                "MockAgentOne"
            ))
        } else {
            None
        }
    }
}
