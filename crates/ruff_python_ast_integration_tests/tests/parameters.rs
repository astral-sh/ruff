use ruff_python_ast::{Parameters, PySourceType, kind};
use ruff_python_parser::{Parsed, parse_unchecked_source};
use ruff_text_size::{Ranged, TextRange};

fn function_parameters(module: &Parsed<kind::ModModule>) -> Parameters<'_> {
    module
        .suite()
        .at(0)
        .as_function_def_stmt()
        .unwrap()
        .parameters()
}

#[test]
fn positional_and_keyword_parameters() {
    let parsed =
        parse_unchecked_source("def f(p, /, x, *args, y, **kw): ...", PySourceType::Python);
    let parameters = function_parameters(&parsed);
    let positionals = parameters.iter_positionals().map(|p| p.name().as_str());
    let keywords = parameters.iter_keywords().map(|p| p.name().as_str());
    assert_eq!(positionals.collect::<Vec<_>>(), ["p", "x"]);
    assert_eq!(keywords.collect::<Vec<_>>(), ["x", "y"]);
}

#[test]
fn parameter_containing_annotation() {
    let parsed = parse_unchecked_source(
        "def f(x, *args: Unpack[Ts], **kw): ...",
        PySourceType::Python,
    );
    let parameters = function_parameters(&parsed);
    let args = parameters.vararg().unwrap();
    let annotation = args.annotation().unwrap();
    let item = parameters.item_containing(annotation.range()).unwrap();
    assert_eq!(item, args);

    let x = parameters.first_positional().unwrap();
    let gap = TextRange::new(x.end(), args.start());
    assert!(parameters.item_containing(gap).is_none());
}

#[test]
fn range_excludes_equal_when_default_is_missing() {
    let source = "def f(x: (int) =): ...";
    let parsed = parse_unchecked_source(source, PySourceType::Python);
    let parameter = function_parameters(&parsed).items().at(0);
    assert_eq!(
        &source[parameter.range_without_default(parsed.tokens())],
        "x: (int)"
    );
}

#[test]
fn positional_parameters_after_kwargs() {
    let parsed =
        parse_unchecked_source("def f(**kw, p, /, x, *args, y): ...", PySourceType::Python);
    let parameters = function_parameters(&parsed);
    assert!(parameters.has_positional_only());
    let keywords = parameters.iter_keywords().map(|p| p.name().as_str());
    assert_eq!(keywords.collect::<Vec<_>>(), ["x", "y"]);
    let written = parameters.iter().map(|p| p.name().as_str());
    let bound = parameters
        .iter_in_binding_order()
        .map(|p| p.name().as_str());
    assert_eq!(written.collect::<Vec<_>>(), ["kw", "p", "x", "args", "y"]);
    assert_eq!(bound.collect::<Vec<_>>(), ["p", "x", "args", "y", "kw"]);
}

#[test]
fn first_non_variadic_can_be_keyword_only() {
    let parsed = parse_unchecked_source("def f(*args, x, **kwargs): ...", PySourceType::Python);
    let parameters = function_parameters(&parsed);
    assert!(parameters.first_positional().is_none());
    assert_eq!(parameters.first_non_variadic().unwrap().name(), "x");
}

#[test]
fn recovered_defaults_and_annotations_in_source_order() {
    let source = "def f(**kwargs: A=a, *args: B=b, x: C=c): ...";
    let parsed = parse_unchecked_source(source, PySourceType::Python);
    let parameters = function_parameters(&parsed);
    let defaults = parameters.iter_defaults().map(|expr| &source[expr.range()]);
    let annotations = parameters
        .iter_annotations()
        .map(|expr| &source[expr.range()]);
    assert_eq!(defaults.collect::<Vec<_>>(), ["a", "b", "c"]);
    assert_eq!(annotations.collect::<Vec<_>>(), ["A", "B", "C"]);
}

#[test]
fn repeated_variadic_parameters() {
    let parsed = parse_unchecked_source(
        "def f(*first, *second, **old, **last): ...",
        PySourceType::Python,
    );
    let parameters = function_parameters(&parsed);
    let written = parameters.iter().map(|p| p.name().as_str());
    let bound = parameters
        .iter_in_binding_order()
        .map(|p| p.name().as_str());
    assert_eq!(
        written.collect::<Vec<_>>(),
        ["first", "second", "old", "last"]
    );
    assert_eq!(bound.collect::<Vec<_>>(), ["first", "last"]);
    assert!(parameters.includes("second"));
    assert!(parameters.includes("old"));
}
