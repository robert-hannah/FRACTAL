// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::fmt::Debug;

// Package
use fractal_common::messages::proposed_trade::ProposedTrade;

// Local
use crate::structs::context::Context;

// Traits
/// Trade bound strategy allows SignalEngine to generate take profits and stop losses for proposed trades
pub trait TradeBoundStrategy: Debug + 'static + Send + Sync {
    fn run_strategy(&self, context: &Context, initial_proposed_trade: &mut ProposedTrade);
}
