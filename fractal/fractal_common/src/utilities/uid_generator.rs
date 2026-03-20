// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::atomic::{AtomicU32, Ordering};

// Package

// Local
use crate::structs::uid::UID;
use crate::enums::ticker::Ticker;
use crate::enums::trade_direction::TradeDirection;

// Static
static COUNTER: AtomicU32 = AtomicU32::new(1);

pub struct UIDGenerator;

impl UIDGenerator {
    pub fn create_uid(ticker: Ticker, trade_direction: TradeDirection) -> UID {
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        UID::new(ticker, trade_direction, id)
    }
}
