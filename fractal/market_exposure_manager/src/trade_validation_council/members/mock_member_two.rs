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

// Local
use crate::structs::council_member::CouncilMember;
use crate::structs::context::Context;
use crate::structs::council_member_vote::CouncilMemberVote;


#[derive(Debug)]
pub struct MockMemberTwo {
    name: &'static str
}

impl MockMemberTwo {
    pub fn new() -> Self {
        Self { name: "MockMemberTwo" }
    }
}

impl CouncilMember for MockMemberTwo {
    fn get_name(&self) -> &'static str {
        self.name
    }

    fn request_vote(&self, _context: &Context, _proposed_trade: &ProposedTrade) -> CouncilMemberVote {
        CouncilMemberVote::new(
            100f64, true
        )
    }
}
