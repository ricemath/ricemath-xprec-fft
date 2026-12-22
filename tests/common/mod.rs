//! The reader of the fixtures.

use core::fmt::Debug;
use core::str::FromStr;

/// One row of `tests/fixtures/values.tsv`.
#[derive(Debug)]
pub(crate) struct Row {
    /// The arguments.
    pub(crate) args: Vec<&'static str>,
    /// Empty, or the kind of the error.
    pub(crate) error: &'static str,
    /// The expected value.
    pub(crate) value: &'static str,
    /// The size for an error limit, or empty.
    pub(crate) scale: &'static str,
}

/// The rows of one function.
pub(crate) fn rows(function: &str) -> Vec<Row> {
    let text = include_str!("../fixtures/values.tsv");
    let found: Vec<Row> = text
        .lines()
        .skip(2)
        .filter_map(|line| {
            let c: Vec<&str> = line.split('\t').collect();
            (c[0] == function).then(|| Row {
                args: c[1].split(';').collect(),
                error: c[2],
                value: c[3],
                scale: c[4],
            })
        })
        .collect();
    assert!(!found.is_empty(), "no fixture rows for {function}");
    let whole = |r: &Row| !r.args.is_empty() && (r.error.is_empty() || r.value.is_empty());
    assert!(found.iter().all(|r| whole(r) && !r.scale.contains(';')));
    found
}

/// The items of a list with commas.
pub(crate) fn list<T: FromStr<Err: Debug>>(text: &str) -> Vec<T> {
    let items = text.split(',').filter(|t| !t.is_empty());
    items.map(|t| t.parse().unwrap()).collect()
}

/// Keeps `list` in use in a test file that has no lists.
const _: fn(&str) -> Vec<u8> = list::<u8>;
