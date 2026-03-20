// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::fmt::Debug;

// Package
use fractal_common::messages::proposed_trade::ProposedTrade;

// Local
use crate::structs::context::Context;
use crate::structs::council_member_vote::CouncilMemberVote;

// Traits
pub trait CouncilMember: Debug + 'static + Send + Sync {
    fn get_name(&self) -> &'static str;
    fn request_vote(&self, context: &Context, proposed_trade: &ProposedTrade) -> CouncilMemberVote;
}
