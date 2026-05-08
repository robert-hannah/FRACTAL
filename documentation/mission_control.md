# MissionControl

The observer of FRACTAL. MissionControl produces no trades and emits no
directives — it subscribes to (almost) every message type on the bus and turns
the firehose into something a human can watch and a future analyst can audit.

It runs the real-time PyGame visualiser, the CSV trade/event/status logger,
and the long-running `RuntimeMetrics` aggregator (PnL, win rate, best/worst
trade, etc.).

---

## Inputs / Outputs

| Direction | Message                       | From / To                  |
|-----------|-------------------------------|----------------------------|
| In        | `MarketDataContextMsg`        | DataOrchestrator           |
| In        | `AccountDataContextMsg`       | BacktestEngine / MarketProxy |
| In        | `TradeOverviewContextMsg`     | BacktestEngine / MarketProxy |
| In        | `ExecutedTradesUpdateMsg`     | BacktestEngine / MarketProxy |
| In        | `ValidatedTradeMsg`           | MarketExposureManager      |
| In        | `StatusUpdateMsg`             | every other component      |
| Out       | *(none — read-only)*          |                            |

---

## Internal Flow

```
   Inbound messages
        │
        ▼
   ┌────────────────┐
   │   Context       │   accumulator: MDC + ADC + TOC + TradeHistory + RuntimeMetrics
   └───┬─────────┬──┘
       │         │
       │         │   on every relevant message…
       │         │
       │         ├──► CsvLogger          (account / trade / status events to disk)
       │         │
       │         └──► RealTimeVisualiser  (PyGame, optional)
       │
       └──► RuntimeMetrics (driven by closed trades inside ExecutedTradesUpdate)
```

---

## Key Mechanisms

### `Context`
The accumulator. Unlike SignalEngine's or MEM's contexts (which are snapshots
overwritten each cycle), MissionControl's context **accumulates** — it
maintains a long-running view of the system: latest market data, latest
account data, full trade history, and aggregated runtime metrics. This is the
view fed to both the visualiser and (implicitly) anything else that needs the
"what's the system doing?" question answered.

### `TradeHistory`
Holds two parallel collections: `live_trades` (anything currently pending or
open) and `recently_closed_trades` (closed/abandoned, retained for the visualiser
and for operator review). Trades are upserted by UID — when a trade transitions
state (e.g. PENDING → OPEN → CLOSED) the same record is updated in place rather
than duplicated. Closed trades are pruned from oldest first when total count
exceeds `max_context_trades`.

### `RuntimeMetrics`
Cumulative trade statistics across the run. Driven by closed trades feeding in
through `process_closed_trade()`:

- `total_runtime_realised_pnl`
- `best_trade_pnl` / `worst_trade_pnl`
- `closed_trade_count`
- `won_trades` / `win_rate`

These are not persisted across restarts.

### `CsvLogger`
Three CSV streams when enabled in config:

- **Account events** — every `AccountDataContextMsg`, one row.
- **Trade events** — emitted on first sighting of a trade and on every state
  change (PENDING → OPEN → CLOSED). The state-change detection compares
  incoming trades against the live-trade map *before* the merge, so we capture
  the transition rather than the post-transition state only.
- **Status updates** — every component's per-cycle status snapshot.

CSV log directory is configurable; failure to initialise the logger downgrades
gracefully to logging disabled (a warning, not a crash).

### `RealTimeVisualiser`
PyGame-backed. Driven via PyO3, runs on its own thread, fed updates whenever
relevant context changes. Toggleable with `run_visualiser` in config — handy
for headless backtest runs. Mapping of Rust state → Python dicts/lists lives
in `visuals/mapping_functions.rs`; modify there if the visualiser needs new
data.

---

## Notable Design Points

- **Read-only by contract.** MissionControl never writes back to the bus. If
  it ever needs to (e.g. emergency shutdown on observed conditions), that
  becomes a deliberate architectural change — at the moment, the strict
  separation lets you treat MC as fully optional. The system runs identically
  with or without it.
- **The `ExecutedTradesUpdate` contract.** `recently_closed` trades arrive
  inside the update *exactly once* — BacktestEngine drains them after every
  publish. MissionControl must therefore process them on first sight;
  re-asking for them later doesn't work. RuntimeMetrics is updated *before*
  the merge into `TradeHistory` to preserve this ordering.
- **Visualiser is best-effort.** If it fails or the user closes the window,
  the rest of the system carries on. Same for the CSV logger.
- **Status updates are the universal heartbeat.** Every component sends a
  `StatusUpdate` on its main work cycle (price processed, trade validated,
  etc.). MC turns these into the per-component telemetry stream — useful for
  diagnosing where in the pipeline something is stuck without instrumenting
  each component individually.
