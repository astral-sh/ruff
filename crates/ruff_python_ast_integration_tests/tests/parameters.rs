use ruff_python_ast::{Parameter, Parameters, PySourceType};
use ruff_python_parser::parse_unchecked_source;
use ruff_text_size::{Ranged, TextRange};

fn function_parameters(source: &str) -> Parameters {
    let mut body = parse_unchecked_source(source, PySourceType::Python).into_suite();
    *body.pop().unwrap().function_def_stmt().unwrap().parameters
}

fn names<'a>(parameters: impl Iterator<Item = &'a Parameter>) -> Vec<&'a str> {
    parameters.map(|p| p.name().as_str()).collect()
}

#[test]
fn positional_and_keyword_parameters() {
    let parameters = function_parameters("def f(p, /, x, *args, y, **kw): ...");

    assert_eq!(names(parameters.iter_positionals()), ["p", "x"]);
    assert_eq!(names(parameters.iter_keywords()), ["x", "y"]);
}

#[test]
fn misplaced_kwargs_do_not_hide_later_parameters() {
    let parameters = function_parameters("def f(**kw, p, /, x, *args, y): ...");

    assert!(parameters.any_positional_only());
    assert_eq!(names(parameters.iter_keywords()), ["x", "y"]);
    assert_eq!(parameters.first_vararg().unwrap().name(), "args");
    assert_eq!(parameters.last_kwarg().unwrap().name(), "kw");
}

#[test]
fn first_non_variadic_can_be_keyword_only() {
    let parameters = function_parameters("def f(*args, x, **kwargs): ...");

    assert!(parameters.first_positional().is_none());
    assert_eq!(parameters.first_non_variadic().unwrap().name(), "x");
    assert_eq!(parameters.first_in_binding_order().unwrap().name(), "args");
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
fn variadics_use_first_vararg_and_last_kwarg() {
    let parameters = function_parameters("def f(*a, *b, **c, **d): ...");
    let (vararg, kwarg) = parameters.variadics();

    assert_eq!(vararg.unwrap().name(), "a");
    assert_eq!(kwarg.unwrap().name(), "d");
    assert_eq!(parameters.first_vararg(), vararg);
    assert_eq!(parameters.last_kwarg(), kwarg);
    assert!(parameters.split_variadic().next().is_none());
}

#[test]
fn find_includes_repeated_variadics() {
    let parameters = function_parameters("def f(x, /, *args, *other, **old, **kw): ...");

    assert_eq!(parameters.find("x").unwrap().name(), "x");
    assert!(parameters.find("other").is_some());
    assert!(parameters.find("old").is_some());

    assert!(parameters.find_non_variadic("x").is_some());
    assert!(parameters.find_non_variadic("args").is_none());
    assert!(parameters.find_non_variadic("kw").is_none());
}

#[test]
fn parameter_containing_annotation() {
    let parameters = function_parameters("def f(x, *args: Unpack[Ts], **kw): ...");
    let args = parameters.first_vararg().unwrap();
    let annotation = args.annotation().unwrap().range();
    assert_eq!(parameters.parameter_containing(annotation), Some(args));

    let x = parameters.first_positional().unwrap();
    let gap = TextRange::new(x.end(), args.start());
    assert!(parameters.parameter_containing(gap).is_none());
}

#[test]
fn parameter_containing_last_default() {
    let parameters = function_parameters("def f(a, b, c, d, e, f, g, h, i=42): ...");
    let last = parameters.items.last().unwrap();
    let default = last.default().unwrap().range();
    assert_eq!(parameters.parameter_containing(default), Some(last));
    assert!(parameters.parameter_containing(parameters.range).is_none());
}

#[test]
fn range_excludes_equal_when_default_is_missing() {
    let source = "def f(x: (int) =): ...";
    let parsed = parse_unchecked_source(source, PySourceType::Python);
    let function = parsed.suite()[0].as_function_def_stmt().unwrap();
    let parameter = &function.parameters.items[0];
    assert_eq!(
        &source[parameter.range_without_default(parsed.tokens())],
        "x: (int)"
    );
}

fn binding_order(parameters: &Parameters) -> Vec<(usize, &str)> {
    parameters
        .iter_in_binding_order_with_indices()
        .map(|(index, p)| (index, p.name().as_str()))
        .collect()
}

#[test]
fn binding_order_preserves_source_indices() {
    let parameters = function_parameters("def f(**kw, p, /, x, *args, y): ...");

    assert_eq!(names(parameters.iter()), ["kw", "p", "x", "args", "y"]);
    assert_eq!(parameters.first_in_binding_order().unwrap().name(), "p");
    assert_eq!(
        binding_order(&parameters),
        [(1, "p"), (2, "x"), (3, "args"), (4, "y"), (0, "kw")]
    );
}

#[test]
fn binding_order_skips_repeated_variadics() {
    let parameters = function_parameters("def f(*a, *b, **c, **d): ...");

    assert_eq!(names(parameters.iter()), ["a", "b", "c", "d"]);
    assert_eq!(binding_order(&parameters), [(0, "a"), (3, "d")]);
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
