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

// Package

// Local
use crate::structs::council_member_vote::CouncilMemberVote;
use crate::structs::council_consensus::CouncilConsensus;


#[allow(dead_code)]
pub struct VoteMediator { }

impl VoteMediator {
    pub fn build_consensus(votes: Vec<CouncilMemberVote>) -> CouncilConsensus {
        // Extract finite values only — NaN/Inf votes from a broken council member are treated as abstain
        let mut values: Vec<f64> = votes.iter()
            .map(|v| v.value)
            .filter(|v| v.is_finite())
            .collect();

        // Mean
        let mean = if values.is_empty() {
            0.0
        } else {
            values.iter().sum::<f64>() / values.len() as f64
        };

        // Median
        values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let median = if values.is_empty() {
            0.0
        } else {
            let mid = values.len() / 2;
            if values.len() % 2 == 0 {
                (values[mid - 1] + values[mid]) / 2.0
            } else {
                values[mid]
            }
        };

        // Votes for / against
        let votes_for  = votes.iter().filter(|v| v.pass).count();
        let votes_against = votes.len() - votes_for;

        CouncilConsensus::new(mean, median, votes_for, votes_against)
    }
}
