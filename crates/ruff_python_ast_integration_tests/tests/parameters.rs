use ruff_python_ast::{Parameters, PySourceType};
use ruff_python_parser::parse_unchecked_source;
use ruff_text_size::{Ranged, TextRange};

fn function_parameters(source: &str) -> Parameters {
    let mut module = parse_unchecked_source(source, PySourceType::Python).into_syntax();
    *module
        .body
        .pop()
        .unwrap()
        .function_def_stmt()
        .unwrap()
        .parameters
}

#[test]
fn positional_and_keyword_parameters() {
    let parameters = function_parameters("def f(p, /, x, *args, y, **kw): ...");
    let positionals = parameters.iter_positionals().map(|p| p.name().as_str());
    let keywords = parameters.iter_keywords().map(|p| p.name().as_str());
    assert_eq!(positionals.collect::<Vec<_>>(), ["p", "x"]);
    assert_eq!(keywords.collect::<Vec<_>>(), ["x", "y"]);
    assert_eq!(parameters.last_kwarg().unwrap().name(), "kw");
}

#[test]
fn split_variadic_after_partial_iteration() {
    let parameters = function_parameters("def f(x, *args, y, **kwargs): ...");
    let mut params = parameters.split_variadic();
    assert_eq!(params.next().unwrap().name(), "x");

    let (vararg, kwarg) = params.into_variadics();
    assert_eq!(vararg.unwrap().name(), "args");
    assert_eq!(kwarg.unwrap().name(), "kwargs");
}

#[test]
fn parameter_lookup_by_name() {
    let parameters = function_parameters("def f(x, /, *args, **kw): ...");

    assert_eq!(parameters.find("x"), parameters.first_positional());
    assert_eq!(parameters.find("args"), parameters.first_vararg());
    assert_eq!(parameters.find("kw"), parameters.last_kwarg());

    assert!(parameters.find_non_variadic("x").is_some());
    assert!(parameters.find_non_variadic("args").is_none());
    assert!(parameters.find_non_variadic("kw").is_none());
}

#[test]
fn parameter_containing_annotation() {
    let parameters = function_parameters("def f(x, *args: Unpack[Ts], **kw): ...");
    let args = parameters.first_vararg().unwrap();
    let annotation = args.annotation().unwrap();
    let item = parameters.parameter_containing(annotation.range()).unwrap();
    assert_eq!(item, args);

    let x = parameters.first_positional().unwrap();
    let gap = TextRange::new(x.end(), args.start());
    assert!(parameters.parameter_containing(gap).is_none());
}

#[test]
fn range_excludes_equal_when_default_is_missing() {
    let source = "def f(x: (int) =): ...";
    let parsed = parse_unchecked_source(source, PySourceType::Python);
    let function = parsed.syntax().body[0].as_function_def_stmt().unwrap();
    let parameter = &function.parameters.items[0];
    assert_eq!(
        &source[parameter.range_without_default(parsed.tokens())],
        "x: (int)"
    );
}

#[test]
fn positional_parameters_after_kwargs() {
    let parameters = function_parameters("def f(**kw, p, /, x, *args, y): ...");
    assert_eq!(parameters.first_vararg().unwrap().name(), "args");
    assert_eq!(parameters.last_kwarg().unwrap().name(), "kw");
    assert_eq!(parameters.first_in_binding_order().unwrap().name(), "p");
    assert!(parameters.any_positional_only());
    let keywords = parameters.iter_keywords().map(|p| p.name().as_str());
    assert_eq!(keywords.collect::<Vec<_>>(), ["x", "y"]);
    let written = parameters.iter().map(|p| p.name().as_str());
    let bound = parameters
        .iter_in_binding_order_with_indices()
        .map(|(index, p)| (index, p.name().as_str()));
    assert_eq!(written.collect::<Vec<_>>(), ["kw", "p", "x", "args", "y"]);
    assert_eq!(
        bound.collect::<Vec<_>>(),
        [(1, "p"), (2, "x"), (3, "args"), (4, "y"), (0, "kw")]
    );
}

#[test]
fn first_non_variadic_can_be_keyword_only() {
    let parameters = function_parameters("def f(*args, x, **kwargs): ...");
    assert_eq!(parameters.first_in_binding_order().unwrap().name(), "args");
    assert!(parameters.first_positional().is_none());
    assert_eq!(parameters.first_non_variadic().unwrap().name(), "x");
}

#[test]
fn recovered_defaults_and_annotations_in_source_order() {
    let source = "def f(**kwargs: A=a, *args: B=b, x: C=c): ...";
    let parameters = function_parameters(source);
    let defaults = parameters.iter_defaults().map(|expr| &source[expr.range()]);
    let annotations = parameters
        .iter_annotations()
        .map(|expr| &source[expr.range()]);
    assert_eq!(defaults.collect::<Vec<_>>(), ["a", "b", "c"]);
    assert_eq!(annotations.collect::<Vec<_>>(), ["A", "B", "C"]);
}

#[test]
fn repeated_variadic_parameters() {
    let parameters = function_parameters("def f(*first, *second, **old, **last): ...");
    let written = parameters.iter().map(|p| p.name().as_str());
    let bound = parameters
        .iter_in_binding_order_with_indices()
        .map(|(index, p)| (index, p.name().as_str()));
    assert_eq!(
        written.collect::<Vec<_>>(),
        ["first", "second", "old", "last"]
    );
    assert_eq!(bound.collect::<Vec<_>>(), [(0, "first"), (3, "last")]);
    assert!(parameters.find("second").is_some());
    assert!(parameters.find("old").is_some());
    assert!(parameters.split_variadic().next().is_none());

    let (vararg, kwarg) = parameters.variadics();
    assert_eq!(vararg, parameters.first_vararg());
    assert_eq!(kwarg, parameters.last_kwarg());
    assert_eq!(vararg.unwrap().name(), "first");
    assert_eq!(kwarg.unwrap().name(), "last");
}
