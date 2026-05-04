# FRACTAL

**Framework for Real-time Autonomous Crypto Trading and Adaptive Learning**

Currently, there are no live algorithms or smart trading logic in place — this is the framework/infrastructure.
No live exchange connections are wired up yet; backtesting uses historical CSV data.

---

## Repository Layout

```
/home/rob/Desktop/Projects/FRACTAL/ACT3/
  fractal/                            <- Rust workspace root
    Cargo.toml                        <- Workspace manifest (edition 2024)
    backtest_engine/
    data_orchestrator/
    fractal_common/                   <- Shared types/traits library
    market_exposure_manager/
    market_proxy/
    mission_control/
    signal_engine/
  build_run_all_linux_backtest.sh     <- Builds all crates, launches each in a terminal window (backtest mode)
  build_run_all_linux_production.sh
  build_run_all_mac_os.sh
  FRACTAL Introduction.md             <- This file
```

---

## Components

### MarketProxy
**Crate:** `market_proxy`  
**Role:** Exchange interface. Executes validated trades, receives live price data and account data.
Currently minimal — placeholder for future exchange (e.g. Kraken) integration.  
**Key files:** `src/main.rs`, `src/component.rs`, `src/config.rs`

---

### DataOrchestrator
**Crate:** `data_orchestrator`  
**Role:** Data processing pipeline. Receives raw prices, validates them, maintains price history
(up to 250 candles per timescale), computes technical indicators (SMA, EMA, MACD, RSI),
and publishes `MarketDataContextMsg` downstream.  
**Key files:** `src/component.rs`, `src/data_processing/`, `src/features/`  
**Config:** `config/configuration.xml` (active tickers, timescales, feature parameters, validation thresholds)

| Setting | Value |
|---|---|
| Active tickers | BTCUSD, ETHUSD, LTCUSD, XRPUSD |
| Timescales | M1, M5, M15, M30, H1, H4 |
| Max candle history | 250 candles per timescale |
| Series sent downstream | 32 candles (`SERIES_LENGTH` constant) |

---

### SignalEngine *(called SignalGenerator in design docs)*
**Crate:** `signal_engine`  
**Role:** Runs `TradeAgent`s in parallel (Rayon `par_iter`) against `MarketDataContext` to produce `ProposedTrade`s
with entry price, stop loss, take profit, and risk/reward ratio.  
**Key files:** `src/component.rs`, `src/trade_agent_management/`, `src/structs/`  
**Trade agents:** `MockAgentOne`, `MockAgentTwo` (placeholder agents, real strategies to be added)  
**Trait:** `TradeAgent { run_agent(&context) -> Option<ProposedTrade> }`  
**Output:** `ProposedTradeMsg`

---

### MarketExposureManager
**Crate:** `market_exposure_manager`  
**Role:** Takes a `ProposedTrade` and runs it through two councils:
1. `TradeValidationCouncil` — votes approve/reject on the trade
2. `TradeSizingCouncil` — votes on position size / capital allocation

Uses a Council pattern: each council has members that each cast a `CouncilMemberVote`;
`VoteMediator` aggregates into `CouncilConsensus` (`votes_for` vs `votes_against`).  
**Key files:** `src/component.rs`, `src/trade_validation_council/`, `src/trade_sizing_council/`  
**Council members:** `MockMemberOne`, `MockMemberTwo` (placeholder, real logic to be added)  
**Trait:** `CouncilMember { request_vote(&context, &proposed_trade) -> CouncilMemberVote }`  
**Context holds:** `MarketDataContext` + `AccountDataContext` + `TradeOverviewContext`  
**Output:** `ValidatedTradeMsg`

---

### MissionControl
**Crate:** `mission_control`  
**Role:** System overseer — receives all message types, tracks runtime metrics, runs the PyGame visualiser.  
**Key files:** `src/component.rs`, `src/structs/runtime_metrics.rs`, `src/visuals/real_time_visualiser.rs`  
**Visualiser:** Python/PyGame via PyO3 (can be toggled on/off with `run_visualiser` flag in config)

**Runtime metrics tracked:**
- `total_runtime_realised_pnl`
- `best_trade_pnl` / `worst_trade_pnl`
- `closed_trade_count`
- `won_trades` / `win_rate`

---

### BacktestEngine
**Crate:** `backtest_engine`  
**Role:** Replaces `MarketProxy` in backtest mode. Reads historical price CSVs and feeds synthetic
`RawPriceMsg`, `AccountDataContextMsg`, and `TradeOverviewContextMsg` into the pipeline.  
**Key files:** `src/component.rs`, `src/interfaces/csv_reader.rs`

---

## Shared Library: fractal_common

**Crate:** `fractal_common` (v0.2.0) — all components depend on this.

### Enums

| Enum | Values |
|---|---|
| `ComponentName` | BacktestEngine, DataOrchestrator, SignalEngine, MarketExposureManager, MissionControl, MarketProxy |
| `Ticker` | BTCUSD, ETHUSD, LTCUSD, XRPUSD |
| `Timescale` | M1(60s), M5(300s), M15(900s), M30(1800s), H1(3600s), H4(14400s) |
| `TradeDirection` | Hold, Long, Short |
| `TradeState` | Pending, Open, Closed, Abandoned |
| `FeatureType` | SMA, EMA, MACD, RSI |
| `OHLC` | Open, Close, High, Low, Volume |

### ContainerMessage *(top-level message enum over the wire)*

```
ContainerDirectiveMsg(ContainerDirective)   <- Shutdown, SystemShutdown, RetryAllConnections
ComponentDirectiveMsg(ComponentDirective)   <- SetToActive, SetToDormant, WriteToFile
RawPriceMsg(Price)
RawPriceBatchMsg(Vec<Price>)
MarketDataContextMsg(MarketDataContext)
ProposedTradeMsg(ProposedTrade)
ValidatedTradeMsg(ValidatedTrade)
AccountDataContextMsg(AccountDataContext)
TradeOverviewContextMsg(TradeOverviewContext)
StatusUpdateMsg(StatusUpdate)
```

### Key Structs

**`Price`**  
Fields: `timestamp_ms`, `open`, `close`, `high`, `low`, `volume`, `trades`, `is_valid`  
Methods: `get(OHLC)`, `set(OHLC)`, `round_down_timestamp()`

**`PriceSeries`** *(array of exactly `SERIES_LENGTH=32` Price objects, stack-allocated)*  
Fields: `prices: [Price; 32]`, `timescale`, `newest_timestamp_ms`, `oldest_timestamp_ms`

**`PriceSeriesRegistry`**  
Fields: `HashMap<Timescale, PriceSeries>`, `is_valid`, `timestamp_ms`  
*(one registry per ticker; sent inside `MarketDataContext`)*

**`FeatureSet`**  
Fields: `HashMap<FeatureName, HashMap<ElementName, [f32; 32]>>`  
e.g. `"MACD"` → `{"macd_line": [...], "signal_line": [...], "histogram": [...]}`

**`FeatureSetRegistry`**  
Fields: `HashMap<Timescale, FeatureSet>`

**`MarketDataContext`**  
Fields: `timestamp_ms`, `price_series_registry: PriceSeriesRegistry`, `feature_set_registry: FeatureSetRegistry`  
Broadcast to: SignalEngine, MarketExposureManager, MissionControl

**`ProposedTrade`**  
Fields: `uid (UID)`, `time_of_candle_ms`, `time_of_signal_ms`, `ticker`, `trade_direction`,
`target_entry_price`, `stop_loss_value`, `stop_loss_percentage`,
`take_profit_value`, `take_profit_percentage`, `risk_reward_ratio`, `signal_agent_name`

**`ValidatedTrade`** *(extends ProposedTrade)*  
Adds: `is_valid`, `trade_size_value`, `trade_size_with_leverage_value`,
`time_of_validation_ms`, `trade_state`, `trade_result_value`, `trade_result_percentage`

**`AccountDataContext`**  
Fields: `total_account_value`, `account_value_available`, `capital_deployed`, `current_leverage`,
`full_notional_exposure`, `equity`, `margin_rate`, `unrealised_pnl`, `used_margin`,
`margin_level`, `margin_call_level`

**`TradeOverviewContext`**  
Fields: `value_in_active_trades`, `active_trade_count`,
`value_in_pending_trades`, `pending_trade_count`,
`long_trades_active_or_pending_count`, `short_trades_active_or_pending_count`

**`UID`** *(trade unique identifier)*  
Format: `"BTCUSD-L-0001"` (ticker - direction initial - counter)

### Traits

**`Trade`** *(common interface for `ProposedTrade` and `ValidatedTrade`)*  
`get_uid()`, `get_ticker()`, `get_trade_direction()`, `get_target_entry_price()`,
`get_stop_loss_value()`, `get_take_profit_value()`, `get_risk_reward_ratio()`,
`get_signal_agent_name()`, `get_time_of_candle_ms()`

### Constants

| Constant | Value | Description |
|---|---|---|
| `SERIES_LENGTH` | 32 | Candles per `PriceSeries` sent downstream |
| `MAX_CANDLE_HISTORY` | 250 | Candles kept in DataOrchestrator history per timescale |

---

## Message Flow (Data Pipeline)

```
BacktestEngine (or MarketProxy in production)
    |
    | RawPriceMsg / RawPriceBatchMsg
    v
DataOrchestrator  (validates, builds history, computes features)
    |
    | MarketDataContextMsg
    v
  +-----------------------+
  |                       |
  v                       v
SignalEngine         MissionControl  (also receives all other message types)
  |
  | ProposedTradeMsg
  v
MarketExposureManager
  |
  | ValidatedTradeMsg
  v
MarketProxy  (executes trade on exchange - future)
  |
  | AccountDataContextMsg + TradeOverviewContextMsg
  v
MissionControl / MarketExposureManager  (for context updates)
```

---

## Networking

**Transport:** Hyperion framework (custom async TCP messaging layer) + Tokio MPSC channels internally.  
Each component runs as a separate OS process.  
Network addresses defined in each component's `config/network_topology.xml`.

| Component | Address |
|---|---|
| MissionControl | 127.0.0.1:50500 |
| MarketProxy | 127.0.0.1:50501 |
| DataOrchestrator | 127.0.0.1:50502 |
| SignalEngine | 127.0.0.1:50503 |
| MarketExposureManager | 127.0.0.1:50504 |

---

## Build & Run

All components built with: `cargo build --release -p <crate_name>`  
Backtest launch script compiles all packages and opens each in a separate terminal window.  
**Requires:** cargo, Python (for PyO3/visualiser), wmctrl (Linux window management).

**Component directive states:**

| Directive | Behaviour |
|---|---|
| `SetToActive` | Component processes incoming messages |
| `SetToDormant` | Component ignores messages |
| `WriteToFile` | Component writes current state to disk |

---

## Concurrency Model

| Layer | Mechanism |
|---|---|
| Each component | Single Tokio async runtime |
| SignalEngine agents | Rayon `par_iter` (parallel across `TradeAgent`s) |
| MarketExposureManager council votes | Rayon `par_iter` (parallel across `CouncilMember`s) |
| Context structs | Passed as immutable borrows → safe concurrent read access |
| All messages | `serde` Serialize/Deserialize (JSON optional for registry logging) |

---

## Current State *(as of 2026-03-28)*

- Full framework scaffolding complete
- All 5 components + BacktestEngine build and communicate
- MissionControl PyGame visualiser working (primitive)
- No real trading algorithms implemented (all agents/council members are Mocks)
- No live exchange connection (MarketProxy is a stub)
- BacktestEngine reads CSV historical data for testing
- RuntimeMetrics tracking in MissionControl in progress
