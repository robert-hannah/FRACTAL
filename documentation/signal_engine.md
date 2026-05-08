# SignalEngine

The trading-idea generator of FRACTAL. Receives the latest `MarketDataContext`,
runs every active `TradeAgent` against it in parallel, and forwards every
proposed trade onward to the `MarketExposureManager` for validation and sizing.

SignalEngine knows nothing about account state, capital, or risk — its single
job is to answer *"given this market view, would any of our agents trade right
now?"* The system around it decides whether the trade is actually worth taking.

---

## Inputs / Outputs

| Direction | Message                  | From / To                  |
|-----------|--------------------------|----------------------------|
| In        | `MarketDataContextMsg`   | DataOrchestrator           |
| Out       | `ProposedTradeMsg`       | MarketExposureManager      |
| Out       | `StatusUpdateMsg`        | MissionControl             |

---

## Internal Flow

```
        MarketDataContextMsg
                │
                ▼
        ┌───────────────┐
        │   Context     │   (immutable view: market data, can be extended)
        └──────┬────────┘
               │  &Context (immutable borrow)
               ▼
       ┌────────────────────┐
       │ TradeAgentManager  │
       │                    │
       │  active_agents     │
       │     .par_iter()    │  ← Rayon: every agent runs concurrently,
       │     .filter_map(   │    each receiving the same shared &Context
       │        run_agent)  │
       └─────────┬──────────┘
                 │
                 ▼
        Vec<ProposedTrade>
                 │
                 ▼
   one ProposedTradeMsg per result → MarketExposureManager
```

---

## Key Mechanisms

### `Context`
A read-only snapshot holding the most recent `MarketDataContext`. Passed to
every agent as an immutable borrow, so agents can be run concurrently without
locking. The struct is intentionally thin and exists primarily as a future
expansion point — additional context (e.g. account state if an agent ever needs
it) gets bolted on here without changing the agent trait.

### `TradeAgentManager`
The orchestrator. On construction it instantiates the full set of available
agents and filters down to those listed in the component config's
`active_agents`. After that it just runs them every cycle.

The cycle itself is one Rayon `par_iter` followed by a `filter_map` —
non-`Some` results (i.e. agents that didn't want to trade) drop out, and the
remainder is collected into a `Vec<ProposedTrade>`. There's no aggregation, no
voting, no coordination between agents at this layer; if N agents fire on the
same candle, N proposed trades are produced.

### The Three Traits
The plug-in points for new strategies:

```rust
trait TradeAgent           { fn run_agent(&Context) -> Option<ProposedTrade>; }
trait TradeSignalStrategy  { fn run_strategy(&Context) -> Option<ProposedTrade>; }
trait TradeBoundStrategy   { fn run_strategy(&Context, &mut ProposedTrade); }
```

The split between *signal* and *bound* is deliberate. `TradeSignalStrategy`
decides **whether and which direction** to enter; `TradeBoundStrategy` then
decorates the proposed trade with stop-loss and take-profit values. An agent
typically owns one of each and composes them.

This separation means the SL/TP mechanism can evolve independently of the
signal logic. A volatility-based bound strategy, for example, could be paired
with any number of signal strategies without re-implementing it for each.

---

## Notable Design Points

- **Stateless across cycles (mostly).** Agents are stored as `Arc<dyn
  TradeAgent>` and shared across Rayon threads. They may keep internal state,
  but the manager itself is stateless cycle-to-cycle.
- **Parallelism is real.** `par_iter()` actually spawns work across the Rayon
  thread pool. Agents that are individually expensive (heavier ML inference,
  for example) won't serialise the cycle.
- **No coordination layer.** SignalEngine emits one `ProposedTrade` per firing
  agent — coordination, conflict resolution, and capital allocation are
  MarketExposureManager's problem. If that ever becomes insufficient (e.g.
  per-agent quotas needed at proposal time), the natural place for that logic
  is `TradeAgentManager`, not the agents themselves.
- **No backpressure.** A flood of proposed trades will just all flow downstream.
  MEM is the rate-limiting decision-maker; SE is best understood as a
  fan-out stage.
