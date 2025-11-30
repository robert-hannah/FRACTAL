// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc;

// Package
use fractal_common::messages::trade_proposal::TradeProposal;
use rayon::prelude::*;  // par_iter() import

//  Local
use crate::structs::context::Context;
use crate::structs::council_consensus::CouncilConsensus;
use crate::structs::council_member::CouncilMember;
use crate::structs::council_member_vote::CouncilMemberVote;
use crate::structs::vote_mediator::VoteMediator;


#[derive(Debug)]
pub struct Council {
    name: &'static str,
    members: Vec<Arc<dyn CouncilMember>>
}

impl Council {
    pub fn new(name: &'static str, members: Vec<Arc<dyn CouncilMember>>) -> Self {
        log::debug!("{} of {} members is ready!\n{}",
            name,
            members.len(),
            members
                .iter()
                .map(|agent: &Arc<dyn CouncilMember>| agent.get_name())
                .collect::<Vec<_>>()
                .join(", ")
            );

        Self {
            name, members
        }
    }
    
    pub fn request_council_consensus(
        &self,
        context: &Context,
        trade_proposal: &TradeProposal
    ) -> CouncilConsensus {
        VoteMediator::build_consensus(self.request_votes(context, trade_proposal))
    }

    fn request_votes(
        &self,
        context: &Context,
        trade_proposal: &TradeProposal
    ) -> Vec<CouncilMemberVote> {
        self.members
            .par_iter()
            .map(|member|
                member.request_vote(context, trade_proposal)
            )
            .collect::<Vec<CouncilMemberVote>>()
    }
}
