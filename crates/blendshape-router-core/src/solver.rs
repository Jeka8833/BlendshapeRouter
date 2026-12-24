//! Least squares with bounds.
//!
//! Finds `x` with the smallest `x^T * H * x / 2 - g^T * x` and `low <= x <= high`. Every variable is
//! free or stands on a bound. The table is `H` inverted for the free variables (principal pivot
//! transform). It is kept between frames, because the set of free variables changes little.

/// Allowed error, in units of `x`, when a variable changes its state.
const TOLERANCE: f64 = 1e-12;
/// A larger violation of the optimum means that rounding has damaged the table.
const DAMAGED: f64 = 1e-10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Low,
    High,
    Free,
}

/// The solver returned the previous answer inside the bounds. It is a bug or a not finite input.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct NotSolved;

/// All matrices are stored by columns. Every column is filled up with zeros to a multiple of `LANES`.
/// Nothing is allocated after `new`.
#[derive(Debug)]
pub(crate) struct Solver {
    count: usize,
    /// Length of a column with the zeros at the end.
    stride: usize,
    /// `count` columns.
    h: Vec<f64>,
    /// `1 / H[i, i]`.
    scale: Vec<f64>,
    /// `G`, `count` rows and one column for every input.
    input: Vec<f64>,
    table: Vec<f64>,
    state: Vec<State>,
    x: Vec<f64>,
    low: Vec<f64>,
    high: Vec<f64>,
    g: Vec<f64>,
    z: Vec<f64>,
    gradient: Vec<f64>,
    /// Variables that change their state.
    moved: Vec<usize>,
    /// `GROUP` columns and rows of the table, see `pivot`.
    columns: Vec<f64>,
    rows: Vec<f64>,
    #[cfg(test)]
    rebuilds: u64,
    #[cfg(target_arch = "x86_64")]
    has_avx2: bool,
}

/// Numbers in one AVX2 register. Lengths are multiples of it: single numbers at the end would take
/// most of the time.
const LANES: usize = 4;
/// How many columns are added in one pass.
const GROUP: usize = 4;

/// The processor for which a copy of the code is made.
trait Processor {
    /// It multiplies and adds in one instruction. Without it `mul_add` would be a slow function call.
    const FUSED: bool;
}
/// Every processor of the platform: SSE2 on x86-64, NEON on ARM64.
struct Any;
impl Processor for Any {
    const FUSED: bool = cfg!(target_arch = "aarch64");
}
/// x86-64 with AVX2 and FMA.
#[cfg(target_arch = "x86_64")]
struct Avx2;
#[cfg(target_arch = "x86_64")]
impl Processor for Avx2 {
    const FUSED: bool = true;
}

/// `y += a[0] * x[0] + a[1] * x[1] + ...`. This takes almost all the time.
///
/// The numbers are copied before the calculation. Otherwise the compiler has to expect that `y` and
/// `x` overlap, and does not use wide instructions.
#[inline(always)]
fn add<P: Processor, const N: usize>(y: &mut [f64], a: [f64; N], x: [&[f64]; N]) {
    let x = x.map(|x| x.as_chunks::<LANES>().0);
    let y = y.as_chunks_mut::<LANES>().0;
    let x = x.map(|x| &x[..y.len()]);
    for (i, y) in y.iter_mut().enumerate() {
        let mut sum = *y;
        for k in 0..N {
            let (a, x) = (a[k], x[k][i]);
            for lane in 0..LANES {
                sum[lane] =
                    if P::FUSED { a.mul_add(x[lane], sum[lane]) } else { sum[lane] + a * x[lane] };
            }
        }
        *y = sum;
    }
}

/// `y = matrix * x`. Zeros in `x` are skipped: there are many of them.
#[inline(always)]
fn multiply<P: Processor>(y: &mut [f64], matrix: &[f64], x: impl Iterator<Item = f64>) {
    y.fill(0.0);
    let (mut factors, mut columns, mut count) = ([0.0; GROUP], [&matrix[..0]; GROUP], 0);
    for (column, x) in matrix.chunks_exact(y.len()).zip(x) {
        if x != 0.0 {
            (factors[count], columns[count]) = (x, column);
            count += 1;
            if count == GROUP {
                add::<P, GROUP>(y, factors, columns);
                count = 0;
            }
        }
    }
    for (factor, column) in factors.iter().zip(columns).take(count) {
        add::<P, 1>(y, [*factor], [column]);
    }
}

impl Solver {
    /// `h` is symmetric and positive definite with `count * count` elements, `input` has `count` rows.
    pub(crate) fn new(count: usize, h: Vec<f64>, input: Vec<f64>) -> Self {
        assert!(count > 0 && h.len() == count * count && input.len().is_multiple_of(count));
        let stride = count.next_multiple_of(LANES);
        let fill_up = |matrix: Vec<f64>| -> Vec<f64> {
            let zeros = std::iter::repeat_n(0.0, stride - count);
            matrix
                .chunks_exact(count)
                .flat_map(|c| c.iter().copied().chain(zeros.clone()))
                .collect()
        };
        let (h, input) = (fill_up(h), fill_up(input));
        let zeros = || vec![0.0; count];
        let long_zeros = || vec![0.0; stride];
        Self {
            count,
            stride,
            scale: (0..count).map(|i| 1.0 / h[i * stride + i]).collect(),
            table: h.clone(),
            h,
            input,
            state: vec![State::Low; count],
            x: zeros(),
            low: zeros(),
            high: vec![1.0; count],
            g: long_zeros(),
            z: long_zeros(),
            gradient: long_zeros(),
            moved: Vec::with_capacity(count),
            columns: vec![0.0; GROUP * stride],
            rows: vec![0.0; GROUP * stride],
            #[cfg(test)]
            rebuilds: 0,
            #[cfg(target_arch = "x86_64")]
            has_avx2: is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma"),
        }
    }

    /// Uses the ordinary code. For tests and measurements.
    pub(crate) fn forget_avx2(&mut self) {
        #[cfg(target_arch = "x86_64")]
        {
            self.has_avx2 = false;
        }
    }

    /// The last answer.
    pub(crate) fn x(&self) -> &[f64] {
        &self.x
    }

    /// Sets the bounds of the next answers to `[0, 1]`, not farther than `reach` from the last one.
    pub(crate) fn limit(&mut self, reach: f64) {
        for ((low, high), x) in self.low.iter_mut().zip(&mut self.high).zip(&self.x) {
            *low = (x - reach).max(0.0);
            *high = (x + reach).min(1.0);
        }
    }

    /// Sets the bounds of the next answers to `[0, 1]`.
    pub(crate) fn unlimit(&mut self) {
        self.low.fill(0.0);
        self.high.fill(1.0);
    }

    /// Fixes a variable on its low bound for the next answers.
    pub(crate) fn hold_low(&mut self, variable: usize) {
        self.high[variable] = self.low[variable];
    }

    /// Sets the bounds of one variable for the next answers.
    pub(crate) fn set_bounds(&mut self, variable: usize, low: f64, high: f64) {
        (self.low[variable], self.high[variable]) = (low, high);
    }

    /// Takes `x` as the last answer if it is inside of the bounds.
    pub(crate) fn accept(&mut self, x: &[f64]) -> bool {
        let bounds = self.low.iter().zip(&self.high);
        let fits = x.iter().zip(bounds).all(|(x, (low, high))| low <= x && x <= high);
        if fits {
            self.x.copy_from_slice(x);
        }
        fits
    }

    /// Whether the last answer would be the same without `limit`: no variable is stopped by a bound
    /// that is inside of `[0, 1]`.
    pub(crate) fn is_settled(&self) -> bool {
        (0..self.count).all(|i| !self.is_stopped(i, 1.0))
    }

    /// Whether the variable stands on a bound that is inside of `[0, highest]`.
    pub(crate) fn is_stopped(&self, variable: usize, highest: f64) -> bool {
        match self.state[variable] {
            State::Low => self.low[variable] > 0.0,
            State::High => self.high[variable] < highest,
            State::Free => false,
        }
    }

    /// Takes the input `w` for the next answers.
    pub(crate) fn set_input(&mut self, w: &[f64]) {
        assert_eq!(w.len() * self.stride, self.input.len());
        #[cfg(target_arch = "x86_64")]
        if self.has_avx2 {
            // SAFETY: `new` has asked the processor for both features.
            return unsafe { self.set_input_avx2(w) };
        }
        self.set_input_with::<Any>(w);
    }

    /// Takes the last input of another solver with the same matrices.
    pub(crate) fn copy_input(&mut self, other: &Solver) {
        self.g.copy_from_slice(&other.g);
    }

    /// Finds the answer for the last input and the bounds.
    pub(crate) fn solve(&mut self) -> Result<(), NotSolved> {
        #[cfg(target_arch = "x86_64")]
        if self.has_avx2 {
            // SAFETY: `new` has asked the processor for both features.
            return unsafe { self.solve_avx2() };
        }
        self.solve_with::<Any>()
    }

    // The compiler makes these two copies of the code with the wide instructions.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    fn set_input_avx2(&mut self, w: &[f64]) {
        self.set_input_with::<Avx2>(w);
    }
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    fn solve_avx2(&mut self) -> Result<(), NotSolved> {
        self.solve_with::<Avx2>()
    }

    #[inline(always)]
    fn set_input_with<P: Processor>(&mut self, w: &[f64]) {
        multiply::<P>(&mut self.g, &self.input, w.iter().copied());
    }

    #[inline(always)]
    fn solve_with<P: Processor>(&mut self) -> Result<(), NotSolved> {
        for fresh in [false, true] {
            if fresh {
                self.rebuild::<P>();
            }
            // The first time the answer replaces `x` only if it is right.
            if self.exchange::<P>() && self.check::<P>() {
                self.x.copy_from_slice(&self.z[..self.count]);
                return Ok(());
            }
        }
        for (x, (low, high)) in self.x.iter_mut().zip(self.low.iter().zip(&self.high)) {
            *x = x.max(*low).min(*high);
        }
        self.state.fill(State::Low);
        self.table.copy_from_slice(&self.h);
        Err(NotSolved)
    }

    /// The state that the variable must have after the product `z`.
    #[inline(always)]
    fn right_state(&self, i: usize) -> State {
        let (z, low, high) = (self.z[i], self.low[i], self.high[i]);
        let state = self.state[i];
        let push = (z - self.g[i]) * self.scale[i];
        match state {
            State::Free if z < low - TOLERANCE => State::Low,
            // A fixed variable is always low: then it has one state and never moves.
            State::Free if z > high + TOLERANCE => {
                if low == high {
                    State::Low
                } else {
                    State::High
                }
            }
            State::Low if push < -TOLERANCE && low < high => State::Free,
            State::High if push > TOLERANCE && low < high => State::Free,
            _ => state,
        }
    }

    /// Moves variables between "free" and the bounds until all are right. The answer is in `z`.
    #[inline(always)]
    fn exchange<P: Processor>(&mut self) -> bool {
        let count = self.count;
        let (mut fewest, mut tries) = (count + 1, 3);
        for _ in 0..200 * count {
            let bounds = self.low.iter().zip(&self.high);
            let known = self.state.iter().zip(&self.g).zip(bounds);
            let v = known.map(|((state, g), (low, high))| match state {
                State::Free => *g,
                State::Low => *low,
                State::High => *high,
            });
            multiply::<P>(&mut self.z, &self.table, v);

            self.moved.clear();
            for i in 0..count {
                if self.right_state(i) != self.state[i] {
                    self.moved.push(i);
                }
            }
            let wrong = self.moved.len();
            if wrong == 0 {
                for i in 0..count {
                    self.z[i] = match self.state[i] {
                        State::Free => self.z[i].max(self.low[i]).min(self.high[i]),
                        State::Low => self.low[i],
                        State::High => self.high[i],
                    };
                }
                return true;
            }
            // Changing all at once is fast, but can go round in circles. Changing only the last
            // one always ends.
            if wrong < fewest {
                (fewest, tries) = (wrong, 3);
            } else if tries > 0 {
                tries -= 1;
            } else {
                self.moved.drain(..wrong - 1);
            }
            for i in &self.moved {
                self.state[*i] = self.right_state(*i);
            }
            self.pivot::<P>();
        }
        false
    }

    /// Checks the answer in `z` with the original matrix.
    #[inline(always)]
    fn check<P: Processor>(&mut self) -> bool {
        let x = self.z[..self.count].iter().copied();
        multiply::<P>(&mut self.gradient, &self.h, x);
        (0..self.count).all(|i| {
            let step = (self.gradient[i] - self.g[i]) * self.scale[i];
            let best = (self.z[i] - step).max(self.low[i]).min(self.high[i]);
            // `max` and `min` hide a NaN, so it is looked for separately.
            step.is_finite() && (self.z[i] - best).abs() <= DAMAGED
        })
    }

    /// Changes the variables in `moved` between "free" and "on a bound" in the table.
    ///
    /// For one variable `k` it is: `c` = column `k`, `r` = row `k` divided by `p = T[k, k]`, then both
    /// become 0 in the table and `T -= c * r^T` with `c[k] = 1` and `r[k] = -1 / p`. Up to `GROUP` such
    /// products are collected and subtracted in one pass; until then the columns and rows are brought up to date one by one.
    #[inline(always)]
    fn pivot<P: Processor>(&mut self) {
        let stride = self.stride;
        for group in self.moved.chunks(GROUP) {
            for (p, &k) in group.iter().enumerate() {
                let (old_columns, column) = self.columns.split_at_mut(p * stride);
                let (old_rows, row) = self.rows.split_at_mut(p * stride);
                let (column, row) = (&mut column[..stride], &mut row[..stride]);
                column.copy_from_slice(&self.table[k * stride..(k + 1) * stride]);
                for (r, t) in row.iter_mut().zip(self.table[k..].iter().step_by(stride)) {
                    *r = *t;
                }
                let old =
                    old_columns.chunks_exact_mut(stride).zip(old_rows.chunks_exact_mut(stride));
                for (old_column, old_row) in old {
                    add::<P, 1>(column, [-old_row[k]], [old_column]);
                    add::<P, 1>(row, [-old_column[k]], [old_row]);
                    (old_column[k], old_row[k]) = (0.0, 0.0);
                }
                let inverse = 1.0 / column[k];
                row.iter_mut().for_each(|r| *r *= inverse);
                (column[k], row[k]) = (1.0, -inverse);
                self.table[k * stride..(k + 1) * stride].fill(0.0);
                self.table[k..].iter_mut().step_by(stride).for_each(|t| *t = 0.0);
            }
            let factor = |p: usize, j: usize| -self.rows[p * stride + j];
            let column = |p: usize| &self.columns[p * stride..(p + 1) * stride];
            if group.len() == GROUP {
                let columns = [0, 1, 2, 3].map(column);
                for (j, target) in self.table.chunks_exact_mut(stride).enumerate() {
                    add::<P, GROUP>(target, [0, 1, 2, 3].map(|p| factor(p, j)), columns);
                }
            } else {
                for (j, target) in self.table.chunks_exact_mut(stride).enumerate() {
                    for p in 0..group.len() {
                        add::<P, 1>(target, [factor(p, j)], [column(p)]);
                    }
                }
            }
        }
    }

    /// Makes the table again from `H`.
    #[inline(always)]
    fn rebuild<P: Processor>(&mut self) {
        self.table.copy_from_slice(&self.h);
        self.moved.clear();
        self.moved.extend((0..self.count).filter(|k| self.state[*k] == State::Free));
        self.pivot::<P>();
        #[cfg(test)]
        {
            self.rebuilds += 1;
        }
    }
}

#[cfg(test)]
impl Solver {
    pub(crate) fn set_x(&mut self, x: &[f64]) {
        self.x.copy_from_slice(x);
    }
    pub(crate) fn rebuilds(&self) -> u64 {
        self.rebuilds
    }
    /// Breaks the table like rounding errors would do.
    pub(crate) fn damage(&mut self, factor: f64) {
        self.table.iter_mut().step_by(7).for_each(|t| *t *= factor);
    }
}
