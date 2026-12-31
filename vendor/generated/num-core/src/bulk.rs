//! Small statistics types that a bulk call fills while it calculates.
//!
//! A user applies one formula to millions of rows and often wants only a summary: the mean, the
//! largest value and its row, how many rows are above a limit, how many failed. The types here
//! hold that summary. They use no allocation: a histogram and the groups use slices of the caller.
//!
//! A value that is not finite counts as failed and changes nothing else. `f32` values are
//! widened to `f64`, which is exact.
//!
//! # Order and bits
//!
//! When the rows are pushed in order, the result does not depend on the size of the chunks: the
//! bits are equal, because the same updates run in the same order. After a [`RunningSummary::merge`]
//! the last bits of the mean and the variance can differ from one pass in order. The count, the
//! failed count, the smallest value and the largest value (with their rows) stay equal.
//!
//! # References
//!
//! - Welford, B. P. (1962). Note on a Method for Calculating Corrected Sums of Squares and
//!   Products. Technometrics 4(3), 419-420. doi:10.1080/00401706.1962.10490022.
//!   Locator: missing. Read: none. Cited for the one-value update of the mean and of the sum of
//!   squares.
//! - Chan, T. F., Golub, G. H. and `LeVeque`, R. J. (1983). Algorithms for Computing the Sample
//!   Variance: Analysis and Recommendations. The American Statistician 37(3), 242-247.
//!   doi:10.1080/00031305.1983.10483115. Locator: missing. Read: none. Cited for the pairwise
//!   merge of two parts.
//!
//! The formulas are derived in the comments of the source of [`RunningSummary`]. The histogram,
//! the limit count and the groups are plain counting, with no cited method.

use core::fmt;

/// Why a bulk type refused an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BulkError {
    /// Two [`LimitCount`] values with a different limit were merged.
    LimitMismatch,
    /// Two [`Histogram`] values with other edges or another bin count were merged.
    EdgesMismatch,
    /// The histogram edges are not finite, `low` is not below `high`, or there is no bin.
    BadHistogram,
    /// A group number is not below the number of group summaries.
    GroupOutOfRange {
        /// The row (or the index in the group slice) that holds the number.
        row: u64,
    },
    /// A row has no group number.
    RowOutOfRange {
        /// The row.
        row: u64,
    },
}

impl fmt::Display for BulkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LimitMismatch => f.write_str("limit_mismatch"),
            Self::EdgesMismatch => f.write_str("edges_mismatch"),
            Self::BadHistogram => f.write_str("bad_histogram"),
            Self::GroupOutOfRange { row } => write!(f, "group_out_of_range: row {row}"),
            Self::RowOutOfRange { row } => write!(f, "row_out_of_range: row {row}"),
        }
    }
}

impl core::error::Error for BulkError {}

/// Count, mean, variance and the extreme values of the rows pushed so far.
///
/// The update of Welford: with `n` values, mean `m` and `s` = sum of `(x - m)^2`, a new value `x`
/// gives `n' = n + 1`, `d = x - m`, `m' = m + d / n'` and `s' = s + d * (x - m')`.
/// Proof: `s' - s = d^2 * n / n'`, and `d * (x - m') = d * (d - d / n') = d^2 * n / n'`.
///
/// The merge of two parts A and B (n = na + nb, `d = mb - ma`): `m = ma + d * nb / n` and
/// `s = sa + sb + d^2 * na * nb / n`. Proof: write each value as its part mean plus a deviation;
/// the cross terms vanish, and the mean differences of the two parts give `d^2 * na * nb / n`.
///
/// The sample variance is `s / (n - 1)`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RunningSummary {
    count: u64,
    failed: u64,
    mean: f64,
    m2: f64,
    min: Option<(u64, f64)>,
    max: Option<(u64, f64)>,
}

impl RunningSummary {
    /// Makes an empty summary.
    ///
    /// # Usage
    ///
    /// Make one, then call `push` for each row.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::RunningSummary;
    /// assert_eq!(RunningSummary::new().count(), 0);
    /// ```
    ///
    /// # See also
    ///
    /// [`RunningSummary::reset`]
    #[must_use]
    pub const fn new() -> Self {
        Self {
            count: 0,
            failed: 0,
            mean: 0.0,
            m2: 0.0,
            min: None,
            max: None,
        }
    }

    /// Adds one value with its row number. A value that is not finite counts as failed.
    ///
    /// # Usage
    ///
    /// Call it for each row, in row order. The first row wins a tie for the smallest or the
    /// largest value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::RunningSummary;
    /// let mut s = RunningSummary::new();
    /// s.push(0, 1.0);
    /// s.push(1, f64::NAN);
    /// assert_eq!((s.count(), s.failed()), (1, 1));
    /// ```
    ///
    /// # See also
    ///
    /// [`RunningSummary::push_failed`], [`RunningSummary::push_f32`]
    pub fn push(&mut self, row: u64, value: f64) {
        if !value.is_finite() {
            self.push_failed();
            return;
        }
        self.count = self.count.saturating_add(1);
        let d = value - self.mean;
        self.mean += d / to_f64(self.count);
        self.m2 += d * (value - self.mean);
        if self.min.is_none_or(|(_, v)| value < v) {
            self.min = Some((row, value));
        }
        if self.max.is_none_or(|(_, v)| value > v) {
            self.max = Some((row, value));
        }
    }

    /// Adds one `f32` value. The widening to `f64` is exact.
    ///
    /// # Usage
    ///
    /// Use it for `f32` rows. It gives the same result as `push` with the widened value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::RunningSummary;
    /// let mut s = RunningSummary::new();
    /// s.push_f32(0, 0.5);
    /// assert_eq!(s.mean(), Some(0.5));
    /// ```
    ///
    /// # See also
    ///
    /// [`RunningSummary::push`]
    pub fn push_f32(&mut self, row: u64, value: f32) {
        self.push(row, f64::from(value));
    }

    /// Counts one failed row. Nothing else changes.
    ///
    /// # Usage
    ///
    /// Call it for a row whose calculation gave no value.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::RunningSummary;
    /// let mut s = RunningSummary::new();
    /// s.push_failed();
    /// assert_eq!((s.count(), s.failed()), (0, 1));
    /// ```
    ///
    /// # See also
    ///
    /// [`RunningSummary::push`]
    pub fn push_failed(&mut self) {
        self.failed = self.failed.saturating_add(1);
    }

    /// Adds all rows of `other` to this summary (the pairwise merge).
    ///
    /// # Usage
    ///
    /// Use it to join the parts of a split run. The count, the failed count, the smallest and the
    /// largest value are equal to one pass. The last bits of the mean and the variance can
    /// differ. A tie goes to the smaller row number.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::RunningSummary;
    /// let (mut a, mut b) = (RunningSummary::new(), RunningSummary::new());
    /// a.push(0, 1.0);
    /// b.push(1, 3.0);
    /// a.merge(&b);
    /// assert_eq!(a.mean(), Some(2.0));
    /// ```
    ///
    /// # See also
    ///
    /// [`RunningSummary::push`]
    pub fn merge(&mut self, other: &Self) {
        self.failed = self.failed.saturating_add(other.failed);
        self.min = pick(self.min, other.min, |a, b| a < b);
        self.max = pick(self.max, other.max, |a, b| a > b);
        if other.count == 0 {
            return;
        }
        if self.count == 0 {
            self.count = other.count;
            self.mean = other.mean;
            self.m2 = other.m2;
            return;
        }
        let n = self.count.saturating_add(other.count);
        let (na, nb, nt) = (to_f64(self.count), to_f64(other.count), to_f64(n));
        let d = other.mean - self.mean;
        self.mean += d * (nb / nt);
        self.m2 += other.m2 + d * d * (na * nb / nt);
        self.count = n;
    }

    /// Sets the summary back to empty.
    ///
    /// # Usage
    ///
    /// Use it to reuse one summary for the next run.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::RunningSummary;
    /// let mut s = RunningSummary::new();
    /// s.push(0, 1.0);
    /// s.reset();
    /// assert_eq!(s, RunningSummary::new());
    /// ```
    ///
    /// # See also
    ///
    /// [`RunningSummary::new`]
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// The number of finite values.
    ///
    /// # Usage
    ///
    /// Read it after the run.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::RunningSummary;
    /// assert_eq!(RunningSummary::new().count(), 0);
    /// ```
    ///
    /// # See also
    ///
    /// [`RunningSummary::failed`]
    #[must_use]
    pub const fn count(&self) -> u64 {
        self.count
    }

    /// The number of failed rows (no value, or a value that is not finite).
    ///
    /// # Usage
    ///
    /// Read it after the run.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::RunningSummary;
    /// assert_eq!(RunningSummary::new().failed(), 0);
    /// ```
    ///
    /// # See also
    ///
    /// [`RunningSummary::count`]
    #[must_use]
    pub const fn failed(&self) -> u64 {
        self.failed
    }

    /// The mean, or `None` when there is no value.
    ///
    /// # Usage
    ///
    /// Read it after the run.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::RunningSummary;
    /// assert_eq!(RunningSummary::new().mean(), None);
    /// ```
    ///
    /// # See also
    ///
    /// [`RunningSummary::variance`]
    #[must_use]
    pub const fn mean(&self) -> Option<f64> {
        if self.count == 0 {
            None
        } else {
            Some(self.mean)
        }
    }

    /// The sample variance (divisor `n - 1`), or `None` for fewer than two values.
    ///
    /// # Usage
    ///
    /// Read it after the run. Values near the limit of `f64` can make the sum of squares infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::RunningSummary;
    /// let mut s = RunningSummary::new();
    /// for (i, x) in [1.0, 2.0, 3.0].into_iter().enumerate() {
    ///     s.push(i as u64, x);
    /// }
    /// assert_eq!(s.variance(), Some(1.0));
    /// ```
    ///
    /// # See also
    ///
    /// [`RunningSummary::std_dev`]
    #[must_use]
    pub fn variance(&self) -> Option<f64> {
        if self.count < 2 {
            None
        } else {
            Some(self.m2 / to_f64(self.count - 1))
        }
    }

    /// The sample standard deviation, or `None` for fewer than two values.
    ///
    /// # Usage
    ///
    /// Read it after the run.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::RunningSummary;
    /// let mut s = RunningSummary::new();
    /// s.push(0, 1.0);
    /// s.push(1, 3.0);
    /// assert_eq!(s.std_dev(), Some(libm::sqrt(2.0)));
    /// ```
    ///
    /// # See also
    ///
    /// [`RunningSummary::variance`]
    #[must_use]
    pub fn std_dev(&self) -> Option<f64> {
        self.variance().map(libm::sqrt)
    }

    /// The smallest value with its row number (the first row wins a tie).
    ///
    /// # Usage
    ///
    /// Read it after the run. It gives `(row, value)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::RunningSummary;
    /// let mut s = RunningSummary::new();
    /// s.push(4, 2.0);
    /// s.push(5, 2.0);
    /// assert_eq!(s.min(), Some((4, 2.0)));
    /// ```
    ///
    /// # See also
    ///
    /// [`RunningSummary::max`]
    #[must_use]
    pub const fn min(&self) -> Option<(u64, f64)> {
        self.min
    }

    /// The largest value with its row number (the first row wins a tie).
    ///
    /// # Usage
    ///
    /// Read it after the run. It gives `(row, value)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::RunningSummary;
    /// let mut s = RunningSummary::new();
    /// s.push(0, 1.0);
    /// s.push(1, 3.0);
    /// assert_eq!(s.max(), Some((1, 3.0)));
    /// ```
    ///
    /// # See also
    ///
    /// [`RunningSummary::min`]
    #[must_use]
    pub const fn max(&self) -> Option<(u64, f64)> {
        self.max
    }
}

/// The better of two extreme values: `better(a, b)` is true when `a` beats `b`; a tie goes to the
/// smaller row number.
fn pick(
    a: Option<(u64, f64)>,
    b: Option<(u64, f64)>,
    better: fn(f64, f64) -> bool,
) -> Option<(u64, f64)> {
    match (a, b) {
        (Some((ra, va)), Some((rb, vb))) => {
            if better(vb, va) || (!better(va, vb) && rb < ra) {
                b
            } else {
                a
            }
        }
        (None, x) | (x, None) => x,
    }
}

/// The rows on each side of a limit.
///
/// A value below `limit` counts in `below`; any other finite value counts in `at_or_above`.
/// A value that is not finite counts in neither.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LimitCount {
    /// The limit.
    pub limit: f64,
    /// The rows with a value below the limit.
    pub below: u64,
    /// The rows with a value at the limit or above it.
    pub at_or_above: u64,
}

impl LimitCount {
    /// Makes a count with both sides 0.
    ///
    /// # Usage
    ///
    /// Make one for each limit and give the slice to [`BulkStatistics`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::LimitCount;
    /// assert_eq!(LimitCount::new(1.0).below, 0);
    /// ```
    ///
    /// # See also
    ///
    /// [`LimitCount::push`]
    #[must_use]
    pub const fn new(limit: f64) -> Self {
        Self {
            limit,
            below: 0,
            at_or_above: 0,
        }
    }

    /// Counts one value.
    ///
    /// # Usage
    ///
    /// Call it for each row. A value that is not finite is ignored.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::LimitCount;
    /// let mut c = LimitCount::new(1.0);
    /// c.push(0.5);
    /// c.push(1.0);
    /// assert_eq!((c.below, c.at_or_above), (1, 1));
    /// ```
    ///
    /// # See also
    ///
    /// [`LimitCount::merge`]
    pub fn push(&mut self, value: f64) {
        if !value.is_finite() {
            return;
        }
        if value < self.limit {
            self.below = self.below.saturating_add(1);
        } else {
            self.at_or_above = self.at_or_above.saturating_add(1);
        }
    }

    /// Adds the counts of `other`.
    ///
    /// # Usage
    ///
    /// Use it to join the parts of a split run. Both limits must have equal bits.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::LimitCount;
    /// let mut a = LimitCount::new(1.0);
    /// assert!(a.merge(&LimitCount::new(2.0)).is_err());
    /// assert!(a.merge(&LimitCount::new(1.0)).is_ok());
    /// ```
    ///
    /// # See also
    ///
    /// [`LimitCount::push`]
    ///
    /// # Errors
    ///
    /// Returns `LimitMismatch` when the limits differ. Nothing changes then.
    pub fn merge(&mut self, other: &Self) -> Result<(), BulkError> {
        if self.limit.to_bits() != other.limit.to_bits() {
            return Err(BulkError::LimitMismatch);
        }
        self.below = self.below.saturating_add(other.below);
        self.at_or_above = self.at_or_above.saturating_add(other.at_or_above);
        Ok(())
    }
}

/// Equal bins from `low` (included) to `high` (excluded), with counts in a slice of the caller.
///
/// A value below `low` counts in `below`; a value at `high` or above counts in `above`.
/// Bin `i` holds the values from edge `i` (included) to edge `i + 1` (excluded), where edge `i` is
/// `low + (high - low) * i / bins`.
#[derive(Debug, PartialEq)]
pub struct Histogram<'a> {
    low: f64,
    high: f64,
    below: u64,
    above: u64,
    counts: &'a mut [u64],
}

impl<'a> Histogram<'a> {
    /// Makes a histogram over `counts`; the bin counts are set to 0.
    ///
    /// # Usage
    ///
    /// Give a slice with one place for each bin.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::Histogram;
    /// let mut bins = [0_u64; 4];
    /// let h = Histogram::new(0.0, 4.0, &mut bins).unwrap();
    /// assert_eq!(h.bins(), 4);
    /// ```
    ///
    /// # See also
    ///
    /// [`Histogram::push`]
    ///
    /// # Errors
    ///
    /// Returns `BadHistogram` when an edge is not finite, `low` is not below `high`,
    /// `high - low` is not finite, or the slice is empty.
    pub fn new(low: f64, high: f64, counts: &'a mut [u64]) -> Result<Self, BulkError> {
        if !(low.is_finite() && high.is_finite() && (high - low).is_finite() && low < high)
            || counts.is_empty()
        {
            return Err(BulkError::BadHistogram);
        }
        counts.fill(0);
        Ok(Self {
            low,
            high,
            below: 0,
            above: 0,
            counts,
        })
    }

    fn edge(&self, i: usize) -> f64 {
        if i >= self.counts.len() {
            self.high
        } else {
            self.low + (self.high - self.low) * to_f64(i as u64) / to_f64(self.counts.len() as u64)
        }
    }

    /// Counts one value. A value that is not finite is ignored.
    ///
    /// # Usage
    ///
    /// Call it for each row.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::Histogram;
    /// let mut bins = [0_u64; 2];
    /// let mut h = Histogram::new(0.0, 2.0, &mut bins).unwrap();
    /// h.push(1.5);
    /// h.push(9.0);
    /// assert_eq!((h.counts(), h.above()), (&[0, 1][..], 1));
    /// ```
    ///
    /// # See also
    ///
    /// [`Histogram::merge`]
    pub fn push(&mut self, value: f64) {
        if !value.is_finite() {
            return;
        }
        if value < self.low {
            self.below = self.below.saturating_add(1);
            return;
        }
        if value >= self.high {
            self.above = self.above.saturating_add(1);
            return;
        }
        // The edges are the reference: find the last bin with edge(i) <= value. Then
        // edge(i) <= value < edge(i + 1), because the edges do not decrease.
        let (mut lo, mut hi) = (0_usize, self.counts.len().saturating_sub(1));
        while lo < hi {
            let mid = lo + (hi - lo).div_ceil(2);
            if self.edge(mid) <= value {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        if let Some(c) = self.counts.get_mut(lo) {
            *c = c.saturating_add(1);
        }
    }

    /// Adds the counts of `other`.
    ///
    /// # Usage
    ///
    /// Use it to join the parts of a split run. Both need equal edges and the same bin count.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::Histogram;
    /// let (mut x, mut y) = ([0_u64; 2], [0_u64; 3]);
    /// let mut a = Histogram::new(0.0, 1.0, &mut x).unwrap();
    /// let b = Histogram::new(0.0, 1.0, &mut y).unwrap();
    /// assert!(a.merge(&b).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// [`Histogram::push`]
    ///
    /// # Errors
    ///
    /// Returns `EdgesMismatch` when `low`, `high` or the bin count differ. Nothing changes then.
    pub fn merge(&mut self, other: &Histogram<'_>) -> Result<(), BulkError> {
        if self.low.to_bits() != other.low.to_bits()
            || self.high.to_bits() != other.high.to_bits()
            || self.counts.len() != other.counts.len()
        {
            return Err(BulkError::EdgesMismatch);
        }
        for (a, b) in self.counts.iter_mut().zip(other.counts.iter()) {
            *a = a.saturating_add(*b);
        }
        self.below = self.below.saturating_add(other.below);
        self.above = self.above.saturating_add(other.above);
        Ok(())
    }

    /// The two edges of the bin that holds the quantile `q`, not one number that looks exact.
    ///
    /// # Usage
    ///
    /// The quantile is the value of rank `max(1, ceil(q * total))` in sorted order, where total
    /// counts the rows below, in and above the bins. `q` is from 0 to 1. For an even count, this is
    /// the lower of the two middle values. The result is `None` when `q` is not in 0 to 1,
    /// there is no row, or the rank is below or above the bins.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::Histogram;
    /// let mut bins = [0_u64; 4];
    /// let mut h = Histogram::new(0.0, 4.0, &mut bins).unwrap();
    /// for x in [0.5, 1.5, 2.5] {
    ///     h.push(x);
    /// }
    /// assert_eq!(h.quantile_bounds(0.5), Some((1.0, 2.0)));
    /// ```
    ///
    /// # See also
    ///
    /// [`Histogram::counts`]
    #[must_use]
    pub fn quantile_bounds(&self, q: f64) -> Option<(f64, f64)> {
        if !(0.0..=1.0).contains(&q) {
            return None;
        }
        let inside: u64 = self.counts.iter().fold(0, |s, c| s.saturating_add(*c));
        let total = self.below.saturating_add(inside).saturating_add(self.above);
        if total == 0 {
            return None;
        }
        // The smallest rank k in 1 ..= total with k >= q * total (a ceiling without a cast).
        let target = q * to_f64(total);
        let (mut lo, mut hi) = (1_u64, total);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if to_f64(mid) >= target {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        let rank = lo;
        if rank <= self.below {
            return None;
        }
        let mut seen = self.below;
        for (i, c) in self.counts.iter().enumerate() {
            seen = seen.saturating_add(*c);
            if rank <= seen {
                return Some((self.edge(i), self.edge(i + 1)));
            }
        }
        None
    }

    /// The counts of the bins.
    ///
    /// # Usage
    ///
    /// Read it after the run.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::Histogram;
    /// let mut bins = [0_u64; 2];
    /// let h = Histogram::new(0.0, 1.0, &mut bins).unwrap();
    /// assert_eq!(h.counts(), &[0, 0]);
    /// ```
    ///
    /// # See also
    ///
    /// [`Histogram::below`]
    #[must_use]
    pub fn counts(&self) -> &[u64] {
        self.counts
    }

    /// The number of bins.
    ///
    /// # Usage
    ///
    /// Read it to size a display.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::Histogram;
    /// let mut bins = [0_u64; 3];
    /// assert_eq!(Histogram::new(0.0, 1.0, &mut bins).unwrap().bins(), 3);
    /// ```
    ///
    /// # See also
    ///
    /// [`Histogram::counts`]
    #[must_use]
    pub fn bins(&self) -> usize {
        self.counts.len()
    }

    /// The number of values below `low`.
    ///
    /// # Usage
    ///
    /// Read it after the run.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::Histogram;
    /// let mut bins = [0_u64; 1];
    /// let mut h = Histogram::new(0.0, 1.0, &mut bins).unwrap();
    /// h.push(-1.0);
    /// assert_eq!(h.below(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// [`Histogram::above`]
    #[must_use]
    pub const fn below(&self) -> u64 {
        self.below
    }

    /// The number of values at `high` or above.
    ///
    /// # Usage
    ///
    /// Read it after the run.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::Histogram;
    /// let mut bins = [0_u64; 1];
    /// let mut h = Histogram::new(0.0, 1.0, &mut bins).unwrap();
    /// h.push(1.0);
    /// assert_eq!(h.above(), 1);
    /// ```
    ///
    /// # See also
    ///
    /// [`Histogram::below`]
    #[must_use]
    pub const fn above(&self) -> u64 {
        self.above
    }
}

/// A group number for each row, and one summary for each group.
#[derive(Debug)]
pub struct Groups<'a> {
    /// The group number of each row; row `r` uses `ids[r]`.
    pub ids: &'a [u32],
    /// One summary for each group.
    pub summaries: &'a mut [RunningSummary],
}

/// The options of one bulk call. Every part is optional, and `Default` has none.
///
/// [`BulkStatistics::record`] fills each part that is present.
#[derive(Debug, Default)]
pub struct BulkStatistics<'a, 'h> {
    /// The summary of all rows.
    pub summary: Option<&'a mut RunningSummary>,
    /// The counts on each side of each limit.
    pub limits: &'a mut [LimitCount],
    /// The histogram of all rows.
    pub histogram: Option<&'a mut Histogram<'h>>,
    /// The summary of each group.
    pub groups: Option<Groups<'a>>,
}

impl BulkStatistics<'_, '_> {
    /// Checks the group numbers before the calculation starts.
    ///
    /// # Usage
    ///
    /// Call it once before the first `record`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::{BulkStatistics, Groups, RunningSummary};
    /// let mut sums = [RunningSummary::new(); 2];
    /// let stats = BulkStatistics {
    ///     groups: Some(Groups { ids: &[0, 2], summaries: &mut sums }),
    ///     ..Default::default()
    /// };
    /// assert!(stats.check().is_err());
    /// ```
    ///
    /// # See also
    ///
    /// [`BulkStatistics::record`]
    ///
    /// # Errors
    ///
    /// Returns `GroupOutOfRange` for the first group number that is not below the number of
    /// summaries.
    pub fn check(&self) -> Result<(), BulkError> {
        if let Some(g) = &self.groups {
            for (row, id) in g.ids.iter().enumerate() {
                if (*id as usize) >= g.summaries.len() {
                    return Err(BulkError::GroupOutOfRange { row: row as u64 });
                }
            }
        }
        Ok(())
    }

    /// Records one row in every part that is present. `None` or a value that is not finite is a
    /// failed row.
    ///
    /// # Usage
    ///
    /// Call it for each row, in row order, after `check`. With no part present it stores nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_core::bulk::{BulkStatistics, RunningSummary};
    /// let mut s = RunningSummary::new();
    /// let mut stats = BulkStatistics { summary: Some(&mut s), ..Default::default() };
    /// stats.record(0, Some(2.0)).unwrap();
    /// stats.record(1, None).unwrap();
    /// assert_eq!((s.count(), s.failed()), (1, 1));
    /// ```
    ///
    /// # See also
    ///
    /// [`BulkStatistics::check`]
    ///
    /// # Errors
    ///
    /// Returns `RowOutOfRange` when groups are present and the row has no group number, and
    /// `GroupOutOfRange` for a bad group number. Nothing is recorded then.
    pub fn record(&mut self, row: u64, value: Option<f64>) -> Result<(), BulkError> {
        let slot = match &self.groups {
            None => None,
            Some(g) => {
                let id = usize::try_from(row)
                    .ok()
                    .and_then(|r| g.ids.get(r))
                    .ok_or(BulkError::RowOutOfRange { row })?;
                let id = *id as usize;
                if id >= g.summaries.len() {
                    return Err(BulkError::GroupOutOfRange { row });
                }
                Some(id)
            }
        };
        let value = value.filter(|v| v.is_finite());
        let group = self
            .groups
            .as_mut()
            .zip(slot)
            .and_then(|(g, id)| g.summaries.get_mut(id));
        if let Some(s) = group {
            push_one(s, row, value);
        }
        if let Some(s) = self.summary.as_deref_mut() {
            push_one(s, row, value);
        }
        if let Some(v) = value {
            for limit in self.limits.iter_mut() {
                limit.push(v);
            }
            if let Some(h) = self.histogram.as_deref_mut() {
                h.push(v);
            }
        }
        Ok(())
    }
}

fn push_one(s: &mut RunningSummary, row: u64, value: Option<f64>) {
    match value {
        Some(v) => s.push(row, v),
        None => s.push_failed(),
    }
}

/// Converts a count to `f64` with one rounding to nearest, the same value as an `as` cast.
fn to_f64(n: u64) -> f64 {
    let high = u32::try_from(n >> 32).unwrap_or(u32::MAX);
    let low = u32::try_from(n & 0xFFFF_FFFF).unwrap_or(0);
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}
