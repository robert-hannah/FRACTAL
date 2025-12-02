// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::traits::trade::Trade;
use fractal_common::messages::validated_trade::ValidatedTrade;
use fractal_common::messages::proposed_trade::ProposedTrade;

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
    pub fn new(councils_config: Councils) -> Self {
        Self {
            trade_sizing_council: TradeSizingCouncil::new(
                councils_config.trade_sizing_council.members.members
            ),
            trade_validation_council: TradeValidationCouncil::new(
                councils_config.trade_validation_council.members.members
            )
        }
    }

    pub fn run_cycle(&self, context: &Context, proposed_trade: &ProposedTrade) -> Option<ValidatedTrade> {
        if self.trade_validation_council.get_council_consensus(context, proposed_trade) {
            let sizing_consensus = self.trade_sizing_council.get_council_consensus(
                context, proposed_trade
            );
            log::info!("ProposedTrade ({}) approved! -> Building ValidatedTrade for execution", proposed_trade.get_uid());
            Some(ProposedTradeHandler::build_validated_trade(proposed_trade, sizing_consensus))
        } else {
            log::info!("ProposedTrade ({}) denied", proposed_trade.get_uid());
            None
        }
    }
    
    fn build_validated_trade(proposed_trade: &ProposedTrade, sizing_consensus: f32) -> ValidatedTrade {
        ValidatedTrade::new(
            true,
            sizing_consensus,
            proposed_trade
        )
    }
}
