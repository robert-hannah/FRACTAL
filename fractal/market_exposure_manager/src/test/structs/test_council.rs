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

#![allow(unused_imports, dead_code)]

// Standard
use std::sync::Arc;
use std::any::Any;

// Package
use fractal_common::messages::proposed_trade::ProposedTrade;
use fractal_common::messages::market_data_context::MarketDataContext;
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;
use fractal_common::enums::ticker::Ticker;
use fractal_common::enums::trade_direction::TradeDirection;

// Local
use crate::structs::context::Context;
use crate::structs::council::Council;
use crate::structs::council_member::CouncilMember;
use crate::structs::council_member_vote::CouncilMemberVote;

// --- Mocks ---
#[derive(Debug)]
struct MockCouncilMember {
    name: &'static str,
    vote_value: f64,
    vote_pass: bool,
}

impl MockCouncilMember {
    fn new(name: &'static str, vote_value: f64, vote_pass: bool) -> Self {
        Self {
            name,
            vote_value,
            vote_pass,
        }
    }
}

impl CouncilMember for MockCouncilMember {
    fn get_name(&self) -> &'static str {
        self.name
    }

    fn request_vote(
        &self,
        _context: &Context,
        _proposed_trade: &ProposedTrade
    ) -> CouncilMemberVote {
        CouncilMemberVote {
            value: self.vote_value,
            pass: self.vote_pass,
        }
    }
}

fn create_dummy_context() -> Context {
    // Assuming simple instantiation for test purposes based on previous context
    let mdc = MarketDataContext::new(
        12345678,
        PriceSeriesRegistry::default(),
        FeatureSetRegistry::default()
    );
    let mut context = Context::new(5_000);
    context.set_market_data_context(mdc);
    context
}

fn create_dummy_trade() -> ProposedTrade {
    // Using Default or a minimal construction if Default isn't available.
    // Since we can't see the full trait impls of ProposedTrade, we assume standard struct init.
    // Note: We need to populate fields required by the struct definition found in search.
    // We'll use dummy values.
    ProposedTrade::new(
        1234,
        Ticker::ETHUSD,
        TradeDirection::Long,
        1050.154,
        "MockAgent"
    )
}

// --- Tests ---

#[test]
fn test_council_new() {
    let member1 = Arc::new(MockCouncilMember::new("Member1", 1.0, true));
    let member2 = Arc::new(MockCouncilMember::new("Member2", 2.0, true));
    let members: Vec<Arc<dyn CouncilMember>> = vec![member1, member2];

    // Simply instantiating to ensure no panic and correct construction
    let _council = Council::new("TestCouncil", members, false);
}

#[test]
fn test_council_consensus_mixed_votes() {
    let member1 = Arc::new(MockCouncilMember::new("Member1", 10.0, true));
    let member2 = Arc::new(MockCouncilMember::new("Member2", 20.0, false));
    let member3 = Arc::new(MockCouncilMember::new("Member3", 30.0, true));

    let members: Vec<Arc<dyn CouncilMember>> = vec![member1, member2, member3];
    let council = Council::new("ConsensusCouncil", members, false);

    let context = create_dummy_context();
    let trade = create_dummy_trade();

    let consensus = council.request_council_consensus(&context, &trade);

    // Expected results:
    // Values: 10, 20, 30
    // Mean: 20
    // Median: 20
    // Votes For: 2 (Member1, Member3)
    // Votes Against: 1 (Member2)

    assert_eq!(consensus.mean_value, 20.0);
    assert_eq!(consensus.median_value, 20.0);
    assert_eq!(consensus.votes_for, 2);
    assert_eq!(consensus.votes_against, 1);
}

#[test]
fn test_council_consensus_all_fail() {
    let member1 = Arc::new(MockCouncilMember::new("Member1", 0.0, false));
    let member2 = Arc::new(MockCouncilMember::new("Member2", 0.0, false));

    let members: Vec<Arc<dyn CouncilMember>> = vec![member1, member2];
    let council = Council::new("FailCouncil", members, false);

    let context = create_dummy_context();
    let trade = create_dummy_trade();

    let consensus = council.request_council_consensus(&context, &trade);

    assert_eq!(consensus.mean_value, 0.0);
    assert_eq!(consensus.median_value, 0.0);
    assert_eq!(consensus.votes_for, 0);
    assert_eq!(consensus.votes_against, 2);
}
