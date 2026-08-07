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
    cash_balance: f64,          // Liquid cash: starting capital ± realised P&L, minus locked capital
    leverage: f64,
    margin_rate: f64,
    margin_call_level: f64,
    #[allow(dead_code)]         // Stored for reproducible-run RNG seeding; not consumed yet
    random_seed: u64,
    positions: HashMap<String, ValidatedTrade>,
    pending_positions: HashMap<String, ValidatedTrade>,  // Received but not yet executed
    recently_closed: Vec<ValidatedTrade>,    // Emitted once on next publish, then cleared
    recently_abandoned: Vec<ValidatedTrade>, // Price strayed too far; emitted once then cleared
    latest_prices: HashMap<Ticker, f64>,
}

impl TradingDesk {
    pub fn new(
        starting_capital: f64,
        leverage: f64,
        margin_rate: f64,
        margin_call_level: f64,
        random_seed: u64
    ) -> Self {
        log::info!(
            "TradingDesk: Initialised | Capital: {:.2} | Leverage: {:.1}x | Margin rate: {:.1}% | Seed: {}",
            starting_capital, leverage, margin_rate * 100.0, random_seed
        );
        Self {
            cash_balance: starting_capital,
            leverage,
            margin_rate,
            margin_call_level,
            random_seed,
            positions: HashMap::new(),
            pending_positions: HashMap::new(),
            recently_closed: Vec::new(),
            recently_abandoned: Vec::new(),
            latest_prices: HashMap::new(),
        }
    }

    /// Accept a ValidatedTrade from MarketExposureManager.
    /// Fills immediately at target_entry_price and locks the capital.
    pub fn accept_trade(&mut self, mut trade: ValidatedTrade) {
        if !trade.get_is_valid() {
            return;
        }
        if trade.get_trade_direction() == TradeDirection::Hold {
            return;
        }

        let uid  = format!("{}", trade.get_uid());
        let size = trade.get_trade_size_value();

        if size > self.cash_balance {
            log::error!(
                "TradingDesk: Rejecting trade {}: size {:.2} exceeds cash balance {:.2}",
                uid, size, self.cash_balance
            );
            return;
        }

        trade.set_trade_state(TradeState::Open);
        trade.set_time_of_execution_ms(Some(trade.get_time_of_candle_ms()));
        trade.set_actual_entry_price(trade.get_target_entry_price());
        trade.set_trade_size_with_leverage_value(size * self.leverage);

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
        let triggered: Vec<(String, f64)> = self.positions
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

                trade.set_time_of_close_ms(Some(price.get_timestamp_ms()));
                trade.set_trade_state(TradeState::Closed);
                trade.set_trade_result_value(pnl);
                trade.set_trade_result_percentage(pnl_pct);
                trade.set_actual_exit_price(exit_price);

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
    fn resolve_trigger(trade: &ValidatedTrade, high: f64, low: f64) -> Option<f64> {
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

    fn calculate_pnl(trade: &ValidatedTrade, exit_price: f64, leverage: f64) -> f64 {
        let entry = trade.get_target_entry_price();
        let price_change_pct = match trade.get_trade_direction() {
            TradeDirection::Long  => (exit_price - entry) / entry,
            TradeDirection::Short => (entry - exit_price) / entry,
            TradeDirection::Hold  => 0.0,
        };
        trade.get_trade_size_value() * leverage * price_change_pct
    }

    fn unrealised_pnl(&self) -> f64 {
        self.positions.values()
            .filter_map(|trade| {
                self.latest_prices
                    .get(&trade.get_ticker())
                    .map(|&current| Self::calculate_pnl(trade, current, self.leverage))
            })
            .sum()
    }

    fn build_account_context(&self) -> AccountDataContext {
        let capital_deployed       = self.positions.values().map(|t| t.get_trade_size_value()).sum::<f64>();
        let unrealised_pnl         = self.unrealised_pnl();
        let capital_total_value    = self.cash_balance + capital_deployed;
        let full_notional_exposure = capital_deployed * self.leverage;
        let equity                 = capital_total_value + unrealised_pnl;
        let used_margin            = full_notional_exposure * self.margin_rate;
        let margin_level           = if used_margin > 0.0 { equity / used_margin } else { f64::MAX }; // No margin in use = maximally safe; INFINITY can't round-trip through serde_json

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
        let value_in_active: f64 = self.positions.values().map(|t| t.get_trade_size_value()).sum();

        let pending_count: u16 = self.pending_positions.len() as u16;
        let value_in_pending: f64 = self.pending_positions.values().map(|t| t.get_trade_size_value()).sum();

        TradeOverviewContext::new(
            value_in_active,
            long_count + short_count,
            value_in_pending,
            pending_count,
            long_count,
            short_count
        )
    }

    #[cfg(test)]
    pub fn cash_balance(&self) -> f64 { self.cash_balance }

    /// Scaffolding helper: stage a trade as pending (received, not yet executed).
    /// Only exists until real pending-entry logic is wired up.
    #[cfg(test)]
    pub fn stage_pending(&mut self, trade: ValidatedTrade) {
        self.pending_positions.insert(format!("{}", trade.get_uid()), trade);
    }

    /// Scaffolding helper: stage a trade as abandoned (price strayed before fill).
    /// Only exists until real abandonment logic is wired up.
    #[cfg(test)]
    pub fn stage_abandoned(&mut self, trade: ValidatedTrade) {
        self.recently_abandoned.push(trade);
    }

    /// Builds the ExecutedTradesUpdate.
    /// Live positions (open + pending) get included; open ones have unrealised P&L stamped in.
    /// Recently closed and recently abandoned trades are included once and then drained.
    fn build_executed_trades_update(&mut self) -> ExecutedTradesUpdate {
        // Open positions — stamp current unrealised P&L
        let mut live_trades: Vec<ValidatedTrade> = self.positions.values()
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

        // Pending positions are also "live" from MissionControl's perspective
        live_trades.extend(self.pending_positions.values().cloned());

        // Drain recently_closed and recently_abandoned — emitted once then cleared
        let mut recently_closed = std::mem::take(&mut self.recently_closed);
        recently_closed.extend(std::mem::take(&mut self.recently_abandoned));

        ExecutedTradesUpdate::new(live_trades, recently_closed)
    }
}

// -------------------------------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use fractal_common::enums::{
        ticker::Ticker,
        trade_direction::TradeDirection,
        trade_state::TradeState,
    };
    use fractal_common::messages::{
        proposed_trade::ProposedTrade,
        validated_trade::ValidatedTrade,
        price::Price,
    };

    fn make_desk() -> TradingDesk {
        // £1 000 starting capital, 10x leverage, 1% margin rate, 1.5 margin call level, seed 42
        TradingDesk::new(1_000.0, 10.0, 0.01, 1.5, 42)
    }

    /// Build a ValidatedTrade from scratch with explicit SL/TP bounds.
    fn make_trade(direction: TradeDirection, size: f64, entry: f64, sl: f64, tp: f64) -> ValidatedTrade {
        let mut proposed = ProposedTrade::new(0, Ticker::BTCUSD, direction, entry, "test_agent");
        proposed.set_trade_bounds(sl, tp);
        ValidatedTrade::new(true, size, size * 10.0, &proposed, TradeState::Pending, 0.0, 0.0)
    }

    fn make_price(open: f64, close: f64, high: f64, low: f64) -> Price {
        Price::new(0, open, close, high, low, 1_000.0, 100)
    }

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.01
    }

    // ----------------------------------------------------------
    // accept_trade
    // ----------------------------------------------------------

    #[test]
    fn accept_trade_locks_capital() {
        let mut desk = make_desk();
        let trade = make_trade(TradeDirection::Long, 100.0, 50_000.0, 49_000.0, 52_000.0);

        desk.accept_trade(trade);

        // Cash should be reduced by the trade size
        assert!(approx_eq(desk.cash_balance(), 900.0));
    }

    #[test]
    fn accept_invalid_trade_is_ignored() {
        let mut desk = make_desk();
        let mut proposed = ProposedTrade::new(0, Ticker::BTCUSD, TradeDirection::Long, 50_000.0, "agent");
        proposed.set_trade_bounds(49_000.0, 52_000.0);
        let invalid = ValidatedTrade::new(false, 100.0, 1_000.0, &proposed, TradeState::Pending, 0.0, 0.0);

        desk.accept_trade(invalid);

        assert!(approx_eq(desk.cash_balance(), 1_000.0));
    }

    #[test]
    fn accept_hold_direction_is_ignored() {
        let mut desk = make_desk();
        let trade = make_trade(TradeDirection::Hold, 100.0, 50_000.0, 0.0, 0.0);

        desk.accept_trade(trade);

        assert!(approx_eq(desk.cash_balance(), 1_000.0));
    }

    // ----------------------------------------------------------
    // process_price_update — long positions
    // ----------------------------------------------------------

    #[test]
    fn long_hits_take_profit() {
        let mut desk = make_desk();
        desk.accept_trade(make_trade(TradeDirection::Long, 100.0, 50_000.0, 49_000.0, 52_000.0));

        // High touches TP; low does not breach SL
        let price = make_price(50_500.0, 52_000.0, 53_000.0, 50_200.0);
        let (_, _, update) = desk.process_price_update(&price, Ticker::BTCUSD);

        // PnL = 100 * 10 * (52_000 - 50_000) / 50_000 = 40
        assert_eq!(update.get_recently_closed_trades().len(), 1);
        assert!(approx_eq(update.get_recently_closed_trades()[0].get_trade_result_value(), 40.0));
        assert!(approx_eq(desk.cash_balance(), 1_040.0));
        assert!(update.get_live_trades().is_empty());
    }

    #[test]
    fn long_hits_stop_loss() {
        let mut desk = make_desk();
        desk.accept_trade(make_trade(TradeDirection::Long, 100.0, 50_000.0, 49_000.0, 52_000.0));

        // Low breaches SL; high does not reach TP
        let price = make_price(50_000.0, 49_500.0, 50_500.0, 48_000.0);
        let (_, _, update) = desk.process_price_update(&price, Ticker::BTCUSD);

        // PnL = 100 * 10 * (49_000 - 50_000) / 50_000 = -20
        assert_eq!(update.get_recently_closed_trades().len(), 1);
        assert!(approx_eq(update.get_recently_closed_trades()[0].get_trade_result_value(), -20.0));
        assert!(approx_eq(desk.cash_balance(), 980.0));
    }

    // ----------------------------------------------------------
    // process_price_update — short positions
    // ----------------------------------------------------------

    #[test]
    fn short_hits_take_profit() {
        let mut desk = make_desk();
        // Short: SL above entry, TP below entry
        desk.accept_trade(make_trade(TradeDirection::Short, 100.0, 50_000.0, 51_000.0, 48_000.0));

        // Low drops to TP; high does not breach SL
        let price = make_price(50_000.0, 48_000.0, 50_500.0, 47_000.0);
        let (_, _, update) = desk.process_price_update(&price, Ticker::BTCUSD);

        // PnL = 100 * 10 * (50_000 - 48_000) / 50_000 = 40
        assert_eq!(update.get_recently_closed_trades().len(), 1);
        assert!(approx_eq(update.get_recently_closed_trades()[0].get_trade_result_value(), 40.0));
        assert!(approx_eq(desk.cash_balance(), 1_040.0));
    }

    #[test]
    fn short_hits_stop_loss() {
        let mut desk = make_desk();
        desk.accept_trade(make_trade(TradeDirection::Short, 100.0, 50_000.0, 51_000.0, 48_000.0));

        // High breaches SL; low does not reach TP
        let price = make_price(50_000.0, 51_500.0, 52_000.0, 49_500.0);
        let (_, _, update) = desk.process_price_update(&price, Ticker::BTCUSD);

        // PnL = 100 * 10 * (50_000 - 51_000) / 50_000 = -20
        assert_eq!(update.get_recently_closed_trades().len(), 1);
        assert!(approx_eq(update.get_recently_closed_trades()[0].get_trade_result_value(), -20.0));
        assert!(approx_eq(desk.cash_balance(), 980.0));
    }

    // ----------------------------------------------------------
    // SL prioritised over TP when both triggered on same candle
    // ----------------------------------------------------------

    #[test]
    fn stop_loss_checked_before_take_profit() {
        let mut desk = make_desk();
        // Long: SL = 49_000, TP = 52_000
        desk.accept_trade(make_trade(TradeDirection::Long, 100.0, 50_000.0, 49_000.0, 52_000.0));

        // Candle whose low breaches SL AND whose high exceeds TP — SL should win
        let price = make_price(50_000.0, 50_000.0, 53_000.0, 48_000.0);
        let (_, _, update) = desk.process_price_update(&price, Ticker::BTCUSD);

        let closed = &update.get_recently_closed_trades()[0];
        // If SL wins: PnL = -20. If TP had won: PnL = +40.
        assert!(approx_eq(closed.get_trade_result_value(), -20.0));
    }

    // ----------------------------------------------------------
    // recently_closed is drained after the first publish
    // ----------------------------------------------------------

    #[test]
    fn recently_closed_drained_after_publish() {
        let mut desk = make_desk();
        desk.accept_trade(make_trade(TradeDirection::Long, 100.0, 50_000.0, 49_000.0, 52_000.0));

        let close_candle = make_price(50_000.0, 52_000.0, 53_000.0, 50_000.0);
        let (_, _, first)  = desk.process_price_update(&close_candle, Ticker::BTCUSD);
        let neutral_candle = make_price(52_000.0, 52_000.0, 52_500.0, 51_500.0);
        let (_, _, second) = desk.process_price_update(&neutral_candle, Ticker::BTCUSD);

        assert_eq!(first.get_recently_closed_trades().len(),  1);
        assert_eq!(second.get_recently_closed_trades().len(), 0);
    }

    // ----------------------------------------------------------
    // Unrealised P&L is stamped on live trades
    // ----------------------------------------------------------

    #[test]
    fn unrealised_pnl_reflected_in_live_trade() {
        let mut desk = make_desk();
        desk.accept_trade(make_trade(TradeDirection::Long, 100.0, 50_000.0, 49_000.0, 55_000.0));

        // Price moves up but does not hit TP
        let price = make_price(50_000.0, 51_000.0, 51_500.0, 50_200.0);
        let (_, _, update) = desk.process_price_update(&price, Ticker::BTCUSD);

        // Unrealised PnL = 100 * 10 * (51_000 - 50_000) / 50_000 = 20
        assert_eq!(update.get_live_trades().len(), 1);
        assert!(approx_eq(update.get_live_trades()[0].get_trade_result_value(), 20.0));
        assert!(update.get_recently_closed_trades().is_empty());
    }

    // ----------------------------------------------------------
    // AccountDataContext reflects open position value
    // ----------------------------------------------------------

    #[test]
    fn account_context_reflects_open_position() {
        let mut desk = make_desk();
        desk.accept_trade(make_trade(TradeDirection::Long, 200.0, 50_000.0, 49_000.0, 55_000.0));

        let price = make_price(50_000.0, 50_000.0, 50_500.0, 49_500.0);
        let (account, _, _) = desk.process_price_update(&price, Ticker::BTCUSD);

        assert!(approx_eq(account.get_capital_deployed(), 200.0));
    }

    // ----------------------------------------------------------
    // Pending trades scaffolding
    // ----------------------------------------------------------

    #[test]
    fn pending_trade_appears_in_live_trades() {
        let mut desk = make_desk();
        let trade = make_trade(TradeDirection::Long, 100.0, 50_000.0, 49_000.0, 52_000.0);
        desk.stage_pending(trade);

        let price = make_price(50_000.0, 50_000.0, 50_500.0, 49_500.0);
        let (_, _, update) = desk.process_price_update(&price, Ticker::BTCUSD);

        assert_eq!(update.get_live_trades().len(), 1);
        assert_eq!(update.get_live_trades()[0].get_trade_state(), TradeState::Pending);
        assert!(update.get_recently_closed_trades().is_empty());
    }

    #[test]
    fn pending_trade_counted_in_trade_overview() {
        let mut desk = make_desk();
        let trade = make_trade(TradeDirection::Long, 150.0, 50_000.0, 49_000.0, 52_000.0);
        desk.stage_pending(trade);

        let price = make_price(50_000.0, 50_000.0, 50_500.0, 49_500.0);
        let (_, overview, _) = desk.process_price_update(&price, Ticker::BTCUSD);

        assert_eq!(overview.get_pending_trade_count(), 1);
        assert!(approx_eq(overview.get_value_in_pending_trades(), 150.0));
    }

    #[test]
    fn pending_does_not_lock_cash_balance() {
        let mut desk = make_desk();
        let trade = make_trade(TradeDirection::Long, 100.0, 50_000.0, 49_000.0, 52_000.0);
        desk.stage_pending(trade);

        // Cash should be unchanged — pending means not yet executed
        assert!(approx_eq(desk.cash_balance(), 1_000.0));
    }

    // ----------------------------------------------------------
    // Abandoned trades scaffolding
    // ----------------------------------------------------------

    #[test]
    fn abandoned_trade_appears_in_recently_closed() {
        let mut desk = make_desk();
        let mut trade = make_trade(TradeDirection::Long, 100.0, 50_000.0, 49_000.0, 52_000.0);
        trade.set_trade_state(TradeState::Abandoned);
        desk.stage_abandoned(trade);

        let price = make_price(50_000.0, 50_000.0, 50_500.0, 49_500.0);
        let (_, _, update) = desk.process_price_update(&price, Ticker::BTCUSD);

        assert_eq!(update.get_recently_closed_trades().len(), 1);
        assert_eq!(update.get_recently_closed_trades()[0].get_trade_state(), TradeState::Abandoned);
        assert!(update.get_live_trades().is_empty());
    }

    #[test]
    fn abandoned_trade_drained_after_first_publish() {
        let mut desk = make_desk();
        let mut trade = make_trade(TradeDirection::Long, 100.0, 50_000.0, 49_000.0, 52_000.0);
        trade.set_trade_state(TradeState::Abandoned);
        desk.stage_abandoned(trade);

        let price = make_price(50_000.0, 50_000.0, 50_500.0, 49_500.0);
        let (_, _, first)  = desk.process_price_update(&price, Ticker::BTCUSD);
        let (_, _, second) = desk.process_price_update(&price, Ticker::BTCUSD);

        assert_eq!(first.get_recently_closed_trades().len(),  1);
        assert_eq!(second.get_recently_closed_trades().len(), 0);
    }

    #[test]
    fn abandoned_and_closed_appear_together_in_recently_closed() {
        let mut desk = make_desk();

        // One open trade that will close via TP
        desk.accept_trade(make_trade(TradeDirection::Long, 100.0, 50_000.0, 49_000.0, 52_000.0));

        // One abandoned trade staged alongside it
        let mut abandoned = make_trade(TradeDirection::Short, 50.0, 50_000.0, 51_000.0, 48_000.0);
        abandoned.set_trade_state(TradeState::Abandoned);
        desk.stage_abandoned(abandoned);

        // Candle that hits TP on the open trade
        let price = make_price(50_000.0, 52_000.0, 53_000.0, 50_200.0);
        let (_, _, update) = desk.process_price_update(&price, Ticker::BTCUSD);

        assert_eq!(update.get_recently_closed_trades().len(), 2);
    }
}
