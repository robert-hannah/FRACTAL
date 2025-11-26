// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

use fractal_common::enums::ohlc::OHLC;
// Package
use fractal_common::messages::trade_proposal::TradeProposal;
use fractal_common::enums::ticker::Ticker;
use fractal_common::enums::timescale::Timescale;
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
    fn run_strategy(&self, context: &Context) -> Option<TradeProposal> {
        let latest_price = context.get_latest_prices().get_price_series(&Timescale::M1).get_prices()[0];

        // Check if timestamp is divisible by 4, cause why not
        if latest_price.get_timestamp_ms() % 4 == 0 {
            Some(TradeProposal::new(
                latest_price.get_timestamp_ms(),
                Ticker::BTCUSD,
                TradeDirection::Short,
                latest_price.get(OHLC::Close),
                0f32,
                0f32,
                0f32,
                "MockAgentOne".to_string()
            ))
        } else {
            None
        }
    }
}
