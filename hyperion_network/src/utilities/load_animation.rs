// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT2
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2024 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------
//   MEMBER OF HYPERION COMPONENT NETWORK
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::thread;
use tokio::time::{sleep, Duration};
use std::io::{self, Write};

// Package
use colored::ColoredString;

// Constants
const SPINNER_CHARS: [&str; 4] = ["|", "/", "-", "\\"];


pub async fn load_animation(print_string: &str, connection_result: &ColoredString) {
    for _ in 0..10 {
        for &ch in &SPINNER_CHARS {
            print!("\r{}{}", print_string, ch); // \r brings the cursor back to the beginning of the line
            io::stdout().flush().unwrap(); // Flush to ensure the character is printed immediately
            thread::sleep(Duration::from_millis(50)); // Pause for a short period
        }
    }

    // Clear the line after finishing and print result
    print!("\r");
    io::stdout().flush().unwrap();
    println!("{}{}{}", print_string, find_print_gap(print_string), connection_result); 

    // println!("\n");
    sleep(Duration::from_millis(200)).await;
}

fn find_print_gap(print_string: &str) -> String  {
    let gap: i8 = 30 + (40 - print_string.chars().count() as i8);
    " ".repeat(gap as usize)
}
