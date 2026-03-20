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

// Traits
pub trait TradeAgent: Debug + 'static + Send + Sync {
    fn run_agent(&self, context: &Context) -> Option<ProposedTrade>;
    fn get_name(&self) -> &str;
}
