# MarketExposureManager

The risk-and-sizing gate of FRACTAL. Takes a `ProposedTrade` from `SignalEngine`,
runs it through two councils — one that votes on whether to take the trade at
all, one that decides how much capital to allocate — and emits a
`ValidatedTrade` if both councils agree.

If `SignalEngine` is *"would any agent trade?"*, MEM is *"should we?"* and
*"how big?"*

---

## Inputs / Outputs

| Direction | Message                       | From / To                         |
|-----------|-------------------------------|-----------------------------------|
| In        | `ProposedTradeMsg`            | SignalEngine                      |
| In        | `MarketDataContextMsg`        | DataOrchestrator (context update) |
| In        | `AccountDataContextMsg`       | BacktestEngine / MarketProxy      |
| In        | `TradeOverviewContextMsg`     | BacktestEngine / MarketProxy      |
| Out       | `ValidatedTradeMsg`           | MissionControl, BacktestEngine    |
| Out       | `StatusUpdateMsg`             | MissionControl                    |

---

## Internal Flow

```
       ProposedTradeMsg
              │
              ▼
   ┌──────────────────────────┐
   │  ProposedTradeHandler    │
   │                          │
   │  1. TradeValidationCouncil  ──── pass? ────┐
   │     (sanity / market-picture vote)         │ no → reject
   │                                            │
   │  2. TradeSizingCouncil  ──── size > 0? ────┤  no → reject
   │     (capital allocation vote)              │
   │                                            ▼
   │  3. build ValidatedTrade ── ValidatedTradeMsg
   └──────────────────────────┘

   Each council internally:

         Council
           │
           │ par_iter() over CouncilMembers
           ▼
    Vec<CouncilMemberVote>
           │
           ▼
       VoteMediator ──► CouncilConsensus { mean, median, votes_for, votes_against }
```

---

## Key Mechanisms

### The Council Pattern
A council holds a list of `CouncilMember`s. Each member sees the same `Context`
and `ProposedTrade` and casts an independent vote. The council aggregates votes
into a single decision.

```rust
trait CouncilMember {
    fn request_vote(&Context, &ProposedTrade) -> CouncilMemberVote;
}
```

Members are filtered at construction time from a list of available members
based on the `active_council_members` config — same plug-in pattern as
SignalEngine's agents. Votes are cast in parallel via Rayon `par_iter`, so a
slow member doesn't serialise the rest.

### `CouncilMemberVote`
Each vote carries both a boolean `pass` and a numeric `value`. This dual
representation lets a single member contribute to *both* the validation
question (binary) and the sizing question (continuous) without needing two
distinct trait implementations. Different councils interpret the fields
differently — see below.

### `VoteMediator`
The aggregator. Computes:

- **mean** of all (finite) vote values
- **median** of all (finite) vote values
- **votes_for** / **votes_against** based on the `pass` boolean

Non-finite vote values are filtered out before aggregation — a broken member
returning NaN is treated as an abstain rather than poisoning the consensus.

### The Two Councils

**`TradeValidationCouncil`** — yes/no on whether to take the trade.
Reads `consensus.votes_for > consensus.votes_against` as the gate. The numeric
mean/median are ignored at this layer. Members vote `pass = true/false` based
on whatever signal they care about (market regime, news, technical
confirmation, etc.).

**`TradeSizingCouncil`** — how much capital to allocate.
Reads `consensus.mean_value` as the proposed trade size. Members vote a numeric
size in account currency; the mean is taken as the agreed allocation. Returns
`None` (rejecting the trade entirely) if the mean is non-positive.

### `ProposedTradeHandler`
The cycle driver. Runs the validation council first; if rejected, no further
work happens. If approved, runs the sizing council; if it returns a positive
size, builds and returns a `ValidatedTrade`. Otherwise the trade is dropped.

### `Context`
Holds the latest `MarketDataContext`, `AccountDataContext`, and
`TradeOverviewContext`. Members read whatever they need from it. The context
also tracks timestamp alignment across the three sources — the
`max_context_timestamp_spread_ms` config caps how stale the joint view is
allowed to be before we warn (currently log-only; not yet a hard gate).

---

## Notable Design Points

- **Two-stage gate, not one.** The split between validation and sizing is
  intentional: sizing logic can be expensive and shouldn't run for trades that
  are going to be rejected on principle anyway. Order of operations matters.
- **Member-agnostic by design.** The councils don't know what their members do.
  Adding a new validator or sizer is one struct + one config-list entry. No
  council changes, no handler changes.
- **Both statistics computed, only one used per council.** `VoteMediator`
  always returns mean *and* median. Today the validation council uses neither
  numeric statistic and the sizing council uses mean only. Median is preserved
  for future consensus logic where outlier-resistance matters more.
- **Stale-context risk acknowledged.** The `AccountDataContext` MEM uses for
  sizing is at least one Hyperion round-trip stale. With multiple tickers
  signalling on the same cycle, two trades could be sized against the same
  cash balance. This is currently mitigated only at the TradingDesk level; see
  BUG-015 in the bug tracker for the architectural fix.
