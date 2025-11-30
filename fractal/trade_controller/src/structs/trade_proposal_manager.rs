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
use crate::config::Config;
use crate::structs::context::Context;
use crate::trade_sizing_council::trade_sizing_council::TradeSizingCouncil;
use crate::trade_validation_council::trade_validation_council::TradeValidationCouncil;

pub struct TradeProposalManager {
    trade_sizing_council: TradeSizingCouncil,
    trade_validation_council: TradeValidationCouncil
}

impl TradeProposalManager {
    pub fn new(config: Config) -> Self {
        Self {
            trade_sizing_council: TradeSizingCouncil::new(Vec::new()),
            trade_validation_council: TradeValidationCouncil::new(Vec::new())
        }
    }

    pub fn handle_trade_proposal(&self, context: &Context, trade_proposal: &TradeProposal) -> Option<ValidatedTrade> {
        ValidatedTrade::new()  // TODO: Hehe
    }
}