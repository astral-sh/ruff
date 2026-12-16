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
}

#[test]
fn no_keyword_parameters() {
    let parameters = function_parameters("def f(p, /, *args, **kw): ...");
    assert!(parameters.iter_keywords().next().is_none());
}

#[test]
fn parameter_containing_annotation() {
    let parameters = function_parameters("def f(x, *args: Unpack[Ts], **kw): ...");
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
    let function = parsed.syntax().body[0].as_function_def_stmt().unwrap();
    let parameter = &function.parameters.items[0];
    assert_eq!(
        &source[parameter.range_without_default(parsed.tokens())],
        "x: (int)"
    );
}

#[test]
fn positional_parameter_after_kwargs() {
    let parameters = function_parameters("def f(**kw, x, *args, y): ...");
    assert_eq!(parameters.first_positional().unwrap().name(), "x");
    let keywords = parameters.iter_keywords().map(|p| p.name().as_str());
    assert_eq!(keywords.collect::<Vec<_>>(), ["x", "y"]);
    let written = parameters.iter().map(|p| p.name().as_str());
    let bound = parameters
        .iter_in_binding_order()
        .map(|p| p.name().as_str());
    assert_eq!(written.collect::<Vec<_>>(), ["kw", "x", "args", "y"]);
    assert_eq!(bound.collect::<Vec<_>>(), ["x", "args", "y", "kw"]);
}

#[test]
fn repeated_variadic_parameters() {
    let parameters = function_parameters("def f(*first, *second, **old, **last): ...");
    let written = parameters.iter().map(|p| p.name().as_str());
    let bound = parameters
        .iter_in_binding_order()
        .map(|p| p.name().as_str());
    assert_eq!(
        written.collect::<Vec<_>>(),
        ["first", "second", "old", "last"]
    );
    assert_eq!(bound.collect::<Vec<_>>(), ["first", "last"]);
    assert_eq!(parameters.len(), parameters.iter().count());
    assert!(parameters.includes("second"));
    assert!(parameters.includes("old"));
}
