<p align="center">
  <a href="https://wickra.org"><img src="https://raw.githubusercontent.com/wickra-lib/.github/main/profile/wickra-banner.svg?v=515-8" alt="Wickra — streaming-first technical indicators" width="100%"></a>
</p>

[![CI](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/ci.svg)](https://github.com/wickra-lib/wickra/actions/workflows/ci.yml)
[![codecov](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/codecov.svg)](https://codecov.io/gh/wickra-lib/wickra)
[![Maven Central](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/maven.svg)](https://central.sonatype.com/artifact/org.wickra/wickra)
[![License: MIT OR Apache-2.0](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/license.svg)](https://github.com/wickra-lib/wickra#license)

# Wickra — Java

---

**Streaming-first technical indicators for the JVM, on the Java Foreign Function
& Memory API — prebuilt native library, no JNI, no system dependencies.**

The `org.wickra` package is generated from the C ABI header: one
`AutoCloseable` class per indicator (`Sma`, `MacdIndicator`, …) and one
`record` per multi-output result (`MacdOutput`, …), calling the Rust core
through `java.lang.foreign` downcalls.

## Requirements

- **Java 22** or newer — the pom compiles with `maven.compiler.release` 22, the
  first release in which `java.lang.foreign` is final.
- Start the JVM with `--enable-native-access=ALL-UNNAMED`; native access is a
  restricted operation, and without the flag the JVM warns on the first
  downcall.

## Install

Maven:

```xml
<dependency>
  <groupId>org.wickra</groupId>
  <artifactId>wickra</artifactId>
  <version>2.2.1</version>
</dependency>
```

Gradle:

```kotlin
implementation("org.wickra:wickra:2.2.1")
```

The jar carries the release's C ABI library under `/native/<os>-<arch>/`
(`linux`, `osx`, `win` × `x64`, `arm64`) and copies the one for the running JVM
to a temporary file when the first class loads. Without a bundled copy, as in a
checkout of this repository, it walks up from the working directory and from
the jar's own location to a `target/release` or `target/debug` holding a
`cargo build -p wickra-c` result. A library that does not export the C ABI is
skipped, and when none is found the load throws `UnsatisfiedLinkError` listing
what was rejected.

## Quick start

From [`examples/java`](https://github.com/wickra-lib/wickra/tree/main/examples/java)
(`Streaming.java`), with its synthetic-data helper replaced by a loop:

```java
import org.wickra.MacdIndicator;
import org.wickra.MacdOutput;
import org.wickra.Rsi;
import org.wickra.Sma;

double[] prices = new double[500];
for (int i = 0; i < prices.length; i++) {
    prices[i] = 100.0 + i * 0.05 + Math.sin(i * 0.07) * 8.0;
}

try (Sma sma = new Sma(20);
     Rsi rsi = new Rsi(14);
     MacdIndicator macd = new MacdIndicator(12, 26, 9)) {
    double lastSma = 0, lastRsi = 0;
    MacdOutput lastMacd = null;
    for (double price : prices) {
        lastSma = sma.update(price);   // NaN until the window is full
        lastRsi = rsi.update(price);
        lastMacd = macd.update(price); // null until MACD is ready
    }
    System.out.printf("SMA = %.4f  RSI = %.4f%n", lastSma, lastRsi);
    if (lastMacd != null) {
        System.out.printf("MACD = %.4f  signal=%.4f  hist=%.4f%n",
                lastMacd.macd(), lastMacd.signal(), lastMacd.histogram());
    }
}
```

`close()` frees the native handle at once; a `Cleaner` frees it after garbage
collection if you never call it.

### Caller buffers, zero-copy segments, and the opt-in fast batch

`batch(double[])` returns a new array. `batchInto(double[], double[])` fills
one you pass: both arrays go to the C ABI in place through a critical downcall
that may touch the heap, so nothing is copied, and the garbage collector waits
until the call returns. `batchInto(MemorySegment, MemorySegment)` does the same
over native memory you allocated in an `Arena`; the segments must be off-heap,
aligned for `double` and hold the same number of elements, or the call throws
`IllegalArgumentException`. `batchFast` and `batchFastInto`, in all three forms,
exist on each class that reads one double and yields one, and on `Atr`,
`MacdIndicator`, `BollingerBands`, `ChaikinOscillator` and `PearsonCorrelation`;
a class with no SIMD kernel answers them with its exact `batch` result.

```java
try (Ema fast = new Ema(20); Arena arena = Arena.ofConfined()) {
    MemorySegment in = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, prices);
    MemorySegment out = arena.allocate(ValueLayout.JAVA_DOUBLE, prices.length);
    fast.batchFastInto(in, out);
}
```

For a multi-output indicator `batchInto` writes each record's components as one
flat row: `MacdIndicator` needs `3 * n` doubles, with the signal line of input
`i` at `rows[3 * i + 1]`.

## Benchmark

`benchmarks/` (class `org.wickra.benchmarks.Throughput`) measures the FFM
boundary. On the reference machine `SMA(20)` streams 255 M updates/s, a `batch`
into a new array runs at 950 M values/s, and `batchFastInto` over a native
`MemorySegment` at 2 778 M/s
([BENCHMARKS.md §3](https://github.com/wickra-lib/wickra/blob/main/BENCHMARKS.md#3-per-binding-throughput--the-cost-of-the-boundary)).

```bash
cargo build -p wickra-c --release
mvn -q -f bindings/java install -DskipTests
mvn -q -f bindings/java/benchmarks compile exec:exec -Dexec.mainClass=org.wickra.benchmarks.Throughput
```

## Documentation

- **Java quickstart:** <https://docs.wickra.org/Quickstart-Java>
- **Examples:** [`examples/java/`](https://github.com/wickra-lib/wickra/tree/main/examples/java) — streaming, a CSV backtest, resampling, parallel streams over many assets, three strategies, the Binance fetch and live feed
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
