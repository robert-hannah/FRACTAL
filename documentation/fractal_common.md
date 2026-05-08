# fractal_common

The shared library that defines FRACTAL's vocabulary. Every component depends
on it. Nothing depends on a component.

`fractal_common` doesn't *do* anything at runtime — it's pure type definitions,
traits, and small utilities. Its job is to make sure two components,
serialised across the wire, agree on what a `Price` is, what a `ValidatedTrade`
looks like, and how to talk about timescales.

If a change here breaks compilation everywhere, that's the library doing its
job.

---

## Layout

```
fractal_common/
  src/
    enums/        Domain enumerations
    messages/     The wire types — every ContainerMessage variant lives here
    structs/      Small shared structs (UID, etc.)
    traits/       Cross-component traits
    utilities/    Time, UID generation, boilerplate
    lib.rs        SERIES_LENGTH constant + module exports
```

---

## The ContainerMessage Enum

The single top-level message type that flows over Hyperion. Every message is
one variant of this enum:

```
ContainerDirectiveMsg     ─── Hyperion control: shutdown, retry, etc.
ComponentDirectiveMsg     ─── Component control: SetToActive / Dormant / WriteToFile
RawPriceMsg               ─── Single tick: BacktestEngine/MarketProxy → DataOrchestrator
RawPriceBatchMsg          ─── Warm-up burst (BacktestEngine only, on startup)
MarketDataContextMsg      ─── DataOrchestrator → SignalEngine, MEM, MissionControl
ProposedTradeMsg          ─── SignalEngine → MEM
ValidatedTradeMsg         ─── MEM → MissionControl, BacktestEngine/MarketProxy
AccountDataContextMsg     ─── BacktestEngine/MarketProxy → MEM, MissionControl
TradeOverviewContextMsg   ─── BacktestEngine/MarketProxy → MEM, MissionControl
ExecutedTradesUpdateMsg   ─── BacktestEngine/MarketProxy → MissionControl
StatusUpdateMsg           ─── any component → MissionControl
```

Adding a new message type means adding a variant here and a struct in
`messages/`. Components that don't handle the variant fall through their
`_ => log unmapped` arm cleanly.

---

## Key Domain Types

### `Price`
The atomic unit of market data. Holds OHLC values, volume, trade count,
timestamp, and an `is_valid` flag. The flag is stamped by DataOrchestrator's
`PriceValidator` and travels with the price for the rest of its lifetime.

### `PriceSeries`
A stack-allocated `[Price; SERIES_LENGTH]` (32 candles). Fixed size matters
here — keeps the wire message small and avoids any heap allocation in the hot
path.

### `PriceSeriesRegistry`
`HashMap<Timescale, PriceSeries>` plus metadata. One per ticker, sent inside
`MarketDataContext`.

### `FeatureSet` / `FeatureSetRegistry`
The indicator counterpart. `FeatureSet` is a nested map:
`feature name → element name → [f64; 32]`. Generic by design — any indicator
that fits the `Feature` trait in DataOrchestrator can publish through it
without changing the wire format.

### `MarketDataContext`
The bundled output of DataOrchestrator: timestamp + price registry + feature
registry. The single object every downstream consumer needs to make a
decision based on market state.

### `ProposedTrade` → `ValidatedTrade`
The trade lifecycle's two stages. `ProposedTrade` is what SignalEngine emits
(direction, target entry, stop loss, take profit, RR ratio). `ValidatedTrade`
is what MEM emits — same data plus is-valid, trade size, leverage size,
validation timestamp, trade state (`Pending` / `Open` / `Closed` /
`Abandoned`), and result fields (filled in over the trade's lifetime).

Both implement the `Trade` trait, so most consumers can be generic over
which stage they're holding.

### `AccountDataContext` / `TradeOverviewContext`
The "where do we stand?" pair. Account context covers cash, equity, margin,
unrealised PnL. Trade overview covers active/pending counts and totals.
Together they let MEM size new trades and MissionControl track exposure.

### `ExecutedTradesUpdate`
Sent by the trading desk on every tick. Two lists:
- `live_trades` — currently pending/open, with unrealised PnL stamped on
- `recently_closed` — closed or abandoned this tick (drained after broadcast)

The drain-after-broadcast contract means MissionControl must process closed
trades on first sight; they won't show up again.

---

## Enums Worth Knowing

| Enum             | Values                                            |
|------------------|---------------------------------------------------|
| `Ticker`         | BTCUSD, ETHUSD, LTCUSD, XRPUSD                    |
| `Timescale`      | M1, M5, M15, M30, H1, H4 (with seconds-per accessor) |
| `TradeDirection` | Hold, Long, Short                                 |
| `TradeState`     | Pending, Open, Closed, Abandoned                  |
| `OHLC`           | Open, Close, High, Low, Volume (used as `Price.get()` key) |
| `FeatureType`    | SMA, EMA, MACD, RSI                               |
| `ComponentName`  | The full set — used in `StatusUpdate.from`        |

---

## The `Trade` Trait
A common read-only interface over both `ProposedTrade` and `ValidatedTrade`:

```rust
trait Trade {
    fn get_uid(&self) -> UID;
    fn get_ticker(&self) -> Ticker;
    fn get_trade_direction(&self) -> TradeDirection;
    fn get_target_entry_price(&self) -> f64;
    fn get_stop_loss_value(&self) -> f64;
    fn get_take_profit_value(&self) -> f64;
    // ...
}
```

Anywhere code wants to read a trade without caring whether it's been validated
yet (logging, display, common pre-checks), it takes `&dyn Trade`.

---

## Constants

| Constant            | Value | Where used                                     |
|---------------------|-------|------------------------------------------------|
| `SERIES_LENGTH`     | 32    | `PriceSeries` length, `FeatureSet` array size  |
| `MAX_CANDLE_HISTORY`| 250   | DataOrchestrator's per-timescale buffer        |

`SERIES_LENGTH` lives in `lib.rs` and is the canonical source. `MAX_CANDLE_HISTORY`
lives in DataOrchestrator's `component.rs` since only it cares about it.

---

## Notable Design Points

- **All monetary and price values are `f64`.** The codebase migrated from f32
  in early 2026 for consistency and to eliminate cumulative-rounding error in
  long-running PnL bookkeeping. There are no `f32`s anywhere by design.
- **Wire types are serde-derived.** Every message type derives
  `Serialize`/`Deserialize`. JSON is the on-the-wire format via
  `hyperion-framework`. Note: `f64::INFINITY` does not round-trip through JSON
  (it serialises as `null`); use `f64::MAX` for "max safe" sentinels.
- **No business logic.** This crate intentionally has zero behaviour beyond
  trivial constructors, getters, and the `set_trade_bounds` arithmetic on
  `ProposedTrade`. Anything component-specific belongs in that component.
- **`UID` is structured, not opaque.** The format is `"BTCUSD-L-0001"` —
  ticker, direction initial, monotonic counter. Currently process-local; see
  BUG-017 for the cross-restart uniqueness problem.
