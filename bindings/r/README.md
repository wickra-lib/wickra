<p align="center">
  <a href="https://wickra.org"><img src="https://raw.githubusercontent.com/wickra-lib/.github/main/profile/wickra-banner.svg?v=515-8" alt="Wickra — streaming-first technical indicators" width="100%"></a>
</p>

[![CI](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/ci.svg)](https://github.com/wickra-lib/wickra/actions/workflows/ci.yml)
[![codecov](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/codecov.svg)](https://codecov.io/gh/wickra-lib/wickra)
[![r-universe](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/r-universe.svg)](https://wickra-lib.r-universe.dev)
[![License: MIT OR Apache-2.0](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/license.svg)](https://github.com/wickra-lib/wickra#license)

# Wickra — R <img src="man/figures/logo.png" align="right" height="120" alt="Wickra logo" />

---

**Streaming-first technical indicators for R, over the Wickra C ABI hub via `.Call`.**

`R/indicators.R` and `src/wickra.c` are generated from the C ABI header: one
constructor per indicator (`Sma(20)`, `MacdIndicator(12, 26, 9)`) returning a
`wickra_indicator` object, and the generics `update()`, `batch()`,
`batch_fast()`, `reset()`, `warmup_period()` and `is_ready()` that work on any
of them.

## Install

```r
install.packages("wickra", repos = "https://wickra-lib.r-universe.dev")
```

The package needs a C compiler (Rtools on Windows) for its `.Call` glue. Its
`configure` script downloads the release's `wickra-c-<target>.tar.gz` with
`download.file` — no curl or wget needed — and bundles the C ABI library into
the installed package: found through an rpath on Linux and macOS, and on Windows
renamed to `wickra_abi.dll` so it cannot clash with the package's own
`wickra.dll`.

To build from a checkout against a C ABI you compiled yourself, point
`configure` at it:

```bash
cargo build -p wickra-c --release
WICKRA_INCLUDE_DIR="$PWD/bindings/c/include" \
WICKRA_LIB_DIR="$PWD/target/release" \
R CMD INSTALL bindings/r
```

## Quick start

From [`examples/r/streaming.R`](https://github.com/wickra-lib/wickra/blob/main/examples/r/streaming.R),
the helper that builds its synthetic prices folded into one line:

```r
library(wickra)

prices <- 100 + (0:499) * 0.05 + sin((0:499) * 0.07) * 8

sma <- Sma(20); rsi <- Rsi(14); macd <- MacdIndicator(12, 26, 9)
for (price in prices) {
  last_sma <- update(sma, price)   # NaN until the window is full
  last_rsi <- update(rsi, price)
  last_macd <- update(macd, price) # named vector, NA until MACD is ready
}

cat(sprintf("SMA = %.4f  RSI = %.4f\n", last_sma, last_rsi))
cat(sprintf("MACD = %.4f  signal=%.4f  hist=%.4f\n",
            last_macd[["macd"]], last_macd[["signal"]], last_macd[["histogram"]]))
```

A candle-input indicator takes the OHLCV fields and a timestamp,
`update(atr, open, high, low, close, volume, timestamp)`. The native handle has
a finalizer, so it is released when the object is garbage-collected.

### The opt-in fast batch

`batch(ind, prices)` runs a whole numeric vector through the core in one
`.Call` and returns a vector (or, for MACD and the other multi-output
indicators, a matrix with one column per output). `batch_fast()` has the same
signature; where the indicator has a SIMD kernel it is used, and the values can
differ from `batch()` in the last few bits; elsewhere it falls back to `batch()`.

```r
values <- batch_fast(Ema(20), prices)
```

## Benchmark

`benchmarks/throughput.R` shows why the vector form matters in R: on the
reference machine a per-value `update()` loop manages 0.4 M updates/s for
`SMA(20)`, while `batch()` reaches 623 M values/s and `batch_fast()` 1 031 M/s
([BENCHMARKS.md §3](https://github.com/wickra-lib/wickra/blob/main/BENCHMARKS.md#3-per-binding-throughput--the-cost-of-the-boundary)).

```bash
Rscript bindings/r/benchmarks/throughput.R
```

## Documentation

- **R quickstart:** <https://docs.wickra.org/Quickstart-R>
- **Examples:** [`examples/r/`](https://github.com/wickra-lib/wickra/tree/main/examples/r) — streaming, a CSV backtest, resampling, `mclapply` over many assets, three strategies, the Binance fetch and live feed
- **Repository:** <https://github.com/wickra-lib/wickra>

## Security

Found a security issue? **Please don't open a public issue.** Report it privately
via the affected repository's *Security* tab (*"Report a vulnerability"*) or email
**support@wickra.org** with a subject line starting `[wickra security]`. Full
policy: <https://github.com/wickra-lib/wickra/blob/main/SECURITY.md>.

## Disclaimer

Wickra is an indicator toolkit, not a trading system. The values it computes are
deterministic transforms of the input data — they are not financial advice and
do not predict the market. Any use in a live trading context is at your own risk.
The library is provided **as is**, without warranty of any kind.

## License

Licensed under either of [Apache-2.0](https://github.com/wickra-lib/wickra/blob/main/LICENSE-APACHE)
or [MIT](https://github.com/wickra-lib/wickra/blob/main/LICENSE-MIT) at your option.
