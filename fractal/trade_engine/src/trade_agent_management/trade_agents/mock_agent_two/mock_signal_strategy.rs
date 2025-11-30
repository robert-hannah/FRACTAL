// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::trade_proposal::TradeProposal;
use fractal_common::enums::ohlc::OHLC;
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

        // Check if validity timestamp ends in an 8, cause why not
        if context.get_latest_features().get_time_of_validity_ms() % 10 == 8 {
            log::info!("MA2: Trade found!");
            Some(TradeProposal::new(
                latest_price.get_timestamp_ms(),
                Ticker::BTCUSD,
                TradeDirection::Short,
                latest_price.get(OHLC::Close),
                0f32,
                0f32,
                0f32,
                "MockAgentTwo".to_string()
            ))
        } else {
            None
        }
    }
}
