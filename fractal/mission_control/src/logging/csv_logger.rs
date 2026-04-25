// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};

// Package
use chrono::Local;
use fractal_common::messages::account_data_context::AccountDataContext;
use fractal_common::messages::status_update::StatusUpdate;
use fractal_common::messages::validated_trade::ValidatedTrade;
use fractal_common::traits::trade::Trade;

// ---- Headers ------------------------------------------------------------------------------------

const TRADE_HEADER: &str =
    "uid,event_type,ticker,direction,trade_state,size_value,size_with_leverage,\
     target_entry_price,actual_entry_price,stop_loss,stop_loss_pct,take_profit,take_profit_pct,\
     rr_ratio,result_value,result_pct,signal_agent,\
     time_of_candle_ms,time_of_execution_ms,time_of_close_ms";

const ACCOUNT_HEADER: &str =
    "timestamp_ms,capital_total,capital_available,capital_deployed,\
     leverage,notional_exposure,equity,unrealised_pnl,used_margin,margin_level";

const STATUS_HEADER: &str = "timestamp_ms,component_name,key,value";

// ---- CsvLogger ----------------------------------------------------------------------------------

pub struct CsvLogger {
    trade_writer:   BufWriter<File>,
    account_writer: BufWriter<File>,
    status_writer:  BufWriter<File>,
}

impl std::fmt::Debug for CsvLogger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CsvLogger").finish()
    }
}

impl CsvLogger {
    /// Create a timestamped run folder inside `base_dir` and open CSV files within it.
    /// Each call produces a unique directory: `{base_dir}/FRACTALRun_{YYYY-MM-DD_HH-MM-SS}/`.
    pub fn new(base_dir: &str) -> Result<Self, std::io::Error> {
        let timestamp = Local::now().format("%Y-%m-%d_%H-%M-%S");
        let run_dir   = format!("{base_dir}/FRACTALRun_{timestamp}");

        std::fs::create_dir_all(&run_dir)?;

        let trade_file   = Self::open_csv(&run_dir, "trades.csv",  TRADE_HEADER)?;
        let account_file = Self::open_csv(&run_dir, "account.csv", ACCOUNT_HEADER)?;
        let status_file  = Self::open_csv(&run_dir, "status.csv",  STATUS_HEADER)?;

        log::info!("CsvLogger: logging this run to {run_dir}/");

        Ok(Self {
            trade_writer:   BufWriter::new(trade_file),
            account_writer: BufWriter::new(account_file),
            status_writer:  BufWriter::new(status_file),
        })
    }

    /// Log a trade state-transition event. `event_type` should be the TradeState string
    /// of the new state (e.g. "OPEN", "CLOSED", "ABANDONED", "PENDING").
    pub fn log_trade_event(&mut self, trade: &ValidatedTrade, event_type: &str) {
        let optional_f32 = |v: Option<f32>| -> String {
            v.map(|x| format!("{x:.4}")).unwrap_or_default()
        };
        let optional_u64 = |v: Option<u64>| -> String {
            v.map(|x| x.to_string()).unwrap_or_default()
        };

        let result = writeln!(
            self.trade_writer,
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
            actual      = optional_f32(trade.get_actual_entry_price()),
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

        self.handle_write_result(result, "trade event");
        let _ = self.trade_writer.flush();
    }

    /// Log a snapshot of account state.
    pub fn log_account_update(&mut self, account: &AccountDataContext) {
        let result = writeln!(
            self.account_writer,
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

        self.handle_write_result(result, "account update");
        let _ = self.account_writer.flush();
    }

    /// Log a status update. Each key-value pair in both maps becomes its own row.
    pub fn log_status_update(&mut self, timestamp_ms: u64, update: &StatusUpdate) {
        let component = update.get_from().to_string();
        for (key, value) in update.get_string_map() {
            let result = writeln!(self.status_writer, "{timestamp_ms},{component},{key},{value}");
            self.handle_write_result(result, "status update (string)");
        }
        for (key, value) in update.get_value_map() {
            let formatted = if value.fract() == 0.0 {
                format!("{}", *value as i64)
            } else {
                format!("{value:.4}")
            };
            let result = writeln!(self.status_writer, "{timestamp_ms},{component},{key},{formatted}");
            self.handle_write_result(result, "status update (value)");
        }
        let _ = self.status_writer.flush();
    }

    // ---- Helpers --------------------------------------------------------------------------------

    /// Open a CSV at `log_dir/filename` in append mode, writing a header row if the file is new.
    fn open_csv(log_dir: &str, filename: &str, header: &str) -> Result<File, std::io::Error> {
        let path = format!("{log_dir}/{filename}");
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)?;

        // Write header only when creating a new file so successive runs accumulate into one file.
        if file.metadata()?.len() == 0 {
            let mut writer = BufWriter::new(&file);
            writeln!(writer, "{header}")?;
            writer.flush()?;
        }

        Ok(file)
    }

    fn handle_write_result(&self, result: std::io::Result<()>, context: &str) {
        if let Err(e) = result {
            log::warn!("CsvLogger: failed to write {context}: {e:?}");
        }
    }
}
