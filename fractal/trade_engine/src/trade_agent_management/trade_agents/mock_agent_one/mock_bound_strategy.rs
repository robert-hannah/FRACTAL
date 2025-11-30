// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::trade_proposal::TradeProposal;

//  Local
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
    fn run_strategy(&self, _context: &Context, initial_trade_proposal: &mut TradeProposal) {
        initial_trade_proposal.set_trade_bounds(
            1_000_000f32, 2_000_000f32
        );
    }
}
