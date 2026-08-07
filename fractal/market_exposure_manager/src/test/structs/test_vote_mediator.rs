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

// Package

// Local
use crate::structs::council_member_vote::CouncilMemberVote;
use crate::structs::vote_mediator::VoteMediator;


#[test]
fn test_build_consensus_empty() {
    let votes: Vec<CouncilMemberVote> = vec![];
    let consensus = VoteMediator::build_consensus(votes);

    assert_eq!(consensus.mean_value, 0.0);
    assert_eq!(consensus.median_value, 0.0);
    assert_eq!(consensus.votes_for, 0);
    assert_eq!(consensus.votes_against, 0);
}

#[test]
fn test_build_consensus_single_vote() {
    let votes = vec![
        CouncilMemberVote { value: 10.0, pass: true },
    ];
    let consensus = VoteMediator::build_consensus(votes);

    assert_eq!(consensus.mean_value, 10.0);
    assert_eq!(consensus.median_value, 10.0);
    assert_eq!(consensus.votes_for, 1);
    assert_eq!(consensus.votes_against, 0);
}

#[test]
fn test_build_consensus_odd_votes() {
    // Values: 10, 20, 30. Mean: 20. Median: 20.
    let votes = vec![
        CouncilMemberVote { value: 10.0, pass: true },
        CouncilMemberVote { value: 20.0, pass: true },
        CouncilMemberVote { value: 30.0, pass: false },
    ];
    let consensus = VoteMediator::build_consensus(votes);

    assert_eq!(consensus.mean_value, 20.0);
    assert_eq!(consensus.median_value, 20.0);
    assert_eq!(consensus.votes_for, 2);
    assert_eq!(consensus.votes_against, 1);
}

#[test]
fn test_build_consensus_even_votes() {
    // Values: 10, 20, 30, 40. Mean: 25. Median: (20+30)/2 = 25.
    let votes = vec![
        CouncilMemberVote { value: 10.0, pass: true },
        CouncilMemberVote { value: 40.0, pass: false },
        CouncilMemberVote { value: 20.0, pass: true },
        CouncilMemberVote { value: 30.0, pass: false },
    ];
    let consensus = VoteMediator::build_consensus(votes);

    assert_eq!(consensus.mean_value, 25.0);
    assert_eq!(consensus.median_value, 25.0);
    assert_eq!(consensus.votes_for, 2);
    assert_eq!(consensus.votes_against, 2);
}

#[test]
fn test_build_consensus_unsorted_values() {
    // Values: 100, 1, 50. Sorted: 1, 50, 100. Median: 50.
    let votes = vec![
        CouncilMemberVote { value: 100.0, pass: true },
        CouncilMemberVote { value: 1.0, pass: true },
        CouncilMemberVote { value: 50.0, pass: true },
    ];
    let consensus = VoteMediator::build_consensus(votes);

    // Mean: 151 / 3 = 50.333...
    assert!((consensus.mean_value - 50.3333).abs() < 0.001);
    assert_eq!(consensus.median_value, 50.0);
}
