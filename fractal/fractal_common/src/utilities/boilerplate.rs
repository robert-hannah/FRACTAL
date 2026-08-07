// // -----------------------------------------------------------------------------------------------------------------
// // Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// //
// // Copyright 2026 Robert Hannah
// //
// // Licensed under the Apache License, Version 2.0 (the "License");
// // you may not use this file except in compliance with the License.
// // You may obtain a copy of the License at
// //
// //     http://www.apache.org/licenses/LICENSE-2.0
// //
// // Unless required by applicable law or agreed to in writing, software
// // distributed under the License is distributed on an "AS IS" BASIS,
// // WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// // See the License for the specific language governing permissions and
// // limitations under the License.
// // -----------------------------------------------------------------------------------------------------------------

// // Package
// use termion::terminal_size;
// use tokio::time::{sleep, Duration};

// pub async fn write_boilerplate(version_name: &str) {
//     let delay = 100;
//     let (width, _height) = terminal_size().unwrap();
//     let width = width as usize;

//     // Helper function to center-align text
//     fn center_text(text: &str, width: usize) -> String {
//         let text_len = text.len();
//         if text_len >= width {
//             text.to_string()  // If the text is longer than the terminal width, just return it
//         } else {
//             let padding = (width - text_len) / 2;
//             format!("{:padding$}{}", "", text, padding = padding)
//         }
//     }

//     let ascii_art = r#"
//       ______ ____   ___    ______ ______ ___     __
//      / ____// __ \ /   |  / ____//_  __//   |   / /
//     / /_   / /_/ // /| | / /      / /  / /| |  / /
//    / __/  / _, _// ___ |/ /___   / /  / ___ | / /___
//   /_/    /_/ |_|/_/  |_|\____/  /_/  /_/  |_|/_____/ "#;

//     // Print the ASCII art and copyright notice
//     println!("{}", "\n".repeat(30));
//     sleep(Duration::from_millis(delay)).await;

//     // Repeat "=" centered
//     println!("{}", "=".repeat(width));
//     sleep(Duration::from_millis(delay)).await;

//     println!("{}", "=".repeat(width));
//     sleep(Duration::from_millis(delay)).await;

//     // Center and print the ASCII art
//     for line in ascii_art.split('\n') {
//         println!("{}", center_text(line, width));
//         sleep(Duration::from_millis(delay)).await;
//     }

//     println!("");
//     sleep(Duration::from_millis(delay)).await;

//     println!("{}", center_text("Future-Ready Autonomous Crypto Trading Agent Laboratory", width));
//     sleep(Duration::from_millis(delay)).await;

//     println!("{}", center_text("© 2026 Robert Hannah. Licensed under the Apache License 2.0.", width));
//     sleep(Duration::from_millis(delay)).await;

//     println!("");
//     sleep(Duration::from_millis(delay)).await;

//     println!("{}", center_text(["- - - ", version_name, " - - - "].concat().as_str(), width));
//     sleep(Duration::from_millis(delay)).await;

//     println!("");
//     sleep(Duration::from_millis(delay)).await;

//     // Repeat " . " centered
//     println!("{}", center_text(&" . ".repeat(width), width));
//     sleep(Duration::from_millis(delay)).await;

//     println!("");
//     sleep(Duration::from_millis(delay)).await;

//     println!("{}", center_text("When something is important enough, you do it.   Even if the odds are not in your favour.", width));
//     sleep(Duration::from_millis(delay)).await;

//     println!("");
//     sleep(Duration::from_millis(delay)).await;

//     // Repeat "=" centered again
//     println!("{}", "=".repeat(width));
//     sleep(Duration::from_millis(delay)).await;

//     println!("{}", "=".repeat(width));
//     sleep(Duration::from_millis(delay)).await;

//     println!("\n");
//     sleep(Duration::from_millis(500)).await;
// }
