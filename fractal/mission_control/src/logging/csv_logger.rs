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
use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};

// Package
use fractal_common::enums::trade_state::TradeState;
use fractal_common::messages::account_data_context::AccountDataContext;
use fractal_common::messages::status_update::StatusUpdate;
use fractal_common::messages::validated_trade::ValidatedTrade;
use fractal_common::traits::trade::Trade;

// Local
use crate::config::CsvLogging;

// ---- Headers ------------------------------------------------------------------------------------

const TRADE_HEADER: &str =
    "uid,event_type,ticker,direction,trade_state,size_value,size_with_leverage,\
     target_entry_price,actual_entry_price,stop_loss,stop_loss_pct,take_profit,take_profit_pct,\
     rr_ratio,result_value,result_pct,signal_agent,\
     time_of_candle_ms,time_of_execution_ms,time_of_close_ms";

// Condensed trades schema — written in place of TRADE_HEADER when condensed mode is on.
const CONDENSED_TRADE_HEADER: &str =
    "uid,direction,size_value,result_value,result_pct,duration_minutes,time_of_close_s";

const ACCOUNT_HEADER: &str =
    "timestamp_ms,capital_total,capital_available,capital_deployed,\
     leverage,notional_exposure,equity,unrealised_pnl,used_margin,margin_level";

const STATUS_HEADER: &str = "timestamp_ms,component_name,key,value";

// ---- CsvLogger ----------------------------------------------------------------------------------

pub struct CsvLogger {
    trade_writer:   Option<BufWriter<File>>,
    account_writer: Option<BufWriter<File>>,
    status_writer:  Option<BufWriter<File>>,
    trades_condensed: bool,
}

impl std::fmt::Debug for CsvLogger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CsvLogger").finish()
    }
}

impl CsvLogger {
    /// Open a writer for each CSV log type that is enabled in `config`. Disabled types
    /// produce no writer. Each enabled type is written to its configured file path.
    pub fn new(config: &CsvLogging) -> Result<Self, std::io::Error> {
        // Condensed mode swaps the trades file for a slimmer schema (see CONDENSED_TRADE_HEADER).
        let trades_condensed = config.trades.condensed;
        let trade_header = if trades_condensed { CONDENSED_TRADE_HEADER } else { TRADE_HEADER };

        Ok(Self {
            trade_writer: Self::open_target(
                config.trades.enabled,  &config.trades.file_path,  trade_header,
            )?,
            account_writer: Self::open_target(
                config.account.enabled, &config.account.file_path, ACCOUNT_HEADER,
            )?,
            status_writer: Self::open_target(
                config.status.enabled,  &config.status.file_path,  STATUS_HEADER,
            )?,
            trades_condensed,
        })
    }

    /// Open a writer for a single CSV log type at its configured `file_path`, or `None`
    /// if that type is disabled. Missing parent directories are created.
    fn open_target(
        enabled: bool,
        file_path: &str,
        header: &str,
    ) -> Result<Option<BufWriter<File>>, std::io::Error> {
        if !enabled {
            return Ok(None);
        }

        let file = Self::open_csv(file_path, header)?;
        log::info!("CsvLogger: logging to {file_path}");

        Ok(Some(BufWriter::new(file)))
    }

    /// Log a trade state-transition event. `event_type` should be the TradeState string
    /// of the new state (e.g. "OPEN", "CLOSED", "ABANDONED", "PENDING").
    ///
    /// In condensed mode only completed trades (closed / abandoned) are recorded, using
    /// the reduced column set in CONDENSED_TRADE_HEADER.
    pub fn log_trade_event(&mut self, trade: &ValidatedTrade, event_type: &str) {
        if self.trades_condensed {
            self.log_trade_event_condensed(trade);
        } else {
            self.log_trade_event_full(trade, event_type);
        }
    }

    /// Full trades row — every column in TRADE_HEADER, written for any trade event.
    fn log_trade_event_full(&mut self, trade: &ValidatedTrade, event_type: &str) {
        let Some(writer) = self.trade_writer.as_mut() else { return };

        let optional_f64 = |v: Option<f64>| -> String {
            v.map(|x| format!("{x:.4}")).unwrap_or_default()
        };
        let optional_u64 = |v: Option<u64>| -> String {
            v.map(|x| x.to_string()).unwrap_or_default()
        };

        let result = writeln!(
            writer,
            "{uid},{event_type},{ticker:?},{direction:?},{state},{size:.4},{size_lev:.4},\
             {target:.4},{actual},{sl:.4},{sl_pct:.4},{tp:.4},{tp_pct:.4},\
             {rr:.4},{result_val:.4},{result_pct:.4},{agent},\
             {candle_ms},{exec_ms},{close_ms}",
            uid         = trade.get_uid(),
            event_type  = event_type,
            ticker      = trade.get_ticker(),
            direction   = trade.get_trade_direction(),
            state       = trade.get_trade_state().to_string(),
            size        = trade.get_trade_size_value(),
            size_lev    = trade.get_trade_size_with_leverage_value(),
            target      = trade.get_target_entry_price(),
            actual      = optional_f64(trade.get_actual_entry_price()),
            sl          = trade.get_stop_loss_value(),
            sl_pct      = trade.get_stop_loss_percentage(),
            tp          = trade.get_take_profit_value(),
            tp_pct      = trade.get_take_profit_percentage(),
            rr          = trade.get_risk_reward_ratio(),
            result_val  = trade.get_trade_result_value(),
            result_pct  = trade.get_trade_result_percentage(),
            agent       = trade.get_signal_agent_name(),
            candle_ms   = trade.get_time_of_candle_ms(),
            exec_ms     = optional_u64(trade.get_time_of_execution_ms()),
            close_ms    = optional_u64(trade.get_time_of_close_ms()),
        );

        Self::handle_write_result(result, "trade event");
        let _ = writer.flush();
    }

    /// Condensed trades row — identity, direction, size, result and how long the trade
    /// was open for in decimalised minutes. Only completed trades are recorded; open and
    /// pending trades are skipped.
    fn log_trade_event_condensed(&mut self, trade: &ValidatedTrade) {
        if !matches!(trade.get_trade_state(), TradeState::Closed | TradeState::Abandoned) {
            return;
        }
        let Some(writer) = self.trade_writer.as_mut() else { return };

        // Decimalised minutes between fill and close; zero if the trade never filled.
        let duration_minutes = match (trade.get_time_of_execution_ms(), trade.get_time_of_close_ms()) {
            (Some(exec_ms), Some(close_ms)) if close_ms >= exec_ms => {
                (close_ms - exec_ms) as f64 / 60_000.0
            }
            _ => 0.0,
        };

        let time_of_close_s = trade.get_time_of_close_ms().unwrap_or_default() / 1_000;

        let result = writeln!(
            writer,
            "{uid},{direction:?},{size:.4},{result_val:.4},{result_pct:.4},{duration:.4},{time_of_close_s:.?}",
            uid        = trade.get_uid(),
            direction  = trade.get_trade_direction(),
            size       = trade.get_trade_size_value(),
            result_val = trade.get_trade_result_value(),
            result_pct = trade.get_trade_result_percentage(),
            duration   = duration_minutes,
            time_of_close_s = time_of_close_s
        );

        Self::handle_write_result(result, "condensed trade event");
        let _ = writer.flush();
    }

    /// Log a snapshot of account state.
    pub fn log_account_update(&mut self, account: &AccountDataContext) {
        let Some(writer) = self.account_writer.as_mut() else { return };

        let result = writeln!(
            writer,
            "{ts},{total:.4},{available:.4},{deployed:.4},{lev:.4},{exposure:.4},{equity:.4},{upnl:.4},{margin:.4},{margin_level:.4}",
            ts           = account.get_timestamp_ms(),
            total        = account.get_capital_total_value(),
            available    = account.get_capital_available(),
            deployed     = account.get_capital_deployed(),
            lev          = account.get_current_leverage(),
            exposure     = account.get_full_notional_exposure(),
            equity       = account.get_equity(),
            upnl         = account.get_unrealised_pnl(),
            margin       = account.get_used_margin(),
            margin_level = account.get_margin_level(),
        );

        Self::handle_write_result(result, "account update");
        let _ = writer.flush();
    }

    /// Log a status update. Each key-value pair in both maps becomes its own row.
    pub fn log_status_update(&mut self, timestamp_ms: u64, update: &StatusUpdate) {
        let Some(writer) = self.status_writer.as_mut() else { return };

        let component = update.get_from().to_string();
        for (key, value) in update.get_string_map() {
            let result = writeln!(writer, "{timestamp_ms},{component},{key},{value}");
            Self::handle_write_result(result, "status update (string)");
        }
        for (key, value) in update.get_value_map() {
            let formatted = if value.fract() == 0.0 {
                format!("{}", *value as i64)
            } else {
                format!("{value:.4}")
            };
            let result = writeln!(writer, "{timestamp_ms},{component},{key},{formatted}");
            Self::handle_write_result(result, "status update (value)");
        }
        let _ = writer.flush();
    }

    // ---- Helpers --------------------------------------------------------------------------------

    /// Open a CSV at `path` in append mode, creating any missing parent directories and
    /// writing a header row if the file is new.
    fn open_csv(path: &str, header: &str) -> Result<File, std::io::Error> {
        // Create the parent directory if the path has one that doesn't exist yet.
        if let Some(parent) = std::path::Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }

        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;

        // Write header only when creating a new file so successive runs accumulate into one file.
        if file.metadata()?.len() == 0 {
            let mut writer = BufWriter::new(&file);
            writeln!(writer, "{header}")?;
            writer.flush()?;
        }

        Ok(file)
    }

    fn handle_write_result(result: std::io::Result<()>, context: &str) {
        if let Err(e) = result {
            log::warn!("CsvLogger: failed to write {context}: {e:?}");
        }
    }
}
