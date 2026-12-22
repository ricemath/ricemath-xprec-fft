//! The seed functions against the fixtures.

#[cfg(test)]
mod common;

use ricemath_xprec_fft::DoubleDouble;

#[test]
fn the_four_operations_replay_the_fixtures() {
    type Operation = fn(DoubleDouble, DoubleDouble) -> DoubleDouble;
    let operations: [(&str, Operation); 4] = [
        ("add", |a, b| a + b),
        ("sub", |a, b| a - b),
        ("mul", |a, b| a * b),
        ("div", |a, b| a / b),
    ];
    for (name, run) in operations {
        let rows = common::rows(name);
        assert!(rows.len() > 80);
        for r in rows {
            let v: Vec<f64> = common::list(r.args[0]);
            let got = run(DoubleDouble::new(v[0], v[1]), DoubleDouble::new(v[2], v[3]));
            let expected: Vec<f64> = common::list(r.value);
            let error = (got.hi() - expected[0]) + (got.lo() - expected[1]);
            let limit = expected[0].abs() * 2.0_f64.powi(-102);
            assert!(error.abs() <= limit, "{name} {v:?} {got:?} {expected:?}");
        }
    }
}

#[test]
fn a_result_out_of_range_is_not_finite() {
    let big = DoubleDouble::from(1e200);
    assert!(!(big * big).is_finite());
    assert!(!(DoubleDouble::ONE / DoubleDouble::ZERO).is_finite());
    assert!(big > DoubleDouble::ONE);
}
