// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::validated_trade::ValidatedTrade;
use fractal_common::messages::trade_proposal::TradeProposal;

//  Local
use crate::config::Councils;
use crate::structs::context::Context;
use crate::trade_sizing_council::trade_sizing_council::TradeSizingCouncil;
use crate::trade_validation_council::trade_validation_council::TradeValidationCouncil;


#[derive(Debug)]
pub struct TradeProposalManager {
    trade_sizing_council: TradeSizingCouncil,
    trade_validation_council: TradeValidationCouncil
}

impl TradeProposalManager {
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

    pub fn handle_trade_proposal(&self, context: &Context, trade_proposal: &TradeProposal) -> Option<ValidatedTrade> {
        if self.trade_validation_council.get_council_consensus(context, trade_proposal) {
            let sizing_consensus = self.trade_sizing_council.get_council_consensus(
                context, trade_proposal
            );
            Some(self.b)
        } else {
            log::info!("TradeProposal denied");
            None
        }
    }
    
    fn build_validated_trade(trade_proposal: TradeProposal, sizing_consensus: f32) -> ValidatedTrade {
        ValidatedTrade::new(
            trade_proposal.get_time_of_validity_ms(),
            trade_proposal.get_ticker(),
            trade_proposal.get_trade_direction(),
            
        )
    }
}
