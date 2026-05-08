// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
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
        let mut values: Vec<f32> = votes.iter()
            .map(|v| v.value)
            .filter(|v| v.is_finite())
            .collect();

        // Mean
        let mean = if values.is_empty() {
            0.0
        } else {
            values.iter().sum::<f32>() / values.len() as f32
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
