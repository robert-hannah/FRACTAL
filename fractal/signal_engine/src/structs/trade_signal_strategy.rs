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
/// Trade signal strategy allows SignalEngine to generate entry points and a direction, piped into a proposed trade
pub trait TradeSignalStrategy: Debug + 'static + Send + Sync {
    fn run_strategy(&self, context: &Context) -> Option<ProposedTrade>;
}
