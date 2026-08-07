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

// Package
use serde::{Deserialize, Serialize};

// Consts
const SECS: [u16; 6] = [60, 300, 900, 1800, 3600, 14400];

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub enum Timescale {
    M1 = 0,
    M5 = 1,
    M15 = 2,
    M30 = 3,
    H1 = 4,
    H4 = 5,
}

impl Timescale {
    pub const SIZE: usize = 6;

    pub const ALL: [Timescale; 6] = [
        Timescale::M1,
        Timescale::M5,
        Timescale::M15,
        Timescale::M30,
        Timescale::H1,
        Timescale::H4,
    ];

    pub fn as_secs(&self) -> u16 {
        // This is sex
        SECS[*self as usize]
    }

    pub fn to_index(&self) -> usize {
        *self as usize
    }

    pub fn to_string(&self) -> String {
        match self {
            Timescale::M1 => "M1".to_string(),
            Timescale::M5 => "M5".to_string(),
            Timescale::M15 => "M15".to_string(),
            Timescale::M30 => "M30".to_string(),
            Timescale::H1 => "H1".to_string(),
            Timescale::H4 => "H4".to_string(),
        }
    }

    pub fn from_string(value: &str) -> Option<Timescale> {
        match value {
            "M1" => Some(Timescale::M1),
            "M5" => Some(Timescale::M5),
            "M15" => Some(Timescale::M15),
            "M30" => Some(Timescale::M30),
            "H1" => Some(Timescale::H1),
            "H4" => Some(Timescale::H4),
            _ => None,
        }
    }

    pub fn from_int(index: usize) -> Option<Timescale> {
        match index {
            0 => Some(Timescale::M1),
            1 => Some(Timescale::M5),
            2 => Some(Timescale::M15),
            3 => Some(Timescale::M30),
            4 => Some(Timescale::H1),
            5 => Some(Timescale::H4),
            _ => None,
        }
    }

    pub fn from_interval(value: u16) -> Option<Timescale> {
        match value {
            1 => Some(Timescale::M1),
            5 => Some(Timescale::M5),
            15 => Some(Timescale::M15),
            30 => Some(Timescale::M30),
            60 => Some(Timescale::H1),
            240 => Some(Timescale::H4),
            _ => None,
        }
    }
}
