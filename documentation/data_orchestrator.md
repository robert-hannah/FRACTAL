# DataOrchestrator

The data processing pipeline of FRACTAL. Receives raw price ticks from the upstream
exchange interface (`MarketProxy` or `BacktestEngine`), validates them, maintains
multi-timescale price history, computes technical indicators, and publishes a single
`MarketDataContext` snapshot downstream every cycle.

This is the only component that touches *raw* market data. Everything downstream sees
clean, bounded, validated, multi-timescale views of the market.

---

## Inputs / Outputs

| Direction | Message            | From / To                                |
|-----------|--------------------|------------------------------------------|
| In        | `RawPriceMsg`      | MarketProxy / BacktestEngine             |
| In        | `RawPriceBatchMsg` | BacktestEngine (initial history burst)   |
| Out       | `MarketDataContextMsg` | SignalEngine, MarketExposureManager, MissionControl |
| Out       | `StatusUpdateMsg`  | MissionControl                           |

---

## Internal Flow

```
            RawPriceMsg
                │
                ▼
         ┌────────────────┐
         │ PriceValidator │   (NaN / negative / zero / OHLC geometry / outliers / continuity)
         └──────┬─────────┘
                │  is_valid flag stamped on Price
                ▼
        ┌────────────────────────────────┐
        │ PriceHistory   × N timescales  │   (M1, M5, M15, M30, H1, H4)
        │  • appends new candle          │
        │  • trims to MAX_CANDLE_HISTORY │
        │  • exposes is_valid_history()  │
        └──────────┬─────────────────────┘
                   │
        all histories valid?
                   │
                   ▼
   ┌────────────────────────────┐    ┌──────────────────────────────┐
   │ PriceRegistryProvider      │    │ FeatureRegistryProvider      │
   │  → PriceSeriesRegistry     │    │  runs Feature trait impls    │
   │  (last SERIES_LENGTH=32    │    │  (SMA, EMA, MACD, RSI...)    │
   │   candles per timescale)   │    │  → FeatureSetRegistry        │
   └────────────┬───────────────┘    └────────────┬─────────────────┘
                │                                 │
                └────────────┬────────────────────┘
                             ▼
                    MarketDataContext
                             │
                             ▼
                  Broadcast downstream
```

---

## Key Mechanisms

### Validation (`PriceValidator`)
The gate that keeps bad data out of history. Configurable in
`config/configuration.xml`:

- **Invalid value check** — rejects zero, negative, NaN, infinite OHLC.
- **OHLC geometry check** — `high ≥ low`, `high ≥ open/close`, `low ≤ open/close`.
- **Continuity check** — current candle's open must be within tolerance of the
  previous close (catches gaps / disconnected feeds).
- **Statistical outlier check** — modified Z-score against a rolling window;
  only activates once `min_history_size` candles are accumulated.

Validation only runs on the M1 stream — validity propagates upward through the
larger timescales, since they're aggregated from the same source candles.

### History (`PriceHistory`)
One per timescale. Holds up to `MAX_CANDLE_HISTORY` (250) candles in a fixed-size
buffer. New candles overwrite the oldest. The `is_valid_history()` check is the
gate before any feature calculation runs — if any of the six histories isn't yet
fully populated and contiguous, the cycle short-circuits and no
`MarketDataContext` is emitted.

### Registries
Two snapshots produced per cycle, both keyed by `Timescale`:

- **`PriceSeriesRegistry`** — last `SERIES_LENGTH` (32) candles per timescale, in
  a stack-allocated `[Price; 32]` array. This is the "raw" view downstream
  components read.
- **`FeatureSetRegistry`** — output of every `Feature` trait implementation,
  keyed by feature name and element name. e.g.
  `"MACD" → {"macd_line": [..32], "signal_line": [..32], "histogram": [..32]}`.

### The `Feature` Trait
The plug-in point for indicators. Each implementor owns its own state and
exposes:

```rust
fn calculate(&mut self, prices: &[f64; MAX_CANDLE_HISTORY]) -> Result<(), String>;
fn get_feature_map(&self) -> HashMap<String, [f64; SERIES_LENGTH]>;
```

Adding a new indicator means writing one struct that implements `Feature` and
registering it with the `FeatureRegistryProvider`. No other component changes.

---

## Notable Design Points

- **Two constants worth knowing.** `MAX_CANDLE_HISTORY = 250` is how much the
  orchestrator keeps in RAM. `SERIES_LENGTH = 32` is how much it ships
  downstream. Indicators see the full 250; downstream consumers see only the
  most recent 32. This is the natural pressure-relief between "needs warm-up"
  and "needs to be a small message".
- **Cycle gate is binary.** A `MarketDataContext` is only emitted when *every*
  timescale has a valid history. Until that point no downstream component sees
  any data — by design, so there's no half-formed context that signals can
  spuriously fire on.
- **Optional registry recording.** With `record_registries_to_json` enabled in
  config, every emitted registry is buffered in memory; the `WriteToFile`
  component directive flushes them to disk. Useful for offline analysis — leave
  off in long-running production runs (it's an unbounded buffer).
- **Timestamps.** The `time_of_validity_ms` stamped on the registry is the
  current epoch time at emission, **not** the candle timestamp. Candle time
  lives on the individual `Price` records inside the registry.
