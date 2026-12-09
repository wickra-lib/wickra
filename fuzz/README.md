# Fuzzing Wickra

[`cargo-fuzz`](https://rust-fuzz.github.io/book/cargo-fuzz.html) harnesses for
the input parsers of `wickra-data` and for the indicators of `wickra-core`, one
target per kind of input an indicator takes. Fuzzing needs a nightly toolchain;
CI pins `nightly-2026-07-01`.

## Setup

```bash
cargo install cargo-fuzz
rustup toolchain install nightly-2026-07-01
```

That date is pinned in `ci.yml` on purpose: a rolling `nightly` hit a codegen
ICE that had nothing to do with this code, so the pin moves only by hand. The
other 23 Rust repositories of the family pin the same date.

## Targets

| Target | What it exercises |
| --- | --- |
| `csv_reader` | `CandleReader` over arbitrary bytes — headers, cells, BOM, binary noise. |
| `binance_envelope` | `RawWsEnvelope`, the struct every Binance WebSocket frame is decoded into, from arbitrary strings. |
| `tick_aggregator` | `TickAggregator` over arbitrary `(price, volume, timestamp)` triples, including out-of-order ticks and `Timeframe::floor` at the edges of `i64`. |
| `indicator_update` | Every indicator whose input is one `f64`, streamed and batched over the same arbitrary sequence (NaN, ±inf, subnormals, jumps). |
| `indicator_update_candle` | Every `Candle`-input indicator, over candles built from the fuzz bytes. |
| `indicator_update_pair` | The two-series indicators (`(f64, f64)` input: beta, correlations, spreads). |
| `indicator_update_orderbook` | The order-book indicators, over depth snapshots packed from the bytes. |
| `indicator_update_trade` | The trade-flow indicators, over trade tapes whose side follows the sign of the size. |
| `indicator_update_tradequote` | The price-impact indicators, over `(price, size, mid)` trade-quotes. |
| `indicator_update_derivatives` | The derivatives indicators, over perpetual / futures ticks. |
| `indicator_update_crosssection` | The market-breadth indicators, over cross-sections of members. |
| `bar_builder_update_candle` | `RenkoBars`, `KagiBars`, `PointAndFigureBars` and the other bar builders, streamed and batched. |
| `indicator_chain` | `Chain`, where the second indicator sees the first one's output stream rather than the raw input. |

## Run

```bash
# From the repository root:
cargo +nightly-2026-07-01 fuzz list
cargo +nightly-2026-07-01 fuzz run indicator_update
cargo +nightly-2026-07-01 fuzz run csv_reader -- -max_total_time=60
```

Without `-max_total_time` a run goes on until it finds a crash or you stop it.
CI's `Fuzz (smoke)` job first builds every target, then loops over
`cargo fuzz list` and gives each one 30 seconds, so a new target is fuzzed as
soon as it exists. A target passes when nothing panics: the parsers must answer
bad bytes with an `Err`, and an indicator must take any `f64`, however
malformed, without a panic in `update` or `batch`.
