// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::trade_proposal::TradeProposal;
use fractal_common::enums::ticker::Ticker;
use fractal_common::enums::trade_direction::TradeDirection;

//  Local
use crate::structs::trade_signal_strategy::TradeSignalStrategy;
use crate::structs::context::Context;


#[derive(Debug)]
pub struct MockSignalStrategy { }

impl MockSignalStrategy {
    pub fn new() -> Self {
        Self { }
    }
}

impl TradeSignalStrategy for MockSignalStrategy {
    fn run_strategy(&self, context: &Context) -> TradeProposal {
        TradeProposal::new(
            10,
            Ticker::BTCUSD,
            TradeDirection::Hold,
            1_000_000f32,
            1_000_000f32,
            1_000_000f32,
            0.5f32,
            "MockAgentOne".to_string()  // Hm
        )
    }
}
