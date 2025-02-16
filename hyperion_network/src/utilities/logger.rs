// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT2
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2024 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------
//   MEMBER OF HYPERION COMPONENT NETWORK
// -----------------------------------------------------------------------------------------------------------------

// Package
use colored::*;
use log::{Level, LevelFilter, Metadata, Record, SetLoggerError};


// Define a simple logger that will handle logging messages with colour
pub struct Logger {
    pub min_log_level: LevelFilter
}

impl log::Log for Logger {
    // Check against minimum log level
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level().to_level_filter() <= self.min_log_level
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            let level = match record.level() {
                Level::Error => "ERROR".red(),
                Level::Warn => "WARN".yellow(),
                Level::Info => "INFO".green(),
                Level::Debug => "DEBUG".bright_cyan(),
                Level::Trace => "TRACE".blue(),
            };

            // Print the log message with colors
            println!("{} - {}", level, record.args());
        }
    }

    fn flush(&self) {}
}


// Function to initializs the logger
pub fn initialise_logger() -> Result<(), SetLoggerError> {
    let logger = Logger {
        min_log_level: LevelFilter::Debug,
    };

    // Set the logger as the global logger
    log::set_boxed_logger(Box::new(logger))?;
    log::set_max_level(LevelFilter::Debug);
    Ok(())
}
