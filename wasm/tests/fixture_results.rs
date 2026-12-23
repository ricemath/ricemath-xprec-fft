//! The fixture results program: counts, line format, the list of exceptions, equal runs.

#[cfg(test)]
#[path = "../examples/fixture_results.rs"]
mod program;

/// Keeps `main` in use: the test runs the same code as the example.
const _: fn() -> std::process::ExitCode = program::main;

#[cfg(test)]
fn fixture_rows() -> usize {
    include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .skip(2)
        .filter(|l| !l.is_empty())
        .count()
}

#[test]
fn every_fixture_row_gives_one_line_and_the_end_line_counts_them() {
    let run = program::render().unwrap();
    assert!(run.failures.is_empty(), "{:?}", run.failures);
    let lines: Vec<&str> = run.text.lines().collect();
    let r_lines = lines.iter().filter(|l| l.starts_with("R\t")).count();
    assert_eq!(r_lines + program::EXCEPTIONS.len(), fixture_rows());
    let end = format!("END {r_lines}");
    assert_eq!(lines.last().copied(), Some(end.as_str()));
    assert_eq!(lines.len(), r_lines + 1);
}

#[test]
fn the_list_of_exceptions_is_exact() {
    // Every function of the fixture file has a public Rust function.
    let expected: &[(&str, &str)] = &[];
    assert_eq!(program::EXCEPTIONS, expected);
}

#[test]
fn each_line_has_eight_fields_and_a_known_shape() {
    let run = program::render().unwrap();
    for line in run.text.lines().filter(|l| l.starts_with("R\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 8, "{line}");
        assert!(["f64", "f32", "text"].contains(&f[1]), "{line}");
        assert!(f[2].parse::<usize>().is_ok(), "{line}");
        assert!(f[3].contains(':'), "{line}");
        assert!(f.iter().all(|x| !x.is_empty()), "{line}");
        assert_eq!(f[6], "0", "{line}");
        assert_eq!(f[7], "-", "{line}");
    }
}

#[test]
fn function_numbers_follow_the_sorted_names() {
    let run = program::render().unwrap();
    let mut seen = std::collections::BTreeMap::<String, String>::new();
    for line in run.text.lines().filter(|l| l.starts_with("R\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let name = f[3].split(':').next().unwrap().to_string();
        seen.insert(name, f[2].to_string());
    }
    assert_eq!(seen.len(), 11);
    for (i, (name, number)) in seen.iter().enumerate() {
        assert_eq!(*number, i.to_string(), "{name}");
    }
}

#[test]
fn two_runs_give_equal_text() {
    let a = program::render().unwrap();
    let b = program::render().unwrap();
    assert_eq!(a.text, b.text);
}
