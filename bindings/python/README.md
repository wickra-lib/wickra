<p align="center">
  <a href="https://wickra.org"><img src="https://raw.githubusercontent.com/wickra-lib/.github/main/profile/wickra-banner.svg?v=515-8" alt="Wickra — streaming-first technical indicators" width="100%"></a>
</p>

[![CI](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/ci.svg)](https://github.com/wickra-lib/wickra/actions/workflows/ci.yml)
[![codecov](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/codecov.svg)](https://codecov.io/gh/wickra-lib/wickra)
[![PyPI](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/pypi.svg)](https://pypi.org/project/wickra/)
[![License: MIT OR Apache-2.0](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/license.svg)](https://github.com/wickra-lib/wickra#license)

# Wickra — Python

---

**Streaming-first technical indicators for Python. `pip install wickra` — zero
third-party dependencies (not even NumPy), no system dependencies, no C build tooling.**

A PyO3 extension module, `wickra._wickra`, re-exported as `wickra` with type
stubs (`__init__.pyi`). Classes are named as traders write them (`ta.RSI`,
`ta.MACD`, `ta.BollingerBands`), `update` returns `None` during warmup, and
`batch` returns an `array.array('d')`, or a `Matrix` for a multi-output
indicator.

## Install

```bash
pip install wickra
```

PyPI carries one `abi3` wheel per platform that runs on every CPython from 3.9:
manylinux and musllinux for x86_64 and aarch64, macOS x86_64 and arm64, Windows
x64 and arm64. `dependencies` in `pyproject.toml` is empty; `pip install
wickra[numpy]` adds NumPy for those who want `np.asarray(values)`, which wraps a
result without copying it. Inputs may be a list, an `array.array('d')` or a
NumPy array; a contiguous `float64` buffer of 8 192 values or more is read in
place, and from Python 3.11 `batch` writes straight into the array it returns.

From a checkout of this repository (with Rust and `maturin` installed):

```bash
cd bindings/python
maturin develop --release
pytest
```

## Quick start

Trimmed from [`examples/python/streaming.py`](https://github.com/wickra-lib/wickra/blob/main/examples/python/streaming.py):

```python
import math

import wickra as ta

rsi = ta.RSI(14)
macd = ta.MACD(12, 26, 9)

for t in range(120):
    price = 100.0 + t * 0.05 + math.sin(t * 0.07) * 8.0
    rsi_v = rsi.update(price)     # None until warmed up
    macd_v = macd.update(price)   # (macd, signal, histogram) or None
    if rsi_v is None or macd_v is None:
        continue
    _line, _signal, histogram = macd_v
    if rsi_v > 70 and histogram < 0:
        print(f"t={t:>3}  rsi={rsi_v:7.2f}  SELL?")
```

The whole series at once:

```python
prices = [100.0 + i * 0.1 for i in range(1000)]
values = ta.RSI(14).batch(prices)       # array.array('d'), NaN during warmup
rows = ta.MACD(12, 26, 9).batch(prices) # Matrix, shape (1000, 3)
```

### The opt-in fast batch

`batch_fast` takes the same inputs as `batch` and returns the same type. You
find it on every indicator with one float in and one float out, and on `ATR`,
`MACD`, `BollingerBands`, `ChaikinOscillator` and `PearsonCorrelation`. A SIMD
kernel stands behind it for the moving averages, RSI, ATR, MACD, Bollinger
Bands and a few others; on the remaining ones it returns `batch`'s result:

```python
values = ta.EMA(20).batch_fast(prices)
```

Its values may differ from `batch` in the last few bits, because the kernel adds
in a different order; `batch` is the one that matches `update` bit for bit.

## Benchmark

`benchmarks/compare_libraries.py` races Wickra against whichever of TA-Lib,
pandas-ta, talipp, finta and tulipy are installed (`pip install -e
bindings/python[bench]`), batch and streaming. Over 20 000 bars `batch_fast`
computes `SMA(20)` in 9.0 µs against TA-Lib's 15.5 µs. `benchmarks/throughput.py`
measures the PyO3 boundary instead: `SMA(20)` streams 27.5 M updates/s and
batches 530 M values/s (752 M with `batch_fast`)
([BENCHMARKS.md](https://github.com/wickra-lib/wickra/blob/main/BENCHMARKS.md)).

```bash
cd bindings/python
maturin develop --release
python -m benchmarks.compare_libraries
python -m benchmarks.throughput
```

## Documentation

- **Python quickstart:** <https://docs.wickra.org/Quickstart-Python>
- **Examples:** [`examples/python/`](https://github.com/wickra-lib/wickra/tree/main/examples/python) — streaming, a CSV backtest, resampling, many assets in parallel, three strategies, the Binance fetch and live feed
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
