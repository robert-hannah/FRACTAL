// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;

// Package
use fractal_common::enums::{
    ohlc::OHLC,
    ticker::Ticker,
    trade_direction::TradeDirection,
    trade_state::TradeState
};
use fractal_common::messages::{
    account_data_context::AccountDataContext,
    executed_trades_update::ExecutedTradesUpdate,
    price::Price,
    trade_overview_context::TradeOverviewContext,
    validated_trade::ValidatedTrade
};
use fractal_common::traits::trade::Trade;


#[derive(Debug)]
pub struct TradingDesk {
    cash_balance: f32,          // Liquid cash: starting capital ± realised P&L, minus locked capital
    leverage: f32,
    margin_rate: f32,
    margin_call_level: f32,
    positions: HashMap<String, ValidatedTrade>,
    recently_closed: Vec<ValidatedTrade>,   // Emitted once on next publish, then cleared
    latest_prices: HashMap<Ticker, f32>,
}

impl TradingDesk {
    pub fn new(
        starting_capital: f32,
        leverage: f32,
        margin_rate: f32,
        margin_call_level: f32
    ) -> Self {
        log::info!(
            "TradingDesk: Initialised | Capital: {:.2} | Leverage: {:.1}x | Margin rate: {:.1}%",
            starting_capital, leverage, margin_rate * 100.0
        );
        Self {
            cash_balance: starting_capital,
            leverage,
            margin_rate,
            margin_call_level,
            positions: HashMap::new(),
            recently_closed: Vec::new(),
            latest_prices: HashMap::new(),
        }
    }

    /// Accept a ValidatedTrade from MarketExposureManager.
    /// Fills immediately at target_entry_price and locks the capital.
    pub fn accept_trade(&mut self, trade: ValidatedTrade) {
        if !trade.get_is_valid() {
            return;
        }
        if trade.get_trade_direction() == TradeDirection::Hold {
            return;
        }

        let uid  = format!("{}", trade.get_uid());
        let size = trade.get_trade_size_value();

        self.cash_balance -= size;

        log::info!(
            "TradingDesk: Filled {} | {:?} {:?} @ {:.2} | SL: {:.2} | TP: {:.2} | Size: {:.2} | Cash: {:.2}",
            uid, trade.get_ticker(), trade.get_trade_direction(),
            trade.get_target_entry_price(), trade.get_stop_loss_value(), trade.get_take_profit_value(),
            size, self.cash_balance
        );

        self.positions.insert(uid, trade);
    }

    /// Called on every price update. Checks SL/TP for positions on this ticker,
    /// closes triggered positions, and returns fresh account context, trade overview,
    /// and ExecutedTradesUpdate with live P&L for all positions.
    pub fn process_price_update(
        &mut self,
        price: &Price,
        ticker: Ticker
    ) -> (AccountDataContext, TradeOverviewContext, ExecutedTradesUpdate) {
        let high  = price.get(OHLC::High);
        let low   = price.get(OHLC::Low);
        let close = price.get(OHLC::Close);

        self.latest_prices.insert(ticker, close);

        // Collect positions that hit SL or TP this candle
        let triggered: Vec<(String, f32)> = self.positions
            .iter()
            .filter(|(_, trade)| trade.get_ticker() == ticker)
            .filter_map(|(uid, trade)| {
                Self::resolve_trigger(trade, high, low).map(|exit| (uid.clone(), exit))
            })
            .collect();

        // Close triggered positions and stage them for the one-time closed broadcast
        for (uid, exit_price) in triggered {
            if let Some(mut trade) = self.positions.remove(&uid) {
                let pnl     = Self::calculate_pnl(&trade, exit_price, self.leverage);
                let pnl_pct = pnl / (trade.get_trade_size_value() * self.leverage) * 100.0;

                self.cash_balance += trade.get_trade_size_value() + pnl;

                trade.set_trade_state(TradeState::Closed);
                trade.set_trade_result_value(pnl);
                trade.set_trade_result_percentage(pnl_pct);

                log::info!(
                    "TradingDesk: Closed {} | Exit: {:.2} | P&L: {:+.2} ({:+.2}%) | Cash: {:.2}",
                    uid, exit_price, pnl, pnl_pct, self.cash_balance
                );

                self.recently_closed.push(trade);
            }
        }

        (
            self.build_account_context(),
            self.build_trade_overview_context(),
            self.build_executed_trades_update(),
        )
    }

    // SL checked before TP (conservative — worst-case fill assumed first).
    fn resolve_trigger(trade: &ValidatedTrade, high: f32, low: f32) -> Option<f32> {
        match trade.get_trade_direction() {
            TradeDirection::Long => {
                if low  <= trade.get_stop_loss_value()   { Some(trade.get_stop_loss_value()) }
                else if high >= trade.get_take_profit_value() { Some(trade.get_take_profit_value()) }
                else { None }
            }
            TradeDirection::Short => {
                if high >= trade.get_stop_loss_value()   { Some(trade.get_stop_loss_value()) }
                else if low  <= trade.get_take_profit_value() { Some(trade.get_take_profit_value()) }
                else { None }
            }
            TradeDirection::Hold => None,
        }
    }

    fn calculate_pnl(trade: &ValidatedTrade, exit_price: f32, leverage: f32) -> f32 {
        let entry = trade.get_target_entry_price();
        let price_change_pct = match trade.get_trade_direction() {
            TradeDirection::Long  => (exit_price - entry) / entry,
            TradeDirection::Short => (entry - exit_price) / entry,
            TradeDirection::Hold  => 0.0,
        };
        trade.get_trade_size_value() * leverage * price_change_pct
    }

    fn unrealised_pnl(&self) -> f32 {
        self.positions.values()
            .filter_map(|trade| {
                self.latest_prices
                    .get(&trade.get_ticker())
                    .map(|&current| Self::calculate_pnl(trade, current, self.leverage))
            })
            .sum()
    }

    fn build_account_context(&self) -> AccountDataContext {
        let capital_deployed       = self.positions.values().map(|t| t.get_trade_size_value()).sum::<f32>();
        let unrealised_pnl         = self.unrealised_pnl();
        let capital_total_value    = self.cash_balance + capital_deployed;
        let full_notional_exposure = capital_deployed * self.leverage;
        let equity                 = capital_total_value + unrealised_pnl;
        let used_margin            = full_notional_exposure * self.margin_rate;
        let margin_level           = if used_margin > 0.0 { equity / used_margin } else { 0.0 };

        AccountDataContext::new(
            capital_total_value,
            capital_deployed,
            self.leverage,
            full_notional_exposure,
            equity,
            self.margin_rate,
            unrealised_pnl,
            used_margin,
            margin_level,
            self.margin_call_level,
        )
    }

    fn build_trade_overview_context(&self) -> TradeOverviewContext {
        let long_count  = self.positions.values()
            .filter(|t| t.get_trade_direction() == TradeDirection::Long).count() as u16;
        let short_count = self.positions.values()
            .filter(|t| t.get_trade_direction() == TradeDirection::Short).count() as u16;
        let value_in_active: f32 = self.positions.values().map(|t| t.get_trade_size_value()).sum();

        TradeOverviewContext::new(
            value_in_active,
            long_count + short_count,
            0.0,
            0,
            long_count,
            short_count
        )
    }

    /// Builds the ExecutedTradesUpdate.
    /// Live positions get their current unrealised P&L stamped in.
    /// Recently closed trades are included once and then drained.
    fn build_executed_trades_update(&mut self) -> ExecutedTradesUpdate {
        let live_trades: Vec<ValidatedTrade> = self.positions.values()
            .map(|trade| {
                let mut t = trade.clone();
                if let Some(&current_price) = self.latest_prices.get(&trade.get_ticker()) {
                    let pnl     = Self::calculate_pnl(trade, current_price, self.leverage);
                    let pnl_pct = pnl / (trade.get_trade_size_value() * self.leverage) * 100.0;
                    t.set_trade_result_value(pnl);
                    t.set_trade_result_percentage(pnl_pct);
                }
                t
            })
            .collect();

        // Drain recently_closed — these will not appear in the next publish
        let recently_closed = std::mem::take(&mut self.recently_closed);

        ExecutedTradesUpdate::new(live_trades, recently_closed)
    }
}
