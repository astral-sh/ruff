use ruff_python_ast::{Parameters, PySourceType};
use ruff_python_parser::parse_unchecked_source;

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
