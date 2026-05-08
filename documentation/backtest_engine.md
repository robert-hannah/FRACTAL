# BacktestEngine

The historical-data driver of FRACTAL. Stands in for `MarketProxy` in
backtest mode — reads historical candles from CSV, replays them through the
pipeline, and runs a simulated `TradingDesk` that fills trades, tracks SL/TP
triggers, and reports account state back into the system.

From the rest of FRACTAL's perspective, BacktestEngine is indistinguishable
from a real exchange interface. The same `RawPriceMsg`, `AccountDataContextMsg`,
`TradeOverviewContextMsg`, and `ExecutedTradesUpdateMsg` flow as in production —
only the source is different.

---

## Inputs / Outputs

| Direction | Message                       | From / To                  |
|-----------|-------------------------------|----------------------------|
| In        | `ValidatedTradeMsg`           | MarketExposureManager      |
| Out       | `RawPriceBatchMsg`            | DataOrchestrator (initial warm-up burst) |
| Out       | `RawPriceMsg`                 | DataOrchestrator           |
| Out       | `AccountDataContextMsg`       | MarketExposureManager, MissionControl |
| Out       | `TradeOverviewContextMsg`     | MarketExposureManager, MissionControl |
| Out       | `ExecutedTradesUpdateMsg`     | MissionControl             |
| Out       | `StatusUpdateMsg`             | MissionControl             |

---

## Internal Flow

```
                  ┌──────────────┐
   CSV files ───► │   CSVReader  │  (own task; backfills then drips)
                  └──────┬───────┘
                         │ Price (via mpsc channel)
                         ▼
   ┌─────────────────────────────────────────────────────────┐
   │ Component main loop                                     │
   │                                                         │
   │   per tick:                                             │
   │     1. forward Price to DataOrchestrator                │
   │     2. desk.process_price_update(price, ticker)         │
   │           → AccountDataContext                          │
   │           → TradeOverviewContext                        │
   │           → ExecutedTradesUpdate                        │
   │     3. broadcast all three                              │
   │                                                         │
   │   on ValidatedTradeMsg:                                 │
   │     desk.accept_trade(trade)                            │
   └─────────────────────────────────────────────────────────┘
                         │
                         ▼
                  ┌──────────────┐
                  │  TradingDesk │
                  └──────────────┘
```

---

## Key Mechanisms

### `CSVReader`
Runs in its own Tokio task, fed by an mpsc channel back into the component's
main loop. Two phases:

- **Initial batch.** A `RawPriceBatchMsg` of warm-up candles is sent before the
  drip-feed begins, so DataOrchestrator can pre-populate its histories without
  having to wait `MAX_CANDLE_HISTORY` ticks of real-time playback.
- **Tick feed.** After warm-up, candles drip out one at a time at a configured
  cadence (or as fast as possible for offline runs).

### `TradingDesk`
The simulated exchange. Holds the account state and open positions. Three
responsibilities:

1. **Fill validated trades.** On `accept_trade()`, lock capital from the
   cash balance, mark the trade `Open`, stamp it with the candle timestamp.
   Trades are rejected if their size exceeds the available cash balance.
2. **Resolve SL/TP triggers.** On every price update, walk every open position
   and check against the candle's high/low. SL is checked before TP — the
   conservative assumption being that if a single candle covered both, the
   stop fired first. Closed trades go onto a `recently_closed` list which is
   drained on the next publish.
3. **Build context messages.** After each tick, produce the three outbound
   contexts the rest of the system needs: account state (cash, equity,
   margin, PnL), trade overview (counts and notional totals), and the
   executed-trades update (live PnL stamped on open trades, plus the closed
   list).

### Pending and Abandoned Trades
The desk has scaffolding for `pending_positions` and `recently_abandoned`
lists, exposed today only via `#[cfg(test)]` helpers. The intent is that in
future, trades sitting at a target entry price waiting for the market to
arrive (vs immediate-fill) will live in `pending_positions` and graduate to
`positions` when the price reaches them, or get abandoned if the price drifts
too far before that happens. The plumbing for these states is already in
place; the entry logic is not.

### PnL Calculation
Linear in price-change percentage:

```
pnl = trade_size_value * leverage * (exit - entry) / entry      (Long)
pnl = trade_size_value * leverage * (entry - exit) / entry      (Short)
```

This is computed at close (realised) and continuously on open positions
(unrealised, stamped onto the live trades inside `ExecutedTradesUpdate`).

---

## Notable Design Points

- **Drop-in for MarketProxy.** Every other component is wired to consume from
  *whatever* component is providing prices and account state. Swapping
  BacktestEngine for MarketProxy is a process-launch decision, not a code
  change.
- **Synchronous fills.** A `ValidatedTrade` becomes an open position
  immediately on receipt, filled at the proposed entry price. No slippage, no
  partial fills, no rejection by the exchange. Realistic-fill simulation is a
  future enhancement.
- **One ticker per desk instance.** The `active_ticker` is set in config and
  the desk's price updates are scoped to that ticker. Multi-ticker
  backtesting requires either multiple BacktestEngine instances or a
  multi-ticker desk variant — not yet implemented.
- **No persistence.** Open positions live in memory only. Process crash =
  state lost. Tracked under BUG-016 — relevant once the live proxy is wired
  up; for backtests, restarts are full reruns anyway.
