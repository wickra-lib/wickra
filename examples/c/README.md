# Wickra — C / C++ examples

Programs in plain C (and one in C++) against `libwickra` and its cbindgen header
[`bindings/c/include/wickra.h`](../../bindings/c/include/wickra.h) — the same
library the C#, Go, Java and R bindings load, called here with no wrapper in
between.

## Build the library

From the workspace root:

```sh
cargo build -p wickra-c --release
```

This produces, in `target/release/`:

| OS | Library cargo writes | What the linker gets |
|----------|----------------|-------------|
| Linux    | `libwickra.so`     | `-lwickra` |
| macOS    | `libwickra.dylib`  | `-lwickra` |
| Windows, MSVC | `wickra.dll` | the import library `wickra.dll.lib` (`CMakeLists.txt` picks it) |
| Windows, MinGW gcc | `wickra.dll` | the DLL itself |

A static library (`libwickra.a` / `wickra.lib`) is emitted alongside.

## Build and run the examples

### With CMake (portable, used by CI)

```sh
cmake -S examples/c -B examples/c/build -DWICKRA_LIB_DIR="$PWD/target/release"
cmake --build examples/c/build
ctest --test-dir examples/c/build --output-on-failure
```

### Directly with a compiler

```sh
# Linux / macOS
cc examples/c/smoke.c -I bindings/c/include -L target/release -lwickra -lm -o smoke
LD_LIBRARY_PATH=target/release ./smoke        # macOS: DYLD_LIBRARY_PATH

# Windows (MinGW gcc, linking the DLL directly)
gcc examples/c/smoke.c -I bindings/c/include target/release/wickra.dll -lm -o smoke.exe
```

Expected output:

```
OK: wickra C ABI smoke passed (SMA streaming + batch + reset + NULL-safety + free)
```

## The examples

| Example | What it does |
|---------|--------------|
| `smoke.c` | Links the boundary and asserts SMA streaming / batch / reset / NULL-safety values. |
| `streaming.c` | Feeds a synthetic price series through SMA / EMA / RSI / MACD tick by tick. |
| `backtest.c` | Runs an indicator basket over an OHLCV CSV (defaults to the bundled daily dataset). |
| `multi_timeframe.c` | Resamples the bundled 1-minute CSV to 5m / 15m / 1h / 4h / 1d and prints indicators per timeframe. |
| `parallel_assets.c` | Serial vs OpenMP fan-out over a synthetic panel (one handle per asset), with speedup. |
| `strategy_rsi_mean_reversion.c` | Hourly RSI(14) mean-reversion with a PnL / Sharpe / max-drawdown summary. |
| `strategy_macd_adx.c` | Hourly MACD crossover gated by ADX(14) > 20. |
| `strategy_bollinger_squeeze.c` | Daily Bollinger-squeeze breakout with an ATR(14) stop. |
| `fetch_btcusdt.c` | Downloads BTCUSDT klines from the Binance REST API into `examples/data/` (shells out to `curl`). |
| `live_binance.c` | Polls the Binance REST klines endpoint via `curl` and streams closed candles through RSI(14). |
| `smoke.cpp` | C++ RAII via `wickra::Handle` from [`wickra.hpp`](../../bindings/c/include/wickra.hpp). |
| `archetypes.c` | One indicator of each FFI shape: scalar, multi-output, bars, profile, array input. |
| `streaming_vs_batch_test.c` | Asserts that `_update` in a loop and `_batch` give the same values. |
| `golden_test.c` / `.cpp`, `data_layer_test.c` / `.cpp` | Replay the fixtures in `testdata/golden/` through the indicators and the tick aggregator, compiled once as C and once as C++. |

`ctest` builds and runs all of them except `fetch_btcusdt` and `live_binance`,
which need the network and are only built — run those two by hand. The CSV
examples load the files under `examples/data/` through
[`wickra_csv.h`](wickra_csv.h), a small header over the library's own
`wickra_candle_reader_*`, and `multi_timeframe.c` rolls candles up with
`wickra_resampler_*`. The two network examples call the system `curl` through
`popen` for the HTTPS request instead of the library's Binance functions.

## Usage shape

The life of one handle:

```c
#include "wickra.h"

struct Sma *sma = wickra_sma_new(14);     /* NULL on invalid params */
double v = wickra_sma_update(sma, 42.0);  /* NaN during warmup */
wickra_sma_reset(sma);                     /* back to fresh state */
wickra_sma_free(sma);                      /* exactly once per _new */
```

Besides these, every indicator has `_batch`, `_warmup_period`, `_is_ready` and
`_name`; `_batch_fast` comes with the one-input, one-value indicators and with
ATR, MACD, Bollinger Bands, Chaikin and Pearson. The full list is in
[`bindings/c`](../../bindings/c). A `NULL` handle is accepted everywhere and
answers `NaN`, `0`, `false` or nothing.
