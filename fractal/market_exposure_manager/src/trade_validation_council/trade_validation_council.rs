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
use std::sync::Arc;

// Package
use fractal_common::messages::proposed_trade::ProposedTrade;
use fractal_common::traits::trade::Trade;

// Local
use crate::structs::context::Context;
use crate::structs::council::Council;
use crate::structs::council_consensus::CouncilConsensus;
use crate::structs::council_member::CouncilMember;
use crate::trade_validation_council::members::{
    mock_member_one::MockMemberOne,
    mock_member_two::MockMemberTwo
};


/// Sanity check in regard to the overall market picture.
/// Checks if we're betting against the market and any other factors which may affect the trade, 
/// like news, Trump speeches, WWIII announcement etc etc.
#[derive(Debug)]
pub struct TradeValidationCouncil {
    council: Council
}

impl TradeValidationCouncil {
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
                "TradeValidationCouncil", active_members,
                parallelise_council_members
            )
        }
    }

    /// I think the intention for this will be to return the overall consensus of the council.
    /// As in whether the trade should be accepted or rejected.
    /// Could take into account an overall accept/deny or a weighted sum of confidences.
    pub fn get_council_consensus(&self, context: &Context, proposed_trade: &ProposedTrade) -> bool {
        let consensus: CouncilConsensus = self.council.request_council_consensus(
            context, proposed_trade
        );

        // TODO: Consensus logic
        log::debug!(
            "TradeValidationCouncil approved trade {} - \n Consensus: {} APPROVED / {} REJECTED",
            proposed_trade.get_uid(),
            consensus.votes_for,
            consensus.votes_against
        );
        consensus.votes_for > consensus.votes_against
    }
}
