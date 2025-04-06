// // -----------------------------------------------------------------------------------------------------------------
// // Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// // Reuse of this software or any components within without prior permission is strictly prohibited.
// // Ⓒ 2025 Robert Hannah - All rights reserved.
// // -----------------------------------------------------------------------------------------------------------------

// // Package
// // use rand::Rng;
// use serde::{Deserialize, Serialize};

// // Local
// use crate::messages::timescale::Timescale;
// use crate::utilities::time_utilities;


// #[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
// pub struct Price {
//     pub timestamp:  u32,   // Timesince Epoch in seconds
//     pub timescale:  Timescale,
//     pub open:       f32,
//     pub close:      f32,
//     pub high:       f32,
//     pub low:        f32,
//     pub volume:     f32
// }

// impl Default for Price {
//     fn default() -> Self {
//         Self {
//             timestamp:  0,  
//             timescale:  Timescale::M1,
//             open:       0.0,
//             close:      0.0,
//             high:       0.0,
//             low:        0.0,
//             volume:     0.0,
//         }
//     }
// }

// impl Price {
//     // #[allow(dead_code)]
//     // pub fn random() -> Self {
//     //     let mut rng = rand::thread_rng();
//     //     Self {
//     //         timestamp:  time_utilities::get_current_epoch_time(), 
//     //         timescale:  Timescale::M1,
//     //         open:       rng.gen_range(0_f32..1_000_000_f32), 
//     //         close:      rng.gen_range(0_f32..1_000_000_f32), 
//     //         high:       rng.gen_range(0_f32..1_000_000_f32), 
//     //         low:        rng.gen_range(0_f32..1_000_000_f32), 
//     //         volume:     rng.gen_range(0_f32..1_000_000_f32), 
//     //     }
//     // }

//     pub fn populate_from_kraken_websocket(record: &serde_json::Value) -> Result<Price, String> {
//         let raw_time = record.get("interval_begin")
//             .and_then(|v| v.as_str())
//             .and_then(|ts| time_utilities::convert_kraken_time_to_epoch_seconds(ts))
//             .ok_or("Missing or invalid 'interval_begin'")?;

//         let raw_timecale = record.get("interval")
//             .and_then(|v| v.as_u64())
//             .and_then(|ts| Timescale::from_interval(ts as u16))
//             .ok_or("Missing or invalid 'interval'")?;
    
//         let raw_open = record.get("open")
//             .and_then(|v| v.as_f64())
//             .ok_or("Missing or invalid 'open' price")?;
            
//         let raw_close = record.get("close")
//             .and_then(|v| v.as_f64())
//             .ok_or("Missing or invalid 'close' price")?;
            
//         let raw_high = record.get("high")
//             .and_then(|v| v.as_f64())
//             .ok_or("Missing or invalid 'high' price")?;
            
//         let raw_low = record.get("low")
//             .and_then(|v| v.as_f64())
//             .ok_or("Missing or invalid 'low' price")?;
            
//         let raw_volume = record.get("volume")
//             .and_then(|v| v.as_f64())
//             .ok_or("Missing or invalid 'volume'")?;
    
//         Ok(Price {
//             timestamp: raw_time,
//             timescale: raw_timecale,
//             open: raw_open as f32,
//             close: raw_close as f32,
//             high: raw_high as f32,
//             low: raw_low as f32,
//             volume: raw_volume as f32,
//         })
//     }
// }
