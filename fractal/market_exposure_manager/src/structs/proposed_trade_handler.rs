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
use std::time::Duration;

// Package
use fractal_common::traits::trade::Trade;
use fractal_common::messages::validated_trade::ValidatedTrade;
use fractal_common::messages::proposed_trade::ProposedTrade;
use fractal_common::enums::trade_state::TradeState;

use tokio::time::Instant;

// Local
use crate::config::Councils;
use crate::structs::context::Context;
use crate::trade_sizing_council::trade_sizing_council::TradeSizingCouncil;
use crate::trade_validation_council::trade_validation_council::TradeValidationCouncil;


#[derive(Debug)]
pub struct ProposedTradeHandler {
    trade_sizing_council: TradeSizingCouncil,
    trade_validation_council: TradeValidationCouncil
}

impl ProposedTradeHandler {
    pub fn new(councils_config: Councils, parallelise_council_members: bool) -> Self {
        Self {
            trade_sizing_council: TradeSizingCouncil::new(
                councils_config.trade_sizing_council.members.members,
                parallelise_council_members
            ),
            trade_validation_council: TradeValidationCouncil::new(
                councils_config.trade_validation_council.members.members,
                parallelise_council_members
            )
        }
    }

    pub fn run_cycle(&self, context: &Context, proposed_trade: &ProposedTrade) -> (Option<ValidatedTrade>, Duration) {
        let cycle_timer = Instant::now();

        if self.trade_validation_council.get_council_consensus(context, proposed_trade) {
            if let Some(sizing_consensus) = self.trade_sizing_council.get_council_consensus(
                context, proposed_trade
            ) {
                let cycle_time = cycle_timer.elapsed();
                log::info!("ProposedTrade ({}) approved! -> Building ValidatedTrade for execution", proposed_trade.get_uid());
                (Some(ProposedTradeHandler::build_validated_trade(proposed_trade, sizing_consensus)), cycle_time)

            } else {
                let cycle_time = cycle_timer.elapsed();
                log::warn!("ProposedTrade ({}) denied by sizing council.", proposed_trade.get_uid());
                (None, cycle_time)
            }

        } else {
            let cycle_time = cycle_timer.elapsed();
            log::info!("ProposedTrade ({}) denied by validation council.", proposed_trade.get_uid());
            (None, cycle_time)
        }
    }
    
    fn build_validated_trade(proposed_trade: &ProposedTrade, sizing_consensus: f64) -> ValidatedTrade {
        ValidatedTrade::new(
            true,
            sizing_consensus,
            0f64,
            proposed_trade,
            TradeState::Pending,
            0f64,
            0f64
        )
    }
}
