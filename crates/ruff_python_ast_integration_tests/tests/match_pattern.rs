use std::hash::{BuildHasher, RandomState};

use ruff_python_ast::comparable::ComparablePattern;
use ruff_python_ast::{Identifier, Pattern, PatternMatchMapping, PySourceType, kind};
use ruff_python_parser::{Parsed, parse_module, parse_unchecked_source};
use ruff_python_trivia::textwrap::dedent;

#[test]
fn pattern_is_wildcard() {
    let source_code = r"
match subject:
    case _ as x: ...
    case _ | _: ...
    case _: ...
";
    let parsed = parse_module(source_code).unwrap();
    let cases = parsed.suite().at(0).as_match_stmt().unwrap().cases();
    for case in cases {
        assert!(case.pattern().is_wildcard());
    }
}

fn parse_pattern(source: &str) -> Parsed<kind::ModModule> {
    parse_unchecked_source(&dedent(source), PySourceType::Python)
}

fn pattern(parsed: &Parsed<kind::ModModule>) -> Pattern<'_> {
    parsed
        .suite()
        .at(0)
        .as_match_stmt()
        .unwrap()
        .cases()
        .at(0)
        .pattern()
}

fn mapping_case(parsed: &Parsed<kind::ModModule>) -> PatternMatchMapping<'_> {
    pattern(parsed).as_match_mapping().unwrap()
}

#[test]
fn empty_mapping() {
    let parsed = parse_pattern(
        "
        match subject:
            case {}: ...
        ",
    );
    let mapping = mapping_case(&parsed);
    assert!(mapping.rest().is_none());
    assert!(mapping.find_rest().is_none());
}

#[test]
fn mapping_without_capture() {
    let parsed = parse_pattern(
        "
        match subject:
            case {1: a, 2: b}: ...
        ",
    );
    let mapping = mapping_case(&parsed);
    assert!(mapping.rest().is_none());
    assert!(mapping.find_rest().is_none());
}

#[test]
fn mapping_with_trailing_comma_after_capture() {
    let parsed = parse_pattern(
        "
        match subject:
            case {1: a, **only,}: ...
        ",
    );
    let mapping = mapping_case(&parsed);
    assert_eq!(mapping.rest().map(Identifier::as_str), Some("only"));
    assert_eq!(mapping.find_rest().map(Identifier::as_str), Some("only"));
}

#[test]
fn mapping_with_capture_between_pairs() {
    let parsed = parse_pattern(
        "
        match subject:
            case {**first, 1: a, **last, 2: b, 3: c}: ...
        ",
    );
    let mapping = mapping_case(&parsed);
    assert!(mapping.rest().is_none());
    assert_eq!(mapping.find_rest().map(Identifier::as_str), Some("last"));
}

#[test]
fn key_pattern_pairs_skip_misplaced_and_final_captures() {
    let parsed = parse_pattern(
        "
        match subject:
            case {'x': a, **first, 'y': b, **last}: ...
        ",
    );
    let mapping = mapping_case(&parsed);
    let pairs = mapping.key_pattern_pairs().map(|(key, pattern)| {
        (
            key.as_string_literal_expr().unwrap().value().to_str(),
            pattern.classify().capture_name().unwrap().as_str(),
        )
    });
    assert_eq!(pairs.collect::<Vec<_>>(), [("x", "a"), ("y", "b")]);
    assert_eq!(mapping.rest().map(Identifier::as_str), Some("last"));
    assert_eq!(mapping.find_rest().map(Identifier::as_str), Some("last"));
}

#[test]
fn mapping_comparison_preserves_capture_position() {
    let left = parse_pattern(
        "
        match subject:
            case {'a': a, **rest}: ...
        ",
    );
    let right = parse_pattern(
        "
        match subject:
            case {**rest, 'a': a}: ...
        ",
    );
    assert_ne!(
        ComparablePattern::from(pattern(&left)),
        ComparablePattern::from(pattern(&right))
    );
}

#[test]
fn mapping_comparison_preserves_earlier_capture_names() {
    let left = parse_pattern(
        "
        match subject:
            case {**rest, 'a': a, **rest}: ...
        ",
    );
    let right = parse_pattern(
        "
        match subject:
            case {**other, 'a': a, **rest}: ...
        ",
    );
    assert_ne!(
        ComparablePattern::from(pattern(&left)),
        ComparablePattern::from(pattern(&right))
    );
}

#[test]
fn mapping_comparison_ignores_spacing() {
    let left = parse_pattern(
        "
        match subject:
            case {**rest, 'a': a}: ...
        ",
    );
    let right = parse_pattern(
        "
        match subject:
            case { **rest, 'a': a }: ...
        ",
    );
    let left = ComparablePattern::from(pattern(&left));
    let right = ComparablePattern::from(pattern(&right));
    assert_eq!(left, right);
    let hasher = RandomState::new();
    assert_eq!(hasher.hash_one(left), hasher.hash_one(right));
}

#[test]
fn class_pattern_comparison_preserves_keyword_position() {
    let left = parse_pattern(
        "
        match subject:
            case Point(x, y=1): ...
        ",
    );
    let right = parse_pattern(
        "
        match subject:
            case Point(y=1, x): ...
        ",
    );
    assert_ne!(
        ComparablePattern::from(pattern(&left)),
        ComparablePattern::from(pattern(&right))
    );
}
