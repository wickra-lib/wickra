<p align="center">
  <a href="https://wickra.org"><img src="https://raw.githubusercontent.com/wickra-lib/.github/main/profile/wickra-banner.svg?v=515-8" alt="Wickra — streaming-first technical indicators" width="100%"></a>
</p>

[![CI](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/ci.svg)](https://github.com/wickra-lib/wickra/actions/workflows/ci.yml)
[![codecov](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/codecov.svg)](https://codecov.io/gh/wickra-lib/wickra)
[![NuGet](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/nuget.svg)](https://www.nuget.org/packages/Wickra)
[![License: MIT OR Apache-2.0](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/license.svg)](https://github.com/wickra-lib/wickra#license)

# Wickra — C#

---

**Streaming-first technical indicators for C#. `dotnet add package Wickra` —
prebuilt native library, no system dependencies.**

The `Wickra` package is generated from the C ABI header (`Generated/Indicators.g.cs`,
`Generated/NativeMethods.g.cs`): every indicator is a `sealed class` implementing
`IDisposable` over a `[LibraryImport]` call into the Rust core, and every
multi-output result is a `record struct`.

## Install

```bash
dotnet add package Wickra
```

The package targets `net8.0` and carries the native library for `win-x64`,
`win-arm64`, `linux-x64`, `linux-arm64`, `osx-x64` and `osx-arm64` under
`runtimes/<rid>/native/`; .NET picks the one for the running machine.

## Quick start

Trimmed from [`examples/csharp/streaming`](https://github.com/wickra-lib/wickra/tree/main/examples/csharp/streaming),
with its synthetic-data helper replaced by one line:

```csharp
using Wickra;

var prices = Enumerable.Range(0, 500)
    .Select(i => 100.0 + i * 0.05 + Math.Sin(i * 0.07) * 8.0)
    .ToArray();

using var sma = new Sma(20);
using var rsi = new Rsi(14);
using var macd = new MacdIndicator(12, 26, 9);

double lastSma = 0, lastRsi = 0;
MacdOutput? lastMacd = null;
foreach (var price in prices)
{
    lastSma = sma.Update(price);   // double.NaN until the window is full
    lastRsi = rsi.Update(price);
    lastMacd = macd.Update(price); // null until MACD is ready
}

Console.WriteLine($"SMA = {lastSma:F4}  RSI = {lastRsi:F4}");
if (lastMacd is { } m)
{
    Console.WriteLine($"MACD = {m.Macd:F4}  signal={m.Signal:F4}  hist={m.Histogram:F4}");
}
```

### Reusing a buffer, and the opt-in fast batch

`Batch(ReadOnlySpan<double>)` returns a new `double[]`; the overload
`Batch(input, Span<double> output)` writes into memory you already own and
allocates nothing. `BatchFast`, in both forms, sits on the classes whose C ABI
has a fast batch: those turning one series into one value per bar, and `Atr`,
`MacdIndicator`, `BollingerBands`, `ChaikinOscillator` and `PearsonCorrelation`.
Without a SIMD kernel behind it, it returns exactly what `Batch` does. For a
multi-output indicator the span holds its records (`Span<MacdOutput>`):

```csharp
var output = new double[prices.Length];
using var exact = new Sma(20);
exact.Batch(prices, output);        // the values Update() would give, bit for bit

using var fast = new Ema(20);
fast.BatchFast(prices, output);     // SIMD; equal to Batch within a few ulps
```

A batch continues the instance's series rather than starting a new one, and an
instance is for one thread at a time: `Update` hands the native handle over
without reference counting, which cost more than the update itself, and throws
`ObjectDisposedException` once the instance is disposed.

## Benchmark

Two harnesses live next to the package. `benchmarks/` measures the boundary:
on the reference machine `SMA(20)` streams 345 M updates/s from C#, batches 739
M values/s into a new array and 3 072 M/s with `BatchFast` into a reused
`Span<double>`. `cross-library/` runs Wickra against QuanTAlib, TA-Lib
(TALib.NETCore), Skender.Stock.Indicators and OoplesFinance on QuanTAlib's own
setup; its `verify` mode first checks Wickra against TA-Lib and against naive
two-pass references and exits non-zero when they disagree
([BENCHMARKS.md](https://github.com/wickra-lib/wickra/blob/main/BENCHMARKS.md)).

```bash
cargo build -p wickra-c --release
dotnet run -c Release --project bindings/csharp/benchmarks
dotnet run -c Release --project bindings/csharp/cross-library -- verify
```

## Documentation

- **C# quickstart:** <https://docs.wickra.org/Quickstart-CSharp>
- **Examples:** [`examples/csharp/`](https://github.com/wickra-lib/wickra/tree/main/examples/csharp) — streaming, a CSV backtest, resampling, `Parallel.For` over many assets, three strategies, the Binance fetch and live feed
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
