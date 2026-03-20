// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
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
            100f32, true
        )
    }
}
