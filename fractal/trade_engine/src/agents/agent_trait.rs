// // -----------------------------------------------------------------------------------------------------------------
// // Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// // Reuse of this software or any components within without prior permission is strictly prohibited.
// // Ⓒ 2025 Robert Hannah - All rights reserved.
// // -----------------------------------------------------------------------------------------------------------------
// 
// // Standard
// use std::fmt::Debug;
// 
// // Package
// use fractal_common::enums::trade_direction::TradeDirection;
// 
// // Local
// use crate::agent_trading_pit::context::Context;
// 
// pub trait AgentTrait: Debug + Send + Sync + 'static {
//     fn run(&self, context: Context) -> TradeDirection;
// }
