// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::fmt::Debug;

// Package
use fractal_common::messages::trade_proposal::TradeProposal;

// Local
use crate::structs::context::Context;

// Traits
pub trait TradeAgent: Debug + 'static + Send + Sync {
    fn run_agent(&self, context: &Context) -> Option<TradeProposal>;
    fn get_name(&self) -> &str;
}
