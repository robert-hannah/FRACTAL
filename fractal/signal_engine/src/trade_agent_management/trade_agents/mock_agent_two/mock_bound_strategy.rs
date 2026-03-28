// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::proposed_trade::ProposedTrade;
use fractal_common::traits::trade::Trade;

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
        let initial_price = initial_proposed_trade.get_target_entry_price();
        initial_proposed_trade.set_trade_bounds(
            initial_price * 0.9999, initial_price * 1.0002,
        );
    }
}
