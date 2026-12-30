//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.
//! The tolerance is 1e-28 of the largest size in the data: the crate documents about 32 decimal digits.

use ricemath_xprec_fft::*;

const CASES: u32 = 2000;
/// Cases of the laws that run a transform; they are slower.
const TRANSFORM_CASES: u32 = 200;
const TOLERANCE: f64 = 1e-28;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }

    /// A whole number in `0..max`.
    fn below(&mut self, max: u32) -> u64 {
        self.number(0.0, 1.0);
        (self.0 >> 32) % u64::from(max)
    }

    fn double(&mut self) -> DoubleDouble {
        let hi = self.number(-10.0, 10.0);
        DoubleDouble::new(hi, hi * self.number(-1e-17, 1e-17))
    }

    fn complex(&mut self) -> ComplexDouble {
        ComplexDouble {
            re: self.double(),
            im: self.double(),
        }
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// The two numbers agree to `TOLERANCE` of `scale`.
fn near(what: &str, got: DoubleDouble, want: DoubleDouble, scale: f64) {
    let difference = (got - want).hi().abs();
    assert!(
        difference <= TOLERANCE * scale,
        "{what}: {got:?}, not {want:?}"
    );
}

fn zero() -> ComplexDouble {
    ComplexDouble {
        re: DoubleDouble::ZERO,
        im: DoubleDouble::ZERO,
    }
}

#[test]
fn addition_and_multiplication_have_inverses() {
    let mut random = Random(17);
    for _ in 0..CASES {
        let (a, b) = (random.double(), random.double());
        near("(a + b) - b", (a + b) - b, a, 10.0);
        near("a + b = b + a", a + b, b + a, 20.0);
        near("a * b = b * a", a * b, b * a, 100.0);
        near("-(-a)", -(-a), a, 10.0);
        if b.hi().abs() > 0.5 {
            near("(a * b) / b", (a * b) / b, a, 10.0);
        }
    }
}

#[test]
fn square_root_is_the_inverse_of_the_square() {
    let mut random = Random(23);
    for _ in 0..CASES {
        let a = random.double();
        let a = a * a;
        let root = a.sqrt().unwrap();
        near("sqrt(a)^2", root * root, a, 100.0);
    }
}

#[test]
fn roots_of_unity_have_size_one_and_add_their_turns() {
    let mut random = Random(29);
    for _ in 0..CASES {
        let n = 1 + random.below(1_000_000);
        let k = random.below(1_000_000) % n;
        let w = unit(k, n).unwrap();
        near("|w|^2", w.re * w.re + w.im * w.im, DoubleDouble::ONE, 1.0);
        let v = unit(n - k, n).unwrap();
        near(
            "w * conj(w) re",
            w.re * v.re - w.im * v.im,
            DoubleDouble::ONE,
            1.0,
        );
        near(
            "w * conj(w) im",
            w.re * v.im + w.im * v.re,
            DoubleDouble::ZERO,
            1.0,
        );
    }
}

#[test]
fn the_inverse_transform_undoes_the_forward_transform() {
    let mut random = Random(31);
    for case in 0..TRANSFORM_CASES {
        let n = 1 + (case as usize % 13);
        let x: Vec<ComplexDouble> = (0..n).map(|_| random.complex()).collect();
        let mut scratch = vec![zero(); fft_scratch_len(n).unwrap()];
        let (mut spectrum, mut back) = (vec![zero(); n], vec![zero(); n]);
        fft(&x, Direction::Forward, &mut spectrum, &mut scratch).unwrap();
        fft(&spectrum, Direction::Inverse, &mut back, &mut scratch).unwrap();
        for (got, want) in back.iter().zip(&x) {
            near("re", got.re, want.re, 10.0);
            near("im", got.im, want.im, 10.0);
        }
    }
}

#[test]
fn the_real_transform_is_the_half_of_the_complex_one_and_has_an_inverse() {
    let mut random = Random(37);
    for case in 0..TRANSFORM_CASES {
        let n = 1 + (case as usize % 12);
        let x: Vec<DoubleDouble> = (0..n).map(|_| random.double()).collect();
        let c: Vec<ComplexDouble> = x
            .iter()
            .map(|&re| ComplexDouble {
                re,
                im: DoubleDouble::ZERO,
            })
            .collect();
        let mut scratch = vec![zero(); fft_scratch_len(n).unwrap()];
        let (mut half, mut full) = (vec![zero(); n / 2 + 1], vec![zero(); n]);
        rfft(&x, &mut half, &mut scratch).unwrap();
        fft(&c, Direction::Forward, &mut full, &mut scratch).unwrap();
        for (h, f) in half.iter().zip(&full) {
            near("rfft re", h.re, f.re, 100.0);
            near("rfft im", h.im, f.im, 100.0);
        }
        let mut back = vec![DoubleDouble::ZERO; n];
        irfft(&half, &mut back, &mut scratch).unwrap();
        for (got, want) in back.iter().zip(&x) {
            near("irfft", *got, *want, 10.0);
        }
    }
}

#[test]
fn the_energy_of_a_transform_is_n_times_the_energy_of_the_samples() {
    let mut random = Random(41);
    for case in 0..TRANSFORM_CASES {
        let n = 1 + (case as usize % 11);
        let x: Vec<ComplexDouble> = (0..n).map(|_| random.complex()).collect();
        let mut scratch = vec![zero(); fft_scratch_len(n).unwrap()];
        let mut spectrum = vec![zero(); n];
        fft(&x, Direction::Forward, &mut spectrum, &mut scratch).unwrap();
        let energy = |v: &[ComplexDouble]| {
            v.iter()
                .fold(DoubleDouble::ZERO, |sum, z| sum + z.re * z.re + z.im * z.im)
        };
        let want = energy(&x) * DoubleDouble::from(f64::from(u32::try_from(n).unwrap()));
        near("Parseval", energy(&spectrum), want, 1.0e4);
    }
}

#[test]
fn convolution_is_symmetric_and_has_a_unit() {
    let mut random = Random(43);
    for case in 0..TRANSFORM_CASES {
        let (la, lb) = (1 + case as usize % 6, 1 + (case as usize / 6) % 5);
        let a: Vec<DoubleDouble> = (0..la).map(|_| random.double()).collect();
        let b: Vec<DoubleDouble> = (0..lb).map(|_| random.double()).collect();
        let need = convolve_scratch_len(la, lb).unwrap();
        let mut scratch = vec![zero(); need];
        let (mut ab, mut ba) = (
            vec![DoubleDouble::ZERO; la + lb - 1],
            vec![DoubleDouble::ZERO; la + lb - 1],
        );
        convolve(&a, &b, &mut ab, &mut scratch).unwrap();
        convolve(&b, &a, &mut ba, &mut scratch).unwrap();
        for (x, y) in ab.iter().zip(&ba) {
            near("a * b = b * a", *x, *y, 1.0e3);
        }
        let mut same = vec![DoubleDouble::ZERO; la];
        let mut scratch = vec![zero(); convolve_scratch_len(la, 1).unwrap()];
        convolve(&a, &[DoubleDouble::ONE], &mut same, &mut scratch).unwrap();
        for (x, y) in same.iter().zip(&a) {
            near("a * 1 = a", *x, *y, 10.0);
        }
    }
}

#[test]
fn the_chirp_transform_with_the_unit_step_is_the_transform() {
    let mut random = Random(47);
    for case in 0..TRANSFORM_CASES {
        // 1 / n is exact in f64 only for a power of 2, so the documented accuracy applies there.
        let n = 1_usize << (case % 4);
        let x: Vec<ComplexDouble> = (0..n).map(|_| random.complex()).collect();
        let mut out = vec![zero(); n];
        let mut want = vec![zero(); n];
        let mut scratch = vec![
            zero();
            czt_scratch_len(n, n)
                .unwrap()
                .max(fft_scratch_len(n).unwrap())
        ];
        czt(
            &x,
            0.0,
            1.0 / f64::from(u32::try_from(n).unwrap()),
            &mut out,
            &mut scratch,
        )
        .unwrap();
        fft(&x, Direction::Forward, &mut want, &mut scratch).unwrap();
        for (got, want) in out.iter().zip(&want) {
            near("czt re", got.re, want.re, 100.0);
            near("czt im", got.im, want.im, 100.0);
        }
    }
}

#[test]
fn deconvolution_is_linear_in_the_signal() {
    let mut random = Random(53);
    for case in 0..TRANSFORM_CASES {
        let n = 2 + case as usize % 6;
        let y: Vec<DoubleDouble> = (0..n).map(|_| random.double()).collect();
        let mut h: Vec<DoubleDouble> = (0..n)
            .map(|_| random.double() * DoubleDouble::from(0.01))
            .collect();
        h[0] = DoubleDouble::from(5.0);
        let scale = DoubleDouble::from(4.0);
        let scaled: Vec<DoubleDouble> = y.iter().map(|&v| v * scale).collect();
        let mut scratch = vec![zero(); deconvolve_scratch_len(n).unwrap()];
        let (mut one, mut four) = (vec![DoubleDouble::ZERO; n], vec![DoubleDouble::ZERO; n]);
        deconvolve(&y, &h, &mut one, &mut scratch).unwrap();
        deconvolve(&scaled, &h, &mut four, &mut scratch).unwrap();
        for (a, b) in one.iter().zip(&four) {
            near("scale law", *a * scale, *b, 1.0e3);
        }
    }
}

#[test]
fn the_variance_of_a_transform_is_the_sum_of_the_variances_of_the_samples() {
    // For the forward transform with equal errors `s` on both parts, each output has the variance `n s^2`
    // for each of its two parts, so the real and imaginary variances are equal, in the middle of the spectrum.
    law(59, [(0.1, 3.0)], |[s]| {
        let n = 4;
        let x = [zero(); 4];
        let (mut out, mut var) = (
            [zero(); 4],
            [ComplexVariance {
                re: 0.0,
                im: 0.0,
                cov: 0.0,
            }; 4],
        );
        let mut scratch = vec![zero(); fft_scratch_len(n).unwrap()];
        fft_u(
            &x,
            Direction::Forward,
            &[[s, s]],
            &mut out,
            &mut var,
            &mut scratch,
        )
        .unwrap();
        for v in var {
            close("variance re", v.re, 4.0 * s * s, 1e-12);
            close("variance im", v.im, 4.0 * s * s, 1e-12);
        }
    });
}
