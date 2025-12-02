// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::proposed_trade::ProposedTrade;

// Local
use crate::structs::trade_bound_strategy::TradeBoundStrategy;
use crate::structs::context::Context;


#[derive(Debug)]
pub struct MockBoundStrategy { }

impl MockBoundStrategy {
    pub fn new() -> Self {
        Self { }
    }
}

impl TradeBoundStrategy for MockBoundStrategy {
    fn run_strategy(&self, _context: &Context, initial_proposed_trade: &mut ProposedTrade) {
        initial_proposed_trade.set_trade_bounds(
            1_000_000f32, 2_000_000f32
        );
    }
}
