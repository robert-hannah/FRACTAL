// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::proposed_trade::ProposedTrade;

// Local
use crate::structs::council_member::CouncilMember;
use crate::structs::context::Context;
use crate::structs::council_member_vote::CouncilMemberVote;


#[derive(Debug)]
pub struct MockMemberOne {
    name: &'static str
}

impl MockMemberOne {
    pub fn new() -> Self {
        Self { name: "MockMemberOne" }
    }
}

impl CouncilMember for MockMemberOne {
    fn get_name(&self) -> &'static str {
        self.name
    }

    fn request_vote(&self, _context: &Context, _proposed_trade: &ProposedTrade) -> CouncilMemberVote {
        CouncilMemberVote::new(
            100f32, true
        )
    }
}
