<p align="center">
  <a href="https://wickra.org"><img src="https://raw.githubusercontent.com/wickra-lib/.github/main/profile/wickra-banner.svg?v=515-8" alt="Wickra — streaming-first technical indicators" width="100%"></a>
</p>

[![CI](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/ci.svg)](https://github.com/wickra-lib/wickra/actions/workflows/ci.yml)
[![codecov](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/codecov.svg)](https://codecov.io/gh/wickra-lib/wickra)
[![GitHub release](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/release.svg)](https://github.com/wickra-lib/wickra/releases/latest)
[![License: MIT OR Apache-2.0](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/license.svg)](https://github.com/wickra-lib/wickra#license)

# Wickra — C / C++

---

**Streaming-first technical indicators for C and C++. A prebuilt shared/static
library plus a generated `wickra.h` — no system dependencies.**

`wickra-c` is the crate every C-ABI binding of this repository is generated
from: it compiles `wickra-core` and `wickra-data` into one library (`libwickra`,
`wickra.dll`) and cbindgen writes its header. The C#, Go, Java and R packages
are generated from that header and load this library; from C and C++ you call
it directly.

## Install

Each GitHub release carries one `wickra-c-<target>.tar.gz` per platform
(`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`,
`aarch64-apple-darwin`, `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`):
`include/` holds `wickra.h` and `wickra.hpp`, `lib/` the shared and the static
library. Download it from the
[releases page](https://github.com/wickra-lib/wickra/releases), or build it:

```bash
cargo build -p wickra-c --release
# -> target/release/libwickra.{so,dylib} or wickra.dll (+ wickra.dll.lib), plus libwickra.a / wickra.lib
```

Then compile against the header and link the library
(`cc app.c -I include -L lib -lwickra -lm -o app`).

## Quick start

Trimmed from [`examples/c/streaming.c`](https://github.com/wickra-lib/wickra/blob/main/examples/c/streaming.c),
which `ctest` builds and runs on Linux, macOS and Windows:

```c
#include "wickra.h"
#include <math.h>
#include <stdio.h>

int main(void) {
    struct Rsi *rsi = wickra_rsi_new(14);                  /* NULL on a bad period */
    struct MacdIndicator *macd = wickra_macd_indicator_new(12, 26, 9);
    if (rsi == NULL || macd == NULL) return 1;

    for (int t = 0; t < 120; ++t) {
        double price = 100.0 + t * 0.05 + sin(t * 0.07) * 8.0;
        double rv = wickra_rsi_update(rsi, price);         /* NaN until warmed up */
        WickraMacdOutput m;
        bool macd_ready = wickra_macd_indicator_update(macd, price, &m);
        if (isfinite(rv) && macd_ready && rv > 70.0 && m.histogram < 0.0)
            printf("t=%d  rsi=%.2f  macd_hist=%.4f  SELL?\n", t, rv, m.histogram);
    }

    wickra_rsi_free(rsi);
    wickra_macd_indicator_free(macd);
    return 0;
}
```

Every indicator is an opaque handle and a set of `wickra_<name>_*` functions:
`_new` (returns `NULL` when the core rejects the parameters), `_update`,
`_batch` (the caller owns `out`, one slot per input), `_warmup_period`,
`_is_ready`, `_name` (a static string, never freed), `_reset` and `_free`.
Single-value indicators fed one series, plus ATR, MACD, Bollinger Bands, the
Chaikin oscillator and Pearson correlation, also have `_batch_fast`. It runs a
SIMD kernel for those that have one (the moving averages, RSI, ATR, MACD,
Bollinger Bands, …) and writes the same values as `_batch` for the rest. A single-output `_update`
returns a `double`, `NaN` during warmup; a multi-output one fills a
`Wickra<Name>Output` struct and returns `bool`. The alt-chart bar builders have
no `_warmup_period` / `_is_ready`: their `_update` writes the bars one candle
completed into a caller buffer and returns how many, and `_drain` hands out
those that did not fit. Each `_new` needs exactly one `_free`, and
every function takes a `NULL` handle without crashing: `NaN`, `0`, `false` or
nothing.

The same library carries the data layer: `wickra_candle_reader_*` (OHLCV CSV),
`wickra_tick_aggregator_*`, `wickra_resampler_*`, `wickra_binance_connect` /
`wickra_binance_next` (live klines over a WebSocket) and
`wickra_binance_fetch_klines` (REST history).

For C++, `wickra.hpp` adds one class, `wickra::Handle<T, Free>`, a move-only owner that
calls the matching `_free` at scope exit:

```cpp
wickra::Handle<Sma, wickra_sma_free> sma(wickra_sma_new(14));
if (sma) {
    double v = wickra_sma_update(sma.get(), 42.0);
}
```

## Benchmark

[`benchmarks/throughput.c`](https://github.com/wickra-lib/wickra/blob/main/bindings/c/benchmarks/throughput.c)
times `SMA(20)`, `ATR(14)` and `MACD(12,26,9)`. With nothing between the caller
and the core, C is the binding that comes closest to Rust: on the reference
machine `SMA(20)` streams 397 M updates/s, and its batch and fast batch write
1 131 and 3 140 M values/s into a reused buffer
([BENCHMARKS.md §3](https://github.com/wickra-lib/wickra/blob/main/BENCHMARKS.md#3-per-binding-throughput--the-cost-of-the-boundary)).

```bash
cargo build -p wickra-c --release
cmake -S bindings/c/benchmarks -B build/cbench && cmake --build build/cbench
./build/cbench/throughput
```

## Documentation

- **C / C++ quickstart:** <https://docs.wickra.org/Quickstart-C>
- **Examples:** [`examples/c/`](https://github.com/wickra-lib/wickra/tree/main/examples/c) — streaming, a CSV backtest, resampling, three strategies, OpenMP fan-out, the Binance fetch and the C++ wrapper
- **Repository:** <https://github.com/wickra-lib/wickra>

## Security

Found a security issue? **Please don't open a public issue.** Report it privately
via the affected repository's *Security* tab (*"Report a vulnerability"*) or email
**support@wickra.org** with a subject line starting `[wickra security]`. Full
policy: <https://github.com/wickra-lib/wickra/blob/main/SECURITY.md>.

## Disclaimer

Wickra is an indicator toolkit, not a trading system. The values it computes
are deterministic transforms of the input data — they are not financial advice
and do not predict the market. Any use in a live trading context is at your own
risk. The library is provided **as is**, without warranty of any kind.

## License

Licensed under either of [Apache-2.0](https://github.com/wickra-lib/wickra/blob/main/LICENSE-APACHE)
or [MIT](https://github.com/wickra-lib/wickra/blob/main/LICENSE-MIT) at your option.
