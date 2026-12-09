//! Every indicator with a fixed output range stays inside it, at the edges too.
//!
//! A bounded oscillator reaches its bound when the input saturates it: an
//! uptrend that never closes down, a close on the window high, a pair of series
//! that move in lockstep. That is exactly where floating point bites. Scaling
//! before dividing turns `100·x/x` into `100.00000000000001` (#509); a rolling
//! sum that adds and subtracts leaves a residual; an exponential average of a
//! constant `100` is not always `100`. Each of those put a value one or two ulp
//! outside a range the docs promise, so a consumer testing `v <= 100.0` or
//! `v == 100.0` saw the wrong answer.
//!
//! The paths below drive each indicator into saturation from both sides and
//! back, over a sweep of periods; every emitted component must lie in the
//! documented range. Ranges the docs give only as "typically" or "roughly" are
//! not promises and are not checked here, and neither are three whose formula
//! can leave the band on purpose:
//!
//! - `ChoppinessIndex`: the first bar's true range reaches the close before the
//!   window, so a gap into the window can push it above 100 (short periods).
//! - `Inertia`: the endpoint of a linear regression over RVI overshoots the
//!   series it fits when RVI turns, so it can leave `[0, 100]`.
//! - `HilbertDominantCycle`: the period estimate is clamped to `[6, 50]`, but
//!   the output is that estimate smoothed from zero (TA-Lib's `HT_DCPERIOD`),
//!   so its first values can sit below 6.

use wickra_core::*;

const N: usize = 400;

/// Deterministic irregular step in `[0.05, 2.05)`: the golden-ratio sequence
/// never repeats, so sums of steps are not a few exact binary fractions.
fn step(i: usize) -> f64 {
    let x = (i as f64 * 0.618_033_988_749_895).fract();
    0.05 + 2.0 * x
}

/// A fixed-seed uniform draw in `[0, 1)` (64-bit LCG, top 53 bits).
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A two-sided path around 1000, high enough that a trend of `N` steps from it
/// stays positive (drawdowns and money flow assume positive prices).
fn wave(i: usize) -> f64 {
    let t = i as f64;
    1000.0 + 10.0 * (t * 0.3).sin() + 3.0 * (t * 1.7).cos()
}

fn uptrend(start: f64, from: usize, len: usize) -> Vec<f64> {
    let mut p = start;
    (from..from + len)
        .map(|i| {
            p += step(i);
            p
        })
        .collect()
}

fn downtrend(start: f64, from: usize, len: usize) -> Vec<f64> {
    let mut p = start;
    (from..from + len)
        .map(|i| {
            p -= step(i);
            p
        })
        .collect()
}

fn random_walk(seed: u64, start: f64) -> Vec<f64> {
    let mut rng = Lcg(seed);
    let mut p = start;
    (0..N)
        .map(|_| {
            p += 4.0 * rng.next() - 2.0;
            p
        })
        .collect()
}

/// Close paths that saturate a scalar oscillator from above, from below, after
/// a two-sided stretch, and after a flat one.
fn scalar_paths() -> Vec<(&'static str, Vec<f64>)> {
    let waved: Vec<f64> = (0..150).map(wave).collect();
    let last = waved[waved.len() - 1];
    vec![
        ("uptrend", uptrend(100.0, 0, N)),
        ("downtrend", downtrend(1000.0, 0, N)),
        (
            "linear ramp up",
            (0..N).map(|i| 100.0 + 0.75 * i as f64).collect(),
        ),
        (
            "linear ramp down",
            (0..N).map(|i| 1000.0 - 0.75 * i as f64).collect(),
        ),
        (
            "wave then uptrend",
            [waved.clone(), uptrend(last, 150, N - 150)].concat(),
        ),
        (
            "wave then downtrend",
            [waved.clone(), downtrend(last, 150, N - 150)].concat(),
        ),
        (
            "flat then uptrend",
            [vec![100.0; 60], uptrend(100.0, 60, N - 60)].concat(),
        ),
        ("wave", (0..N).map(wave).collect()),
        ("random walk 1", random_walk(1, 500.0)),
        ("random walk 2", random_walk(2, 500.0)),
        ("random walk 3", random_walk(3, 500.0)),
    ]
}

fn volume(i: usize) -> f64 {
    1000.0 + 500.0 * (i as f64 * 0.37).fract()
}

/// A bar whose close sits on its high (`up`) or on its low.
fn bar_at_extreme(close: f64, i: usize, up: bool) -> Candle {
    let span = 0.5 + (i as f64 * 0.414_213_562_373_095).fract();
    if up {
        Candle::new_unchecked(close - span, close, close - span, close, volume(i), 0)
    } else {
        Candle::new_unchecked(close + span, close + span, close, close, volume(i), 0)
    }
}

fn random_bars(seed: u64) -> Vec<Candle> {
    let mut rng = Lcg(seed);
    (0..N)
        .map(|i| {
            let low = 100.0 + 50.0 * rng.next();
            let range = 10.0 * rng.next();
            let open = low + range * rng.next();
            let close = low + range * rng.next();
            Candle::new_unchecked(open, low + range, low, close, volume(i), 0)
        })
        .collect()
}

/// Bar paths: closes pinned to the high in a rise and to the low in a fall,
/// full-range bars (open on the low, close on the high), zero-range bars, and
/// random bars.
fn candle_paths() -> Vec<(&'static str, Vec<Candle>)> {
    let waved: Vec<Candle> = (0..150)
        .map(|i| {
            let c = wave(i);
            Candle::new_unchecked(c - 0.5, c + 1.0, c - 1.0, c, volume(i), 0)
        })
        .collect();
    let last = wave(149);
    let pinned = |closes: Vec<f64>, from: usize, up: bool| -> Vec<Candle> {
        closes
            .into_iter()
            .enumerate()
            .map(|(k, c)| bar_at_extreme(c, from + k, up))
            .collect()
    };
    vec![
        (
            "uptrend closing on the high",
            pinned(uptrend(100.0, 0, N), 0, true),
        ),
        (
            "linear ramp closing on the high",
            pinned((0..N).map(|i| 100.0 + 0.75 * i as f64).collect(), 0, true),
        ),
        (
            "downtrend closing on the low",
            pinned(downtrend(1000.0, 0, N), 0, false),
        ),
        (
            "wave then uptrend closing on the high",
            [
                waved.clone(),
                pinned(uptrend(last, 150, N - 150), 150, true),
            ]
            .concat(),
        ),
        (
            "wave then downtrend closing on the low",
            [
                waved.clone(),
                pinned(downtrend(last, 150, N - 150), 150, false),
            ]
            .concat(),
        ),
        (
            "full-range bars, open on the low and close on the high",
            uptrend(100.0, 0, N)
                .into_iter()
                .enumerate()
                .map(|(i, c)| Candle::new_unchecked(c - 1.0, c, c - 1.0, c, volume(i), 0))
                .collect(),
        ),
        (
            "zero-range bars then uptrend closing on the high",
            [
                (0..60)
                    .map(|i| Candle::new_unchecked(100.0, 100.0, 100.0, 100.0, volume(i), 0))
                    .collect(),
                pinned(uptrend(100.0, 60, N - 60), 60, true),
            ]
            .concat(),
        ),
        ("random bars 1", random_bars(1)),
        ("random bars 2", random_bars(2)),
    ]
}

/// Pairs in exact linear lockstep (correlation exactly +1 or -1), identical
/// series, co-monotonic trends, and independent and loosely tied walks.
fn pair_paths() -> Vec<(&'static str, Vec<(f64, f64)>)> {
    let x = random_walk(7, 500.0);
    let other = random_walk(8, 500.0);
    vec![
        (
            "y = 2x + 1",
            x.iter().map(|&v| (v, 2.0 * v + 1.0)).collect(),
        ),
        (
            "y = -3x + 5000",
            x.iter().map(|&v| (v, 5000.0 - 3.0 * v)).collect(),
        ),
        ("y = x", x.iter().map(|&v| (v, v)).collect()),
        (
            "both trending up",
            uptrend(100.0, 0, N)
                .into_iter()
                .zip(uptrend(50.0, 7, N))
                .collect(),
        ),
        (
            "independent walks",
            x.iter().copied().zip(other.iter().copied()).collect(),
        ),
        (
            "loosely tied",
            x.iter()
                .zip(&other)
                .map(|(&a, &b)| (a, a + 0.1 * b))
                .collect(),
        ),
    ]
}

fn trade_paths() -> Vec<(&'static str, Vec<Trade>)> {
    let mut rng = Lcg(11);
    let trade = |i: usize, side: Side| {
        Trade::new(100.0 + step(i), 1.0 + step(i + 3), side, 0).expect("valid trade")
    };
    vec![
        ("all buys", (0..N).map(|i| trade(i, Side::Buy)).collect()),
        ("all sells", (0..N).map(|i| trade(i, Side::Sell)).collect()),
        (
            "buys then sells",
            (0..N)
                .map(|i| trade(i, if i < N / 2 { Side::Buy } else { Side::Sell }))
                .collect(),
        ),
        (
            "random sides",
            (0..N)
                .map(|i| {
                    trade(
                        i,
                        if rng.next() < 0.5 {
                            Side::Buy
                        } else {
                            Side::Sell
                        },
                    )
                })
                .collect(),
        ),
    ]
}

fn book(bid_size: f64, ask_size: f64, i: usize) -> OrderBook {
    let mid = 100.0 + step(i);
    let level = |price: f64, size: f64| Level::new(price, size).expect("valid level");
    OrderBook::new(
        (1..=3)
            .map(|k| level(mid - f64::from(k) * 0.1, bid_size))
            .collect(),
        (1..=3)
            .map(|k| level(mid + f64::from(k) * 0.1, ask_size))
            .collect(),
    )
    .expect("valid book")
}

fn book_paths() -> Vec<(&'static str, Vec<OrderBook>)> {
    let mut rng = Lcg(13);
    vec![
        (
            "empty asks",
            (0..N).map(|i| book(step(i), 0.0, i)).collect(),
        ),
        (
            "empty bids",
            (0..N).map(|i| book(0.0, step(i), i)).collect(),
        ),
        (
            "random sizes",
            (0..N)
                .map(|i| book(10.0 * rng.next(), 10.0 * rng.next(), i))
                .collect(),
        ),
    ]
}

fn deriv(long_liq: f64, short_liq: f64) -> DerivativesTick {
    DerivativesTick::new(
        0.0001, 100.0, 100.0, 100.0, 1.0e6, 1.0, 1.0, 10.0, 10.0, long_liq, short_liq, 0,
    )
    .expect("valid derivatives tick")
}

fn deriv_paths() -> Vec<(&'static str, Vec<DerivativesTick>)> {
    let mut rng = Lcg(17);
    vec![
        (
            "long liquidations only",
            (0..N).map(|i| deriv(step(i), 0.0)).collect(),
        ),
        (
            "short liquidations only",
            (0..N).map(|i| deriv(0.0, step(i))).collect(),
        ),
        (
            "random liquidations",
            (0..N)
                .map(|_| deriv(1.0e4 * rng.next(), 1.0e4 * rng.next()))
                .collect(),
        ),
    ]
}

/// The first emitted component outside `[lo, hi]`, as `(input index, value)`.
fn first_outside<I, V>(
    mut ind: I,
    xs: &[I::Input],
    lo: f64,
    hi: f64,
    values: impl Fn(&I::Output) -> V,
) -> Option<(usize, f64)>
where
    I: Indicator,
    I::Input: Clone,
    V: IntoIterator<Item = f64>,
{
    xs.iter().enumerate().find_map(|(i, x)| {
        let out = ind.update(x.clone())?;
        values(&out)
            .into_iter()
            .find(|v| *v < lo || *v > hi)
            .map(|v| (i, v))
    })
}

/// One test per indicator: every listed construction, on every path, keeps
/// every value the closure picks out inside `[lo, hi]`.
macro_rules! bounded {
    ($test:ident, $paths:expr, [$lo:expr, $hi:expr], |$o:ident: &$t:ty| $values:expr, [$($ctor:expr),+ $(,)?]) => {
        #[test]
        fn $test() {
            for (path, xs) in $paths {
                $(
                    assert_eq!(first_outside($ctor.expect("valid parameters"), &xs, $lo, $hi, |$o: &$t| $values), None, "{} on {}", stringify!($ctor), path);
                )+
            }
        }
    };
}

/// Lifts an infallible constructor into the `Result` every other entry in a
/// `bounded!` list returns, so one list can mix both.
#[allow(clippy::unnecessary_wraps)]
fn ok<T>(value: T) -> Result<T> {
    Ok(value)
}

// --- scalar input --------------------------------------------------------------

bounded!(
    rsi,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [
        Rsi::new(2),
        Rsi::new(14),
        Rsi::new(22),
        Rsi::new(30),
        Rsi::new(47)
    ]
);
bounded!(
    anchored_rsi,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [ok(AnchoredRsi::new())]
);
bounded!(
    cmo,
    scalar_paths(),
    [-100.0, 100.0],
    |o: &f64| [*o],
    [Cmo::new(2), Cmo::new(14), Cmo::new(22), Cmo::new(47)]
);
bounded!(
    tsi,
    scalar_paths(),
    [-100.0, 100.0],
    |o: &f64| [*o],
    [
        Tsi::new(25, 13),
        Tsi::new(22, 30),
        Tsi::new(47, 3),
        Tsi::new(2, 2)
    ]
);
bounded!(
    stoch_rsi,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [
        StochRsi::new(14, 14),
        StochRsi::new(3, 5),
        StochRsi::new(22, 30)
    ]
);
bounded!(
    laguerre_rsi,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [
        LaguerreRsi::new(0.5),
        LaguerreRsi::new(0.2),
        LaguerreRsi::new(0.8)
    ]
);
bounded!(
    connors_rsi,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [
        ConnorsRsi::new(3, 2, 100),
        ConnorsRsi::new(3, 2, 5),
        ConnorsRsi::new(22, 30, 47)
    ]
);
bounded!(
    dynamic_momentum_index,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [DynamicMomentumIndex::new(14), DynamicMomentumIndex::new(30)]
);
bounded!(
    rmi,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [Rmi::new(14, 5), Rmi::new(22, 3), Rmi::new(47, 1)]
);
bounded!(
    rsx,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [Rsx::new(14), Rsx::new(22), Rsx::new(47)]
);
bounded!(
    tii,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [Tii::new(20, 10), Tii::new(30, 22), Tii::new(47, 47)]
);
bounded!(
    vertical_horizontal_filter,
    scalar_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [
        VerticalHorizontalFilter::new(28),
        VerticalHorizontalFilter::new(2),
        VerticalHorizontalFilter::new(47)
    ]
);
bounded!(
    polarized_fractal_efficiency,
    scalar_paths(),
    [-100.0, 100.0],
    |o: &f64| [*o],
    [
        PolarizedFractalEfficiency::new(10, 5),
        PolarizedFractalEfficiency::new(10, 22),
        PolarizedFractalEfficiency::new(30, 47),
        PolarizedFractalEfficiency::new(2, 2)
    ]
);
bounded!(
    trend_strength_index,
    scalar_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [
        TrendStrengthIndex::new(20),
        TrendStrengthIndex::new(3),
        TrendStrengthIndex::new(47)
    ]
);
bounded!(
    wave_pm,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [WavePm::new(10, 3), WavePm::new(22, 30), WavePm::new(47, 47)]
);
bounded!(
    stc,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [
        Stc::new(23, 50, 10, 0.5),
        Stc::new(3, 5, 4, 0.5),
        Stc::new(22, 47, 30, 0.25)
    ]
);
bounded!(
    rvi_volatility,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [
        RviVolatility::new(10),
        RviVolatility::new(14),
        RviVolatility::new(22),
        RviVolatility::new(47)
    ]
);
bounded!(
    r_squared,
    scalar_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [RSquared::new(14), RSquared::new(3), RSquared::new(47)]
);
bounded!(
    autocorrelation,
    scalar_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [Autocorrelation::new(20, 1), Autocorrelation::new(47, 5)]
);
bounded!(
    rolling_percentile_rank,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [
        RollingPercentileRank::new(20),
        RollingPercentileRank::new(3)
    ]
);
bounded!(
    rolling_min_max_scaler,
    scalar_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [
        RollingMinMaxScaler::new(14),
        RollingMinMaxScaler::new(2),
        RollingMinMaxScaler::new(47)
    ]
);
bounded!(
    inverse_fisher_transform,
    scalar_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [
        InverseFisherTransform::new(1.0),
        InverseFisherTransform::new(0.1)
    ]
);
bounded!(
    sine_wave,
    scalar_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [ok(SineWave::new())]
);
bounded!(
    adaptive_cycle,
    scalar_paths(),
    [3.0, 25.0],
    |o: &f64| [*o],
    [ok(AdaptiveCycle::new())]
);
bounded!(
    ehlers_stochastic,
    scalar_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [EhlersStochastic::new(20), EhlersStochastic::new(3)]
);
bounded!(
    adaptive_rsi,
    scalar_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [AdaptiveRsi::new(14), AdaptiveRsi::new(30)]
);
bounded!(
    correlation_trend_indicator,
    scalar_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [
        CorrelationTrendIndicator::new(20),
        CorrelationTrendIndicator::new(2),
        CorrelationTrendIndicator::new(47)
    ]
);
bounded!(
    even_better_sinewave,
    scalar_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [
        EvenBetterSinewave::new(40, 10),
        EvenBetterSinewave::new(22, 30)
    ]
);
bounded!(
    universal_oscillator,
    scalar_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [UniversalOscillator::new(20), UniversalOscillator::new(47)]
);
bounded!(
    max_drawdown,
    scalar_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [MaxDrawdown::new(10), MaxDrawdown::new(47)]
);
bounded!(
    average_drawdown,
    scalar_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [AverageDrawdown::new(10), AverageDrawdown::new(47)]
);
bounded!(
    pain_index,
    scalar_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [PainIndex::new(10), PainIndex::new(47)]
);
bounded!(
    running_drawdown,
    scalar_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [ok(RunningDrawdown::new())]
);
bounded!(
    win_rate,
    scalar_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [WinRate::new(4), WinRate::new(47)]
);

// --- candle input --------------------------------------------------------------

bounded!(
    stochastic,
    candle_paths(),
    [0.0, 100.0],
    |o: &StochasticOutput| [o.k, o.d],
    [
        Stochastic::new(14, 3),
        Stochastic::new(5, 3),
        Stochastic::new(22, 30),
        Stochastic::new(2, 47)
    ]
);
bounded!(
    williams_r,
    candle_paths(),
    [-100.0, 0.0],
    |o: &f64| [*o],
    [WilliamsR::new(14), WilliamsR::new(2), WilliamsR::new(47)]
);
bounded!(
    mfi,
    candle_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [Mfi::new(14), Mfi::new(2), Mfi::new(47)]
);
bounded!(
    ultimate_oscillator,
    candle_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [
        UltimateOscillator::new(7, 14, 28),
        UltimateOscillator::new(2, 22, 47)
    ]
);
bounded!(
    smi,
    candle_paths(),
    [-100.0, 100.0],
    |o: &f64| [*o],
    [Smi::new(5, 3, 3), Smi::new(14, 22, 30), Smi::new(10, 47, 2)]
);
bounded!(
    intraday_momentum_index,
    candle_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [
        IntradayMomentumIndex::new(14),
        IntradayMomentumIndex::new(2),
        IntradayMomentumIndex::new(47)
    ]
);
bounded!(
    stochastic_cci,
    candle_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [StochasticCci::new(14), StochasticCci::new(22)]
);
bounded!(
    adx,
    candle_paths(),
    [0.0, 100.0],
    |o: &AdxOutput| [o.plus_di, o.minus_di, o.adx],
    [Adx::new(14), Adx::new(2), Adx::new(22), Adx::new(47)]
);
bounded!(
    adxr,
    candle_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [Adxr::new(14), Adxr::new(22)]
);
bounded!(
    aroon,
    candle_paths(),
    [0.0, 100.0],
    |o: &AroonOutput| [o.up, o.down],
    [Aroon::new(14), Aroon::new(2), Aroon::new(47)]
);
bounded!(
    aroon_oscillator,
    candle_paths(),
    [-100.0, 100.0],
    |o: &f64| [*o],
    [AroonOscillator::new(14), AroonOscillator::new(47)]
);
bounded!(
    plus_di,
    candle_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [PlusDi::new(14), PlusDi::new(2), PlusDi::new(47)]
);
bounded!(
    minus_di,
    candle_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [MinusDi::new(14), MinusDi::new(2), MinusDi::new(47)]
);
bounded!(
    dx,
    candle_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [Dx::new(14), Dx::new(2), Dx::new(47)]
);
bounded!(
    kase_permission_stochastic,
    candle_paths(),
    [0.0, 100.0],
    |o: &KasePermissionStochasticOutput| [o.fast, o.slow],
    [
        KasePermissionStochastic::new(9, 3),
        KasePermissionStochastic::new(14, 22),
        KasePermissionStochastic::new(5, 30),
        KasePermissionStochastic::new(2, 47)
    ]
);
bounded!(
    projection_oscillator,
    candle_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [
        ProjectionOscillator::new(14),
        ProjectionOscillator::new(2),
        ProjectionOscillator::new(47)
    ]
);
bounded!(
    balance_of_power,
    candle_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [ok(BalanceOfPower::new())]
);
bounded!(
    volatility_cone,
    candle_paths(),
    [0.0, 100.0],
    |o: &VolatilityConeOutput| [o.percentile],
    [VolatilityCone::new(20, 60), VolatilityCone::new(5, 22)]
);
bounded!(
    time_based_stop,
    candle_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [TimeBasedStop::new(5)]
);
bounded!(
    chaikin_money_flow,
    candle_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [
        ChaikinMoneyFlow::new(20),
        ChaikinMoneyFlow::new(2),
        ChaikinMoneyFlow::new(47)
    ]
);
bounded!(
    demand_index,
    candle_paths(),
    [-100.0, 100.0],
    |o: &f64| [*o],
    [
        DemandIndex::new(10),
        DemandIndex::new(22),
        DemandIndex::new(47)
    ]
);
bounded!(
    twiggs_money_flow,
    candle_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [
        TwiggsMoneyFlow::new(21),
        TwiggsMoneyFlow::new(22),
        TwiggsMoneyFlow::new(47)
    ]
);
bounded!(
    volume_rsi,
    candle_paths(),
    [0.0, 100.0],
    |o: &f64| [*o],
    [VolumeRsi::new(14), VolumeRsi::new(22), VolumeRsi::new(47)]
);
bounded!(
    body_size_pct,
    candle_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [ok(BodySizePct::new())]
);
bounded!(
    wick_ratio,
    candle_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [ok(WickRatio::new())]
);
bounded!(
    vzo,
    candle_paths(),
    [-100.0, 100.0],
    |o: &f64| [*o],
    [Vzo::new(14), Vzo::new(22), Vzo::new(30), Vzo::new(47)]
);
bounded!(
    td_countdown,
    candle_paths(),
    [-13.0, 13.0],
    |o: &f64| [*o],
    [TdCountdown::new(4, 9, 2, 13)]
);
bounded!(
    td_combo,
    candle_paths(),
    [-13.0, 13.0],
    |o: &f64| [*o],
    [TdCombo::new(4, 9, 2, 13)]
);
bounded!(
    td_demarker,
    candle_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [TdDeMarker::new(14), TdDeMarker::new(2), TdDeMarker::new(47)]
);
bounded!(
    td_rei,
    candle_paths(),
    [-100.0, 100.0],
    |o: &f64| [*o],
    [TdRei::new(5), TdRei::new(22)]
);
bounded!(
    td_pressure,
    candle_paths(),
    [-100.0, 100.0],
    |o: &f64| [*o],
    [TdPressure::new(5), TdPressure::new(2), TdPressure::new(47)]
);
bounded!(
    td_dwave,
    candle_paths(),
    [1.0, 8.0],
    |o: &f64| [*o],
    [TdDWave::new(2)]
);

// --- pair input ------------------------------------------------------------------

bounded!(
    pearson_correlation,
    pair_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [
        PearsonCorrelation::new(20),
        PearsonCorrelation::new(2),
        PearsonCorrelation::new(47)
    ]
);
bounded!(
    relative_strength_ab,
    pair_paths(),
    [0.0, 100.0],
    |o: &RelativeStrengthOutput| [o.ratio_rsi],
    [
        RelativeStrengthAB::new(5, 5),
        RelativeStrengthAB::new(22, 30)
    ]
);
bounded!(
    spearman_correlation,
    pair_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [SpearmanCorrelation::new(10), SpearmanCorrelation::new(47)]
);
bounded!(
    rolling_correlation,
    pair_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [
        RollingCorrelation::new(10),
        RollingCorrelation::new(2),
        RollingCorrelation::new(47)
    ]
);
bounded!(
    kendall_tau,
    pair_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [KendallTau::new(20), KendallTau::new(2)]
);
bounded!(
    hasbrouck_information_share,
    pair_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [
        HasbrouckInformationShare::new(20),
        HasbrouckInformationShare::new(47)
    ]
);

// --- microstructure and derivatives input ------------------------------------------

bounded!(
    order_book_imbalance_top1,
    book_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [ok(OrderBookImbalanceTop1::new())]
);
bounded!(
    order_book_imbalance_top_n,
    book_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [
        OrderBookImbalanceTopN::new(2),
        OrderBookImbalanceTopN::new(3)
    ]
);
bounded!(
    order_book_imbalance_full,
    book_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [ok(OrderBookImbalanceFull::new())]
);
bounded!(
    trade_imbalance,
    trade_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [TradeImbalance::new(2), TradeImbalance::new(47)]
);
bounded!(
    vpin,
    trade_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [Vpin::new(10.0, 2), Vpin::new(3.0, 22)]
);
bounded!(
    pin,
    trade_paths(),
    [0.0, 1.0],
    |o: &f64| [*o],
    [Pin::new(20), Pin::new(47)]
);
bounded!(
    trade_sign_autocorrelation,
    trade_paths(),
    [-1.0, 1.0],
    |o: &f64| [*o],
    [
        TradeSignAutocorrelation::new(20),
        TradeSignAutocorrelation::new(3)
    ]
);
bounded!(
    liquidation_features,
    deriv_paths(),
    [-1.0, 1.0],
    |o: &LiquidationFeaturesOutput| [o.imbalance],
    [ok(LiquidationFeatures::new())]
);
