<p align="center">
  <a href="https://wickra.org"><img src="https://raw.githubusercontent.com/wickra-lib/.github/main/profile/wickra-banner.svg?v=515-8" alt="Wickra — streaming-first technical indicators" width="100%"></a>
</p>

[![CI](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/ci.svg)](https://github.com/wickra-lib/wickra/actions/workflows/ci.yml)
[![codecov](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/codecov.svg)](https://codecov.io/gh/wickra-lib/wickra)
[![Go module](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/go.svg)](https://pkg.go.dev/github.com/wickra-lib/wickra-go/v2)
[![License: MIT OR Apache-2.0](https://raw.githubusercontent.com/wickra-lib/.github/main/profile/badges/wickra/license.svg)](https://github.com/wickra-lib/wickra#license)

# Wickra — Go

---

**Streaming-first technical indicators for Go, over the Wickra C ABI hub via cgo.**

Package `wickra` is generated from the C ABI header into `indicators_gen.go`:
each indicator is a type with a `New<Name>` constructor that returns
`ErrInvalidParams` when the core rejects the parameters, and `Update`, `Batch`,
`Reset` and `Close` methods.

## Install

```bash
go get github.com/wickra-lib/wickra-go/v2
```

`wickra-go` is a mirror the release pipeline writes from this directory: the Go
sources without the tests, `include/wickra.h`, and the release's C ABI library
for `linux_amd64`, `linux_arm64`, `darwin_amd64`, `darwin_arm64`,
`windows_amd64` and `windows_arm64` under `lib/`. `go build` therefore needs a C
compiler for cgo and nothing else. Linux and macOS binaries find the library
through the rpath cgo bakes in; on Windows `wickra.dll` has to sit next to the
executable or on `PATH`. From 2.0 the module path ends in `/v2`, as Go's
semantic import versioning requires.

### Building from this repository (contributors)

Here the cgo flags point at `lib/<goos>_<goarch>/`, which is empty until you put
a freshly built library there:

```bash
cargo build -p wickra-c --release
mkdir -p bindings/go/lib/linux_amd64                 # match your GOOS_GOARCH
cp target/release/libwickra.so    bindings/go/lib/linux_amd64/    # Linux
cp target/release/libwickra.dylib bindings/go/lib/darwin_arm64/   # macOS (arm64)
cp target/release/wickra.dll      bindings/go/lib/windows_amd64/  # Windows
cd bindings/go && go test ./...
```

## Quick start

Trimmed from [`examples/go/streaming`](https://github.com/wickra-lib/wickra/tree/main/examples/go/streaming):

```go
package main

import (
	"fmt"
	"math"

	wickra "github.com/wickra-lib/wickra-go/v2"
)

func main() {
	sma, err := wickra.NewSma(20)
	if err != nil {
		panic(err)
	}
	defer sma.Close()
	macd, _ := wickra.NewMacdIndicator(12, 26, 9)
	defer macd.Close()

	var lastSma float64
	var lastMacd wickra.MacdOutput
	var haveMacd bool
	for i := 0; i < 500; i++ {
		price := 100 + float64(i)*0.05 + math.Sin(float64(i)*0.07)*8
		lastSma = sma.Update(price)              // NaN until the window is full
		lastMacd, haveMacd = macd.Update(price) // false until MACD is ready
	}

	fmt.Printf("SMA  = %.4f\n", lastSma)
	if haveMacd {
		fmt.Printf("MACD = %.4f  signal=%.4f  hist=%.4f\n", lastMacd.Macd, lastMacd.Signal, lastMacd.Histogram)
	}
}
```

`Close` frees the native handle; a finalizer frees it too if you forget, but
only when the garbage collector gets round to it.

### Reusing a buffer, and the opt-in fast batch

`Batch(input)` returns a new slice. `BatchInto(dst, input)` writes into one you
pass, destination first as with `copy`, and allocates nothing. `BatchFast` and
`BatchFastInto` are generated wherever the header declares `_batch_fast`: each
scalar-in, scalar-out type plus `Atr`, `MacdIndicator`, `BollingerBands`,
`ChaikinOscillator` and `PearsonCorrelation`. Behind a SIMD kernel their values
match `Batch` within a few units in the last place; without one they are
`Batch`'s, bit for bit:

```go
prices := []float64{101.2, 101.9, 101.4 /* ... */}
out := make([]float64, len(prices))
exact, _ := wickra.NewSma(20)
defer exact.Close()
exact.BatchInto(out, prices) // bit for bit what Update gives

fast, _ := wickra.NewEma(20)
defer fast.Close()
fast.BatchFastInto(out, prices)
```

A batch continues the series the instance has already seen.

## Benchmark

`benchmarks/throughput.go` shows where cgo costs: on the reference machine one
`SMA(20)` update per call manages 24.5 M updates/s, while a `Batch` crosses
once and reaches 998 M values/s and `BatchFastInto` 2 960 M/s — so feed Go
batches where you can
([BENCHMARKS.md §3](https://github.com/wickra-lib/wickra/blob/main/BENCHMARKS.md#3-per-binding-throughput--the-cost-of-the-boundary)).

```bash
cd bindings/go/benchmarks && go run .
```

## Documentation

- **Go quickstart:** <https://docs.wickra.org/Quickstart-Go>
- **Examples:** [`examples/go/`](https://github.com/wickra-lib/wickra/tree/main/examples/go) — streaming, a CSV backtest, resampling, a goroutine fan-out, three strategies, the Binance fetch and live feed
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
