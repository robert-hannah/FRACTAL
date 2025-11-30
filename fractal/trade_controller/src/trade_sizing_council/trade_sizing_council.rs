// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package

use fractal_common::messages::trade_proposal::TradeProposal;
// Local
use crate::structs::context::Context;
use crate::structs::council::Council;
use crate::structs::council_consensus::CouncilConsensus;


pub struct TradeSizingCouncil {
    council: Council
}

impl TradeSizingCouncil {
    pub fn new(active_council_members: Vec<String>) -> Self {
        Self {
            council: Council::new("TradeSizingCouncil", Vec::new())
        }
    }

    /// I think the intention for this will be to return the value assigned to the trade
    /// As in the size of the trade in GBP
    pub fn get_council_consensus(&self, context: &Context, trade_proposal: &TradeProposal) -> f32 {
        let consensus: CouncilConsensus = self.council.request_council_consensus(
            context, trade_proposal
        );
        consensus.mean_value
    }
}
