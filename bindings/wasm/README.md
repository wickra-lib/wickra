<p align="center">
  <a href="https://wickra.org"><img src="https://raw.githubusercontent.com/wickra-lib/.github/main/profile/wickra-banner.svg?v=515-8" alt="Wickra — streaming-first technical indicators" width="100%"></a>
</p>

[![CI](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/ci.svg)](https://github.com/wickra-lib/wickra/actions/workflows/ci.yml)
[![codecov](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/codecov.svg)](https://codecov.io/gh/wickra-lib/wickra)
[![npm](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/npm.svg)](https://www.npmjs.com/package/wickra-wasm)
[![License: MIT OR Apache-2.0](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/license.svg)](https://github.com/wickra-lib/wickra#license)

# Wickra — WASM

---

> **▶ Live demo:** all 515 indicators over real Binance market data, computed live in your browser — **[live.wickra.org](https://live.wickra.org)** · zero backend, powered by `wickra-wasm`.

**Streaming-first technical indicators in the browser. `npm install
wickra-wasm` — pure WebAssembly, no native addon, no backend.**

`src/lib.rs` wraps the core with wasm-bindgen by hand: the classes keep the
names the Node.js addon uses (`SMA`, `RSI`, `MACD`, `BollingerBands`, `ATR`),
`update` returns `undefined` during warmup (wasm-bindgen's mapping of Rust's
`None`; the Node.js addon gives `null`), and every batch reads and returns
`Float64Array`s.

## Install

```bash
npm install wickra-wasm
```

The npm package is wasm-pack's `bundler` build: its entry module imports
`wickra_wasm_bg.wasm` directly, so it needs a bundler that resolves `.wasm`
imports — webpack 5 with `asyncWebAssembly`, or Vite with `vite-plugin-wasm`, as
[wickra-playground](https://github.com/wickra-lib/wickra-playground) uses. There
is no `init()` to call. For a page without a bundler, build the `web` target
from this repository instead; that one exports a default `init()` you await
once, and it is what the demos under `examples/wasm/` load:

```bash
wasm-pack build bindings/wasm --target web --release --features panic-hook
```

## Quick start

The indicator part of [`examples/wasm/index.html`](https://github.com/wickra-lib/wickra/blob/main/examples/wasm/index.html),
written against the npm package:

```js
import { SMA, EMA, RSI, MACD, BollingerBands, ATR, version } from 'wickra-wasm';

const sma = new SMA(20);
const rsi = new RSI(14);
const macd = new MACD(12, 26, 9);
const bb = new BollingerBands(20, 2);
const atr = new ATR(14);

for (let t = 0; t < 200; t++) {
  const price = 100 + Math.sin(t * 0.07) * 10 + Math.cos(t * 0.19) * 4;
  sma.update(price);                          // number, or undefined during warmup
  const r = rsi.update(price);
  const m = macd.update(price);               // { macd, signal, histogram } or undefined
  const b = bb.update(price);                 // { upper, middle, lower, stddev } or undefined
  const a = atr.update(price + 0.5, price - 0.5, price);
  if (r !== undefined && m !== undefined && b !== undefined && a !== undefined && t % 50 === 0) {
    console.log(`wickra ${version()}  t=${t}  rsi=${r.toFixed(2)}  macd=${m.macd.toFixed(3)}`);
  }
}
```

### Batch, caller buffers, and the opt-in fast batch

`batch(prices)` takes and returns a `Float64Array`, `NaN` during warmup, the
same bits `update` produces. The wrapper's scalar classes, and `ATR`, `MACD`,
`BollingerBands`, `ChaikinOscillator` and `PearsonCorrelation`, also offer
`batchInto`, `batchFast` and `batchFastInto`; for an indicator with no SIMD
kernel the fast pair hands back plain `batch` values. `MACD` and
`BollingerBands` write flat rows of
3 and 4 values per input, and an output buffer of the wrong length is refused
before any input is consumed:

```js
const prices = Float64Array.from([101.2, 101.9, 101.4 /* ... */]);
const out = new Float64Array(prices.length);
new SMA(20).batchInto(prices, out);
const fast = new EMA(20).batchFast(prices);   // equal to batch() within a few ulps
```

## Benchmark

`benchmarks/throughput.mjs` runs the `nodejs` build under Node. On the reference
machine `SMA(20)` streams 34.8 M updates/s across the wasm boundary and batches
380 M values/s; `batchFast` adds little here (402 M/s), because `wickra-simd`
has AVX2 and AVX-512 paths only for `x86_64` and `wasm32` gets the portable ones
([BENCHMARKS.md §3](https://github.com/wickra-lib/wickra/blob/main/BENCHMARKS.md#3-per-binding-throughput--the-cost-of-the-boundary)).

```bash
cd bindings/wasm
wasm-pack build --target nodejs --out-dir pkg-node --release
node benchmarks/throughput.mjs
```

## Documentation

- **WASM quickstart:** <https://docs.wickra.org/Quickstart-WASM>
- **Examples:** [`examples/wasm/`](https://github.com/wickra-lib/wickra/tree/main/examples/wasm) — a live canvas chart, a CSV backtest, resampling, module workers over many assets, three strategies and a Binance WebSocket feed, all as static pages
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
