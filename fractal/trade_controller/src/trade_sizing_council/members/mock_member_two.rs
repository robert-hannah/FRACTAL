// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::trade_proposal::TradeProposal;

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

    fn request_vote(&self, _context: &Context, _trade_proposal: &TradeProposal) -> CouncilMemberVote {
        CouncilMemberVote::new(
            0f32, true, "This is good".to_string()
        )
    }
}
