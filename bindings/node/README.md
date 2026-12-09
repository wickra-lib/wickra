<p align="center">
  <a href="https://wickra.org"><img src="https://raw.githubusercontent.com/wickra-lib/.github/main/profile/wickra-banner.svg?v=515-8" alt="Wickra — streaming-first technical indicators" width="100%"></a>
</p>

[![CI](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/ci.svg)](https://github.com/wickra-lib/wickra/actions/workflows/ci.yml)
[![codecov](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/codecov.svg)](https://codecov.io/gh/wickra-lib/wickra)
[![npm](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/npm.svg)](https://www.npmjs.com/package/wickra)
[![License: MIT OR Apache-2.0](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/license.svg)](https://github.com/wickra-lib/wickra#license)

# Wickra — Node.js

---

**Streaming-first technical indicators for Node.js. `npm install wickra` —
prebuilt native binary, no system dependencies.**

A napi-rs addon written by hand in `src/lib.rs`: classes named the way traders
write them (`SMA`, `RSI`, `MACD`, `BollingerBands`), `update` returning `null`
during warmup, and TypeScript types in `index.d.ts`.

## Install

```bash
npm install wickra
```

The addon itself comes in one of six optional packages —
`wickra-linux-x64-gnu`, `wickra-linux-arm64-gnu`, `wickra-darwin-x64`,
`wickra-darwin-arm64`, `wickra-win32-x64-msvc`, `wickra-win32-arm64-msvc` — and
npm installs only the one for your machine. Node 22 or newer.

From a checkout of this repository:

```bash
cd bindings/node
npm install
npm run build   # napi build --platform --release, then prunes type-only exports
npm test        # node --test
```

`napi build` regenerates `index.js` and `index.d.ts`; both are committed.

## Quick start

Trimmed from [`examples/node/streaming.js`](https://github.com/wickra-lib/wickra/blob/main/examples/node/streaming.js):

```js
const wickra = require('wickra');

const rsi = new wickra.RSI(14);
const macd = new wickra.MACD(12, 26, 9);

for (let t = 0; t < 120; t++) {
  const price = 100 + t * 0.05 + Math.sin(t * 0.07) * 8;
  const rsiV = rsi.update(price);   // null until warmed up
  const macdV = macd.update(price); // { macd, signal, histogram } or null
  if (rsiV == null || macdV == null) continue;

  if (rsiV > 70 && macdV.histogram < 0) {
    console.log(`t=${t}  rsi=${rsiV.toFixed(2)}  SELL?`);
  }
}
```

### Typed arrays, caller buffers, and the opt-in fast batch

`batch` takes a plain array or a `Float64Array` and returns a plain `Array`,
`NaN` at the warmup positions; a `Float64Array` input is read in place. Boxing
every element into a JS `Array` is what makes `batch` slow from Node, so
`batchInto`, `batchFast` and `batchFastInto` keep everything in typed arrays.
The addon defines them on the single-input, single-value classes and on `ATR`,
`MACD`, `BollingerBands`, `ChaikinOscillator` and `PearsonCorrelation`; the two
fast ones use a SIMD kernel when the indicator has one and fall back to the
exact batch when it has not:

```js
const prices = [101.2, 101.9, 101.4 /* ... */];
const input = Float64Array.from(prices);
const out = new Float64Array(input.length);

new wickra.SMA(20).batchInto(input, out);          // the values update() gives, bit for bit
const fast = new wickra.EMA(20).batchFast(input);  // new Float64Array, SIMD, within a few ulps
new wickra.EMA(20).batchFastInto(input, out);
```

`MACD` and `BollingerBands` write flat rows, 3 and 4 values per input. The
output must have exactly the result's length, must not overlap an input and
must not live in a `SharedArrayBuffer`; otherwise the call throws before it
writes anything.

## Benchmark

`benchmarks/throughput.js` (`npm run bench`) measures the napi boundary. On the
reference machine `SMA(20)` streams 5.4 M updates/s from Node and `batch` into
a JS `Array` manages 11 M values/s, while `batchFastInto` a reused
`Float64Array` reaches 3 160 M/s — for anything over a few thousand values, use
the typed-array forms
([BENCHMARKS.md §3](https://github.com/wickra-lib/wickra/blob/main/BENCHMARKS.md#3-per-binding-throughput--the-cost-of-the-boundary)).

```bash
npm run build
npm run bench
```

## Documentation

- **Node.js quickstart:** <https://docs.wickra.org/Quickstart-Node>
- **Examples:** [`examples/node/`](https://github.com/wickra-lib/wickra/tree/main/examples/node) — streaming, a CSV backtest, resampling, worker threads over many assets, three strategies, the Binance fetch and live feed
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
