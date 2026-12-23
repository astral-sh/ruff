use std::hash::{BuildHasher, RandomState};

use ruff_python_ast::comparable::ComparablePattern;
use ruff_python_ast::{Identifier, Pattern, PatternMatchMapping, PySourceType};
use ruff_python_parser::{parse_module, parse_unchecked_source};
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
    let cases = &parsed.syntax().body[0].as_match_stmt().unwrap().cases;
    for case in cases {
        assert!(case.pattern.is_wildcard());
    }
}

fn parse_pattern(source: &str) -> Pattern {
    let source = dedent(source);
    let mut module = parse_unchecked_source(&source, PySourceType::Python).into_syntax();
    let mut stmt = module.body.pop().unwrap().match_stmt().unwrap();
    stmt.cases.pop().unwrap().pattern
}

fn mapping_case(source: &str) -> PatternMatchMapping {
    parse_pattern(source).match_mapping().unwrap()
}

#[test]
fn empty_mapping() {
    let mapping = mapping_case(
        "
        match subject:
            case {}: ...
        ",
    );
    assert!(mapping.rest().is_none());
    assert!(mapping.find_rest().is_none());
}

#[test]
fn mapping_without_capture() {
    let mapping = mapping_case(
        "
        match subject:
            case {1: a, 2: b}: ...
        ",
    );
    assert!(mapping.rest().is_none());
    assert!(mapping.find_rest().is_none());
}

#[test]
fn mapping_with_trailing_comma_after_capture() {
    let mapping = mapping_case(
        "
        match subject:
            case {1: a, **only,}: ...
        ",
    );
    assert_eq!(mapping.rest().map(Identifier::as_str), Some("only"));
    assert_eq!(mapping.find_rest().map(Identifier::as_str), Some("only"));
}

#[test]
fn mapping_with_capture_between_pairs() {
    let mapping = mapping_case(
        "
        match subject:
            case {**first, 1: a, **last, 2: b, 3: c}: ...
        ",
    );
    assert!(mapping.rest().is_none());
    assert_eq!(mapping.find_rest().map(Identifier::as_str), Some("last"));
}

#[test]
fn key_pattern_pairs_skip_misplaced_and_final_captures() {
    let mapping = mapping_case(
        "
        match subject:
            case {'x': a, **first, 'y': b, **last}: ...
        ",
    );
    let pairs = mapping.key_pattern_pairs().map(|(key, pattern)| {
        (
            key.as_string_literal_expr().unwrap().value.to_str(),
            pattern.capture_name().unwrap().as_str(),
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
        ComparablePattern::from(&left),
        ComparablePattern::from(&right)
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
        ComparablePattern::from(&left),
        ComparablePattern::from(&right)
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
    let left = ComparablePattern::from(&left);
    let right = ComparablePattern::from(&right);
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
        ComparablePattern::from(&left),
        ComparablePattern::from(&right)
    );
}
