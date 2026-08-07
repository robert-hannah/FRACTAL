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
use rayon::prelude::*;  // par_iter() import

// Local
use crate::structs::context::Context;
use crate::structs::council_consensus::CouncilConsensus;
use crate::structs::council_member::CouncilMember;
use crate::structs::council_member_vote::CouncilMemberVote;
use crate::structs::vote_mediator::VoteMediator;


#[derive(Debug)]
pub struct Council {
    members: Vec<Arc<dyn CouncilMember>>,
    parallelise_council_members: bool
}

impl Council {
    pub fn new(name: &str, members: Vec<Arc<dyn CouncilMember>>, parallelise_council_members: bool) -> Self {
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
            members,
            parallelise_council_members
        }
    }
    
    pub fn request_council_consensus(
        &self,
        context: &Context,
        proposed_trade: &ProposedTrade
    ) -> CouncilConsensus {
        VoteMediator::build_consensus(self.request_votes(context, proposed_trade))
    }

    fn request_votes(
        &self,
        context: &Context,
        proposed_trade: &ProposedTrade
    ) -> Vec<CouncilMemberVote> {
        if self.parallelise_council_members {
            self.members
                .par_iter()
                .map(|member|
                    member.request_vote(context, proposed_trade)
                )
                .collect::<Vec<CouncilMemberVote>>()
        } else {
            self.members
                .iter()
                .map(|member|
                    member.request_vote(context, proposed_trade)
                ).collect::<Vec<CouncilMemberVote>>()
        }
    }
}
