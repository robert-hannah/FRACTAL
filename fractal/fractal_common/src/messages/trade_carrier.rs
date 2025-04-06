// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Local
use crate::messages::trade::Trade;


#[allow(dead_code)]
pub struct TradeCarrier {
    pub trades: Vec<Trade>
}

#[allow(dead_code)]
impl TradeCarrier {
    // Constructor to create a new TradeCarrier with an empty list of trades
    pub fn new() -> Self {
        // This should be a default lol
        TradeCarrier {
            trades: Vec::new(),
        }
    }

    // Method to add a trade to the TradeCarrier
    pub fn add_trade(&mut self, trade: Trade) {
        self.trades.push(trade);
    }

    // Method to retrieve all trades
    pub fn get_trades(&self) -> &Vec<Trade> {
        &self.trades
    }
}
