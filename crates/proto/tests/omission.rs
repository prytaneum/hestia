//! Drift guard: a field is omitted from the wire only when it is an `Option`.
//! The generated TypeScript types make an `Option` an optional key and declare
//! everything else present, so a list, string, number or flag skipped when
//! empty reaches the frontend as `undefined` — and a list throws the first time
//! it is iterated.

mod common;

#[test]
fn only_an_option_is_omitted_from_the_wire() {
    let mut violations = Vec::new();
    for (file, source) in common::sources() {
        for (number, line) in source.lines().enumerate() {
            if line.contains("skip_serializing_if") && !line.contains("Option::is_none") {
                violations.push(format!("  {file}:{}", number + 1));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "these fields are skipped when empty — send the empty value instead:\n{}",
        violations.join("\n")
    );
}
