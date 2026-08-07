// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
//
// Copyright 2026 Robert Hannah
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc;
use std::time::Duration;

// Package
use fractal_common::traits::trade::Trade;
use fractal_common::messages::proposed_trade::ProposedTrade;
use rayon::prelude::*;  // par_iter() import
use tokio::time::Instant;

// Local
use crate::structs::trade_agent::TradeAgent;
use crate::structs::context::Context;
use crate::trade_agent_management::trade_agents::{
    mock_agent_one::mock_agent_one::MockAgentOne,
    mock_agent_two::mock_agent_two::MockAgentTwo
};


#[derive(Debug)]
pub struct TradeAgentManager {
    active_agents: Vec<Arc<dyn TradeAgent>>,
    parallelise_agents: bool
}

impl TradeAgentManager {
    pub fn new(active_agent_names: Vec<String>, parallelise_agents: bool) -> Self {
        // Build and collect all agents
        let available_agents: Vec<Arc<dyn TradeAgent>> = vec![
            Arc::new(MockAgentOne::new()), 
            Arc::new(MockAgentTwo::new())
        ];

        // Filter for active agents
        let active_agents: Vec<Arc<dyn TradeAgent>> = available_agents
            .into_iter()
            .filter(|agent| 
                active_agent_names.contains(&agent.get_name().to_string())
            )
            .collect::<Vec<Arc<dyn TradeAgent>>>();

        log::debug!("{} TradeAgents are ready!\n{}",
            active_agents.len(),
            active_agents
                .iter()
                .map(|agent: &Arc<dyn TradeAgent>| agent.get_name())
                .collect::<Vec<_>>()
                .join(", ")
            );
        Self {
            active_agents,
            parallelise_agents
        }
    }

    pub fn run_cycle(&self, context: &Context) -> (Vec<ProposedTrade>, Duration) {
        let cycle_timer = Instant::now();

        // This is literally peak rust, I am in awe.
        // Context is an immutable borrow, so no need to clone and unlimited copies
        // par_iter runs the loop concurrently with a super lightweight non-blocking multithread
        // framework. Function returns when all threads (agents) are complete. Easy :)
        // This will also unpack the optionals and return an empty vector if there are no trades,
        // However, parallelising for lightweight agents is not recommended, as it will be slower.
        // Hence, the config param
        let proposed_trades = match self.parallelise_agents {
            true => self.active_agents
                .par_iter()
                .filter_map(|agent| agent.run_agent(context))
                .collect::<Vec<ProposedTrade>>(),
            false => {
                let mut proposed_trades = vec![];
                for agent in &self.active_agents {
                    if let Some(trade) = agent.run_agent(context) {
                        proposed_trades.push(trade);
                    }
                }
                proposed_trades
            }
        };
        
        let cycle_time = cycle_timer.elapsed();
        log::debug!("TradeAgentManager successfully ran all TradeAgents in {:?}", cycle_time);
        for proposed_trade in proposed_trades.iter() {
            log::info!(
                "{}: Trade signal found! New proposed trade generated:\n UID: {}",
                proposed_trade.get_signal_agent_name(),
                proposed_trade.get_uid()
            );
        }

        (proposed_trades, cycle_time)
    }
}
