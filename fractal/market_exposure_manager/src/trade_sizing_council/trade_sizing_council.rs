// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc;

// Package
use fractal_common::messages::proposed_trade::ProposedTrade;
use fractal_common::traits::trade::Trade;

// Local
use crate::structs::context::Context;
use crate::structs::council::Council;
use crate::structs::council_consensus::CouncilConsensus;
use crate::structs::council_member::CouncilMember;
use crate::trade_sizing_council::members::{
    mock_member_one::MockMemberOne,
    mock_member_two::MockMemberTwo
};


/// Decides on how much capital to allocate to a given trade.
/// This will take into account the degree of risk, current exposure to the market and how much 
///  capital is available.
#[derive(Debug)]
pub struct TradeSizingCouncil {
    council: Council
}

impl TradeSizingCouncil {
    pub fn new(active_council_members: Vec<String>, parallelise_council_members: bool) -> Self {
        let available_members: Vec<Arc<dyn CouncilMember>> = vec![
            Arc::new(MockMemberOne::new()),
            Arc::new(MockMemberTwo::new())
        ];

        // Filter for active members
        let active_members: Vec<Arc<dyn CouncilMember>> = available_members
            .into_iter()
            .filter(|member| 
                active_council_members.contains(&member.get_name().to_string())
            )
            .collect::<Vec<Arc<dyn CouncilMember>>>();

        Self {
            council: Council::new(
                "TradeSizingCouncil", active_members,
                parallelise_council_members
            )
        }
    }

    /// I think the intention for this will be to return the value assigned to the trade
    /// As in the size of the trade in GBP
    pub fn get_council_consensus(&self, context: &Context, proposed_trade: &ProposedTrade) -> Option<f64> {
        let consensus: CouncilConsensus = self.council.request_council_consensus(
            context, proposed_trade
        );

        log::debug!(
            "TradeSizingCouncil approved trade {} - consensus: £{}",
            proposed_trade.get_uid(),
            consensus.mean_value
        );

        // TODO: Consensus logic
        if consensus.mean_value > 0.0 {
            Some(consensus.mean_value.max(0.0))
        } else {
            None
        }
    }
}
