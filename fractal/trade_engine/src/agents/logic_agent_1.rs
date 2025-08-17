// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use fractal_common::enums::trade_direction::TradeDirection;

// Local
use crate::agents::agent_context::AgentContext;
use crate::agents::agent_trait::AgentTrait;
use crate::config::Agent as ConfigAgent;

#[derive(Clone, Debug)]
pub struct LogicAgent1 {
    pub name: String,
}

impl LogicAgent1 {
    fn new(config: &ConfigAgent) -> LogicAgent1 {
        LogicAgent1 {
            name: config.name.clone(),
        }
    }
}

// impl AgentTrait for LogicAgent1 {
//     fn run(self, context: AgentContext) -> TradeDirection {
//         todo!()
//     }
// }
