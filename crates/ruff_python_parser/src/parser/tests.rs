use std::hash::{BuildHasher, RandomState};

use ruff_python_ast::comparable::{ComparableExpr, ComparableStmt};
use ruff_python_ast::token::TokenKind;
use ruff_python_ast::{self as ast, IpyEscapeKind, Number};
use ruff_python_ast::{AstNode as _, ParameterKind};
use ruff_text_size::{Ranged, TextLen, TextRange, TextSize};

use crate::{
    InterpolatedStringErrorType, LexicalErrorType, Mode, ParseError, ParseErrorType, ParseOptions,
    parse, parse_cells_unchecked, parse_expression, parse_module, parse_unchecked,
};

#[test]
fn yield_recovery_reports_errors_in_source_order() {
    let source = "def f():\n    yield if flag\n";
    let parsed = parse_unchecked(source, ParseOptions::from(Mode::Module));

    assert!(
        matches!(
            parsed.errors(),
            [
                ParseError {
                    error: ParseErrorType::UnparenthesizedYieldExpression,
                    location: yield_range,
                },
                ParseError {
                    error: ParseErrorType::ExpectedToken {
                        expected: TokenKind::Else,
                        ..
                    },
                    location: else_range,
                },
            ] if yield_range.start() < else_range.start()
        ),
        "{:?}",
        parsed.errors()
    );
}

#[test]
fn test_modes() {
    let source = "a[0][1][2][3][4]";

    assert!(parse(source, ParseOptions::from(Mode::Expression)).is_ok());
    assert!(parse(source, ParseOptions::from(Mode::Module)).is_ok());
}

#[test]
fn test_expr_mode_invalid_syntax1() {
    let source = "first second";
    let error = parse_expression(source).unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn test_expr_mode_invalid_syntax2() {
    let source = r"first

second
";
    let error = parse_expression(source).unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn test_expr_mode_invalid_syntax3() {
    let source = r"first

second

third
";
    let error = parse_expression(source).unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn test_expr_mode_valid_syntax() {
    let source = "first

";
    let parsed = parse_expression(source).unwrap();

    insta::assert_debug_snapshot!(parsed.expr());
}

#[test]
fn test_unicode_aliases() {
    // https://github.com/RustPython/RustPython/issues/4566
    let source = r#"x = "\N{BACKSPACE}another cool trick""#;
    let parsed = parse_module(source).unwrap();
    let suite = parsed.suite();

    insta::assert_debug_snapshot!(suite);
}

#[test]
fn nfkc_normalizes_names() {
    let parsed = parse_expression("𝒞").unwrap();
    let ast::ExprKind::Name(name) = parsed.expr().classify() else {
        panic!("expected name expression, got {:?}", parsed.expr());
    };

    assert_eq!(name.id().as_str(), "C");
}

#[test]
fn nfkc_normalizes_dotted_names() {
    let parsed = parse_module("import 𝒞.𝒟").unwrap();
    let [stmt] = parsed.suite().as_array().unwrap();
    let [alias] = stmt.as_import_stmt().unwrap().names().as_array().unwrap();

    assert_eq!(alias.name().id(), "C.D");
}
#[test]
fn postfix_operations_clear_parenthesized_flag() {
    let is_parenthesized = |source| {
        let mut parser = super::Parser::new(source, ParseOptions::from(Mode::Expression));
        let parsed = parser.parse_conditional_expression_or_higher();
        parsed.is_parenthesized
    };

    assert!(!is_parenthesized("(x).attr"));
    assert!(!is_parenthesized("(x)[0]"));
    assert!(!is_parenthesized("(x)()"));
}

#[test]
fn number_values() {
    let big: ast::Int = "123456789123456789123456789123456789".parse().unwrap();
    let cases = [
        ("1E400", Number::Float(f64::INFINITY)),
        (
            "1E400J",
            Number::Complex {
                real: 0.0,
                imag: f64::INFINITY,
            },
        ),
        (
            "123_456_789_123_456_789_123_456_789_123_456_789",
            Number::Int(big.as_borrowed()),
        ),
        (
            "000_123_456_789_123_456_789_123_456_789_123_456_789J",
            Number::Complex {
                real: 0.0,
                imag: 1.234_567_891_234_567_8e35,
            },
        ),
    ];

    for (source, expected) in cases {
        let parsed = parse_expression(source).unwrap();
        let ast::ExprKind::NumberLiteral(number) = parsed.expr().classify() else {
            panic!(
                "expected number expression for {source:?}, got {:?}",
                parsed.expr()
            );
        };

        assert_eq!(number.value(), expected, "source: {source:?}");
    }
}

#[test]
fn malformed_radix_literals() {
    for source in ["0x", "0o", "0b", "0x_", "0x__1"] {
        assert!(parse_expression(source).is_err(), "source: {source:?}");
    }
}

#[test]
fn interpolated_string_escaped_brace_values() {
    let cases = [
        (r"f'\{{1}}'", r"\{1}"),
        (r"f'\}}'", r"\}"),
        (r"f'\\{{1}}'", r"\{1}"),
        (r"f'\\\{{1}}'", r"\\{1}"),
        (r"t'\{{1}}'", r"\{1}"),
        (r"t'\}}'", r"\}"),
        (r"t'\\{{1}}'", r"\{1}"),
        (r"t'\\\{{1}}'", r"\\{1}"),
        (r"rf'\{{1}}'", r"\{1}"),
        (r"rt'\{{1}}'", r"\{1}"),
    ];

    for (source, expected) in cases {
        let parsed = parse_expression(source).unwrap();
        let elements = match parsed.expr().classify() {
            ast::ExprKind::FString(string) => string.as_single_part_fstring().unwrap().elements(),
            ast::ExprKind::TString(string) => string.as_single_part_tstring().unwrap().elements(),
            expression => panic!("expected interpolated string for {source:?}, got {expression:?}"),
        };
        let Some([ast::InterpolatedStringElementKind::Literal(literal)]) =
            elements.as_array().map(|[node]| [node.classify()])
        else {
            panic!("expected one literal element for {source:?}");
        };

        assert_eq!(literal.value(), expected, "source: {source:?}");
    }
}

#[test]
fn ipython_escape_command_values() {
    let cases = [
        ("?foo?", IpyEscapeKind::Help, "foo"),
        ("??   foo?", IpyEscapeKind::Help, "foo"),
        ("??   foo  ?", IpyEscapeKind::Help2, "   foo  ?"),
        ("?foo??", IpyEscapeKind::Help2, "foo"),
        ("%foo?", IpyEscapeKind::Help, "%foo"),
        ("%foo??", IpyEscapeKind::Help2, "%foo"),
        ("%%foo???", IpyEscapeKind::Magic2, "foo???"),
        ("!pwd?", IpyEscapeKind::Shell, "pwd?"),
        ("?? \\\n    foo?", IpyEscapeKind::Help, "foo"),
        ("?? \\\r    foo?", IpyEscapeKind::Help, "foo"),
        ("?? \\\r\n    foo?", IpyEscapeKind::Help, "foo"),
    ];

    for (source, expected_kind, expected_value) in cases {
        let parsed = parse(source, ParseOptions::from(Mode::Ipython))
            .unwrap()
            .try_into_module()
            .unwrap();
        let [stmt] = parsed.suite().as_array().unwrap();
        let command = stmt.as_ipy_escape_command_stmt().unwrap();

        assert_eq!(command.kind(), expected_kind, "source: {source:?}");
        assert_eq!(command.value(), expected_value, "source: {source:?}");
    }
}

#[test]
fn ipython_escape_command_expression_values() {
    let cases = [
        ("x = !!foo", IpyEscapeKind::Shell, "!foo"),
        ("x = %%foo", IpyEscapeKind::Magic, "%foo"),
    ];

    for (source, expected_kind, expected_value) in cases {
        let parsed = parse(source, ParseOptions::from(Mode::Ipython))
            .unwrap()
            .try_into_module()
            .unwrap();
        let [stmt] = parsed.suite().as_array().unwrap();
        let value = stmt.as_assign_stmt().unwrap().value();
        let command = value.as_ipy_escape_command_expr().unwrap();

        assert_eq!(command.kind(), expected_kind, "source: {source:?}");
        assert_eq!(command.value(), expected_value, "source: {source:?}");
    }
}

#[test]
fn test_ipython_escape_commands() {
    let parsed = parse(
        r"
# Normal Python code
(
    a
    %
    b
)

# Dynamic object info
??a.foo
?a.foo
?a.foo?
??a.foo()??

# Line magic
%timeit a = b
%timeit foo(b) % 3
%alias showPath pwd && ls -a
%timeit a =\
  foo(b); b = 2
%matplotlib --inline
%matplotlib \
    --inline

# System shell access
!pwd && ls -a | sed 's/^/\    /'
!pwd \
  && ls -a | sed 's/^/\\    /'
!!cd /Users/foo/Library/Application\ Support/

# Let's add some Python code to make sure that earlier escapes were handled
# correctly and that we didn't consume any of the following code as a result
# of the escapes.
def foo():
    return (
        a
        !=
        b
    )

# Transforms into `foo(..)`
/foo 1 2
;foo 1 2
,foo 1 2

# Indented escape commands
for a in range(5):
    !ls

p1 = !pwd
p2: str = !pwd
foo = %foo \
    bar
bar = %foo?
baz = !pwd?

% foo
foo = %foo  # comment

# Help end line magics
foo?
foo.bar??
foo.bar.baz?
foo[0]??
foo[0][1]?
foo.bar[0].baz[1]??
foo.bar[0].baz[2].egg??
"
        .trim(),
        ParseOptions::from(Mode::Ipython),
    )
    .unwrap();
    insta::assert_debug_snapshot!(parsed.syntax());
}

#[test]
fn re_lexing_preserves_implicit_parentheses() {
    let source = "f\"{x\n";
    let parsed = parse_unchecked(source, ParseOptions::from(Mode::ParenthesizedExpression));

    // At EOF the lexer has already popped the f-string and restored the initial nesting
    // level. Re-lexing the newline would discard the missing-quote error.
    assert!(
        parsed
            .tokens()
            .iter()
            .any(|token| token.kind() == TokenKind::NonLogicalNewline)
    );
    assert_eq!(
        parsed.errors(),
        [ParseError {
            error: ParseErrorType::Lexical(LexicalErrorType::FStringError(
                InterpolatedStringErrorType::UnterminatedString,
            )),
            location: TextRange::empty(source.text_len()),
        }]
    );
}

#[test]
fn re_lexing_discards_stale_string_errors() {
    // Let the parser trigger re-lexing, then inspect the lexer errors before the merge.
    let lex_errors = |source: &str| {
        let mut parser = super::Parser::new(source, ParseOptions::from(Mode::Module));
        parser.parse_module();
        let (_, errors) = parser.tokens.finish();
        errors
    };

    // After recovery, `'abc` is part of the triple-quoted f-string.
    let source = r#"f"""{x
'abc
""""#;
    insta::assert_debug_snapshot!(lex_errors(source), @"[]");

    // Here the f-string ends at the newline. The lexer sees `'abc` twice
    // but should only report the unclosed string once.
    let source = r#"f"{x
'abc"#;
    insta::assert_debug_snapshot!(lex_errors(source), @"
    [
        LexicalError {
            error: FStringError(
                UnterminatedString,
            ),
            location: 4..4,
        },
        LexicalError {
            error: UnclosedStringError,
            location: 5..9,
        },
    ]
    ");
}

#[test]
fn test_fstring_expr_inner_line_continuation_and_t_string() {
    let source = r#"f'{\t"i}'"#;

    let parsed = parse_expression(source);

    let error = parsed.unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn test_fstring_expr_inner_line_continuation_newline_t_string() {
    let source = r#"f'{\
t"i}'"#;

    let parsed = parse_expression(source);

    let error = parsed.unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn test_tstring_fstring_middle() {
    let source = "t'{:{F'{\0}F";
    let parsed = parse_expression(source);

    let error = parsed.unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn test_tstring_fstring_middle_fuzzer() {
    let source = "A1[A\u{c}\0:+,>1t'{:f\0:{f\"f\0:\0{fm\0:{f:\u{10}\0\0\0:bb\0{@f>f\u{1}'\0f";
    let parsed = parse_expression(source);

    let error = parsed.unwrap_err();

    insta::assert_debug_snapshot!(error);
}

#[test]
fn normal_python_unaffected() {
    let src = format!("x = {}1{}", "(".repeat(50), ")".repeat(50));
    parse_module(&src).unwrap();
}

/// The module range of a cell-wise parse matches a whole-source parse, so that offsets in the
/// notebook's trailing newline (for example, past the end of an empty last cell) are inside it.
#[test]
fn cells_module_range_spans_source() {
    // Two cells, `x = 1` and an empty one, each followed by a `\n` separator.
    let source = "x = 1\n\n";
    let ranges = [
        TextRange::new(TextSize::new(0), TextSize::new(5)),
        TextRange::empty(TextSize::new(6)),
    ];

    let parsed = parse_cells_unchecked(source, ranges, &ParseOptions::from(Mode::Ipython));

    assert_eq!(
        parsed.syntax().range(),
        parse_module(source).unwrap().syntax().range()
    );
}

#[cfg(all(
    feature = "stacker",
    any(target_os = "linux", target_os = "macos", target_os = "windows")
))]
mod stack_growth {

    use std::assert_matches;

    use crate::{Mode, ParseOptions, parse_module};

    // Keep recursive ASTs shallow enough for Windows's 1 MiB test-thread stacks.
    const RECURSIVE_AST_TEST_DEPTH: usize = 1_000;

    #[test]
    fn nested_parens_grow_stack() {
        let src = format!("{}1{}", "(".repeat(1_000), ")".repeat(1_000));
        let parsed = stacker::grow(32 * 1024, || parse_module(&src));
        assert!(parsed.is_ok());
    }

    #[test]
    fn deep_nesting_preserves_surrounding_statements() {
        let src = format!(
            "before = 1\n{}1{}\nafter = 2\n",
            "(".repeat(1_000),
            ")".repeat(1_000),
        );
        let parsed = parse_module(&src).unwrap();

        assert_matches!(
            parsed
                .suite()
                .first()
                .map(ruff_python_ast::Stmt::is_assign_stmt),
            Some(true)
        );
        assert_matches!(
            parsed
                .suite()
                .last()
                .map(ruff_python_ast::Stmt::is_assign_stmt),
            Some(true)
        );
    }

    #[test]
    fn nested_def_blocks_grow_stack() {
        // Each nested function crosses the suite boundary where the parser rechecks the stack.
        let depth = RECURSIVE_AST_TEST_DEPTH;
        let mut src = String::new();
        for i in 0..depth {
            src.push_str(&"\t".repeat(i));
            src.push_str("def f():\n");
        }
        src.push_str(&"\t".repeat(depth));
        src.push_str("pass\n");
        parse_module(&src).unwrap();
    }

    #[test]
    fn nested_lists_grow_stack() {
        let src = format!("{}1{}", "[".repeat(1_000), "]".repeat(1_000));
        parse_module(&src).unwrap();
    }

    #[test]
    fn nested_calls_grow_stack() {
        let src = format!("x = {}1{}", "f(".repeat(1_000), ")".repeat(1_000));
        parse_module(&src).unwrap();
    }

    #[test]
    fn nested_subscripts_grow_stack() {
        let src = format!("x = {}1{}", "a[".repeat(1_000), "]".repeat(1_000));
        parse_module(&src).unwrap();
    }

    #[test]
    fn nested_match_patterns_grow_stack() {
        // Deeply parenthesised match patterns — exercises pattern-parsing
        // instrumentation in addition to statement / expression paths.
        let mut src = String::from("match x:\n case ");
        for _ in 0..600 {
            src.push('(');
        }
        src.push('y');
        for _ in 0..600 {
            src.push(')');
        }
        src.push_str(": pass\n");
        parse_module(&src).unwrap();
    }

    #[test]
    fn nested_invalid_mapping_pattern_keys_grow_stack() {
        let depth = 512;
        let src = format!(
            "match value:\n    case {}0{}:\n        pass\n",
            "{".repeat(depth),
            ": 0}".repeat(depth)
        );
        let parsed = crate::parse_unchecked(&src, ParseOptions::from(Mode::Module));
        assert!(!parsed.errors().is_empty());
    }

    #[test]
    fn binary_paren_interplay_grows_stack() {
        // `1+(1+(1+(1+...)))` — each level alternates a binary operator and a
        // parenthesised sub-expression, exactly like the pattern described in
        // the tracking issue.
        let depth = RECURSIVE_AST_TEST_DEPTH;
        let mut src = String::new();
        for _ in 0..depth {
            src.push_str("1+(");
        }
        src.push('1');
        for _ in 0..depth {
            src.push(')');
        }
        parse_module(&src).unwrap();
    }

    #[test]
    fn right_assoc_pow_chain_grows_stack() {
        // `1**1**1**...**1` — `**` is right-associative, so the right operand
        // is parsed by a recursive `parse_binary_expression_or_higher` call
        // *without* any intervening parentheses or atom nesting. This exercises
        // the binary-expression recursion path directly, unlike the
        // `1+(1+(...))` interplay test which recurses through parenthesised
        // atoms.
        let depth = RECURSIVE_AST_TEST_DEPTH;
        let mut src = String::with_capacity(depth * 3 + 1);
        for _ in 0..depth {
            src.push_str("1**");
        }
        src.push('1');
        parse_module(&src).unwrap();
    }

    #[test]
    fn ternary_else_chain_grows_stack() {
        // `1 if 1 else 1 if 1 else ...` — the `else` operand recurses at the
        // conditional layer (`parse_if_expression` -> `orelse`), which is not
        // covered by the binary-expression guard.
        let depth = RECURSIVE_AST_TEST_DEPTH;
        let mut src = String::with_capacity(depth * 12 + 1);
        for _ in 0..depth {
            src.push_str("1 if 1 else ");
        }
        src.push('1');
        parse_module(&src).unwrap();
    }

    #[test]
    fn nested_lambda_chain_grows_stack() {
        // `lambda: lambda: lambda: ...` — the lambda body recurses at the
        // conditional layer (`parse_lambda_expr` -> body), bypassing the
        // binary-expression guard entirely.
        let depth = RECURSIVE_AST_TEST_DEPTH;
        let mut src = String::from("x = ");
        for _ in 0..depth {
            src.push_str("lambda: ");
        }
        src.push('1');
        parse_module(&src).unwrap();
    }

    #[test]
    fn invalid_async_chain_grows_stack() {
        let source = format!("{}x = 1\n", "async ".repeat(5_000));
        let parsed = crate::parse_unchecked(&source, ParseOptions::from(Mode::Module));
        assert!(!parsed.errors().is_empty());
    }

    #[test]
    fn nested_unary_chains_grow_stack() {
        let depth = 300;
        let source = format!("{}1\n", "-~+".repeat(depth));
        parse_module(&source).unwrap();

        let source = format!("{}True\n", "not ".repeat(depth));
        parse_module(&source).unwrap();
    }
}

#[test]
fn recovered_parameter_kinds() {
    let source = "def f(p, /, x, **kw, *args, y): pass";
    let parsed = parse_unchecked(source, ParseOptions::from(Mode::Module))
        .try_into_module()
        .unwrap();
    let [stmt] = parsed.suite().as_array().unwrap();
    let parameters = stmt.as_function_def_stmt().unwrap().parameters();
    let expected = [
        ParameterKind::PositionalOnly,
        ParameterKind::PositionalOrKeyword,
        ParameterKind::Kwarg,
        ParameterKind::Vararg,
        ParameterKind::KeywordOnly,
    ];
    assert!(parameters.iter().map(ast::Parameter::kind).eq(expected));
    assert!(
        parameters
            .iter()
            .map(ast::Parameter::kind)
            .rev()
            .eq(expected.into_iter().rev())
    );
}

#[test]
fn keyword_parameters_follow_source_order() {
    for (source, expected) in [
        ("def f(p, /, x, *args, y, **kw): pass", &["x", "y"][..]),
        ("def f(p, /, *args, **kw): pass", &[]),
        ("def f(x, **kw, *args, y): pass", &["x", "y"]),
    ] {
        let parsed = parse_unchecked(source, ParseOptions::from(Mode::Module))
            .try_into_module()
            .unwrap();
        let [stmt] = parsed.suite().as_array().unwrap();
        let parameters = stmt.as_function_def_stmt().unwrap().parameters();
        let names = parameters.iter_keywords().map(|p| p.name().as_str());
        assert!(names.clone().eq(expected.iter().copied()), "{source}");
        assert!(names.rev().eq(expected.iter().rev().copied()), "{source}");
    }
}

#[test]
fn recovered_parameters_keep_written_and_binding_order() {
    let parsed = parse_unchecked(
        "def f(**old, x, /, *first, *second, y, **last, z): pass",
        ParseOptions::from(Mode::Module),
    )
    .try_into_module()
    .unwrap();
    assert!(!parsed.errors().is_empty());
    let [stmt] = parsed.suite().as_array().unwrap();
    let parameters = stmt.as_function_def_stmt().unwrap().parameters();
    assert_eq!(parameters.len(), 7);
    assert!(parameters.find("old").is_some());
    assert!(parameters.find("second").is_some());
    assert_eq!(
        parameters
            .iter()
            .map(|p| p.name().as_str())
            .collect::<Vec<_>>(),
        ["old", "x", "first", "second", "y", "last", "z"],
    );
    assert_eq!(
        parameters
            .iter_in_binding_order()
            .map(|p| p.name().as_str())
            .collect::<Vec<_>>(),
        ["x", "first", "y", "z", "last"],
    );
    let mut iter = parameters
        .iter_in_binding_order()
        .map(|parameter| parameter.name().as_str());
    assert_eq!(iter.next_back(), Some("last"));
    assert_eq!(iter.next(), Some("x"));
    assert!(iter.eq(["first", "y", "z"]));
}

#[test]
fn siblings_in_compound_statements() {
    for (source, pairs) in [
        (
            "if cond: pass\nelif other: left; right\nelse: left; right",
            2,
        ),
        (
            "try: pass\nexcept TypeError: left; right\nelse: left; right\nfinally: left; right",
            3,
        ),
        ("match value:\n    case 0: pass\n    case _: left; right", 1),
    ] {
        let parsed = parse_module(source).unwrap();
        let parent = parsed.suite().first().unwrap();
        let mut visited = 0;
        for stmt in parent
            .descendants()
            .filter_map(ast::SyntaxNode::as_stmt_expr)
        {
            let suite = ast::traversal::suite(stmt, parent).unwrap();
            if &source[stmt.range()] == "left" {
                assert!(suite.previous_sibling().is_none());
                assert_eq!(&source[suite.next_sibling().unwrap().range()], "right");
            } else {
                assert_eq!(&source[suite.previous_sibling().unwrap().range()], "left");
                assert!(suite.next_sibling().is_none());
            }
            visited += 1;
        }
        assert_eq!(visited, 2 * pairs);
    }
}

#[test]
fn expression_search_stops_at_the_first_matching_descendant() {
    let parsed = parse_expression("f(x if p else y, k=g(z))").unwrap();
    let root = parsed.expr();
    let expected: Vec<_> = root
        .descendants()
        .filter_map(ast::AstNode::cast::<ast::Expr>)
        .map(ast::AstNode::node_id)
        .collect();

    for stop in 0..=expected.len() {
        let mut visited = Vec::new();
        let found = ast::helpers::any_over_expr(root, |expr| {
            visited.push(expr.node_id());
            expected.get(stop) == visited.last()
        });
        assert_eq!(found, stop < expected.len());
        assert_eq!(visited, expected[..(stop + 1).min(expected.len())]);
    }
}

#[test]
fn descendants_visit_a_subtree_in_source_order() {
    let parsed = parse_expression("outside(call(keyword=x, *ys), sibling)").unwrap();
    let call = parsed
        .expr()
        .as_call_expr()
        .unwrap()
        .arguments()
        .args()
        .first()
        .unwrap();
    let mut nodes = call.descendants();
    assert!(nodes.next().unwrap().is_same_node(call));
    let names: Vec<_> = nodes
        .by_ref()
        .filter_map(ast::AstNode::cast::<ast::ExprName>)
        .map(|name| name.id().as_str())
        .collect();
    assert_eq!(names, ["call", "x", "ys"]);
    assert!(nodes.next().is_none());
}

#[test]
fn copy_tuple_elements_into_a_separate_tree() {
    let parsed = parse_expression("(obj.first, [item.second, -other.third])").unwrap();
    let original = parsed.clone();
    let tuple = parsed.expr().as_tuple_expr().unwrap();
    let mut builder = ast::Builder::default();
    let elts = builder.copy_nodes(tuple.elts().iter().rev());
    let root = builder.add(ast::build::ExprTuple {
        range: tuple.range(),
        elts,
        ctx: tuple.ctx(),
        parenthesized: tuple.parenthesized(),
    });
    let reversed = builder.finish_tree(root);
    drop(parsed);

    let original = original.expr().as_tuple_expr().unwrap();
    assert!(
        reversed
            .root()
            .elts()
            .iter()
            .eq(original.elts().iter().rev())
    );
}
#[test]
fn flat_storage_nested_lists() {
    let small = "[a.x, b.y]";
    let large = std::iter::repeat_n("c.z", 257)
        .collect::<Vec<_>>()
        .join(", ");
    let source = format!(
        "({}, [{}], {})",
        std::iter::repeat_n(small, 80)
            .collect::<Vec<_>>()
            .join(", "),
        large,
        small
    );
    let parsed = parse_expression(&source).unwrap();
    let tuple = parsed.root().body().cast::<ast::ExprTuple>().unwrap();
    assert_eq!(tuple.elts().len(), 82);
    for (index, expr) in tuple.elts().iter().enumerate() {
        let list = expr.cast::<ast::ExprList>().unwrap();
        assert_eq!(list.elts().len(), if index == 80 { 257 } else { 2 });
        for item in list.elts() {
            let attribute = parsed
                .ast()
                .view(item.node_id())
                .unwrap()
                .cast::<ast::ExprAttribute>()
                .unwrap();
            assert!(attribute.value().cast::<ast::ExprName>().is_some());
            assert_eq!(attribute.attr().id(), &source[attribute.attr().range()]);
        }
    }
    let mut builder = ast::Builder::default();
    let copied = builder.copy_node(parsed.expr());
    assert_eq!(builder.get(copied), parsed.expr());
}

#[test]
fn keyword_and_dotted_import_names_use_one_row_each() {
    let parsed = parse_module("from a.b import c\nf(x=1, **y)\n").unwrap();
    assert_eq!(parsed.ast().len(), parsed.root().descendants().count());
}

#[test]
fn dotted_imports_retain_bound_name_prefixes() {
    let parsed = parse_module("import pkg.sub\nfrom other.module import value\n").unwrap();
    assert!(parsed.ast().contains_identifier("pkg"));
    assert!(parsed.ast().contains_identifier("pkg.sub"));
    assert!(parsed.ast().contains_identifier("other.module"));
    assert!(parsed.ast().contains_identifier("value"));
    assert!(!parsed.ast().contains_identifier("other"));
}

#[test]
fn pattern_keys_and_class_heads_only_allocate_reachable_rows() {
    let source = "\
match value:
    case [_, *tail]: pass
    case [head, *_]: pass
    case Point(): pass
    case graphics.Point(x, y=_): pass
    case {True: _, constants.key: _, 1+2j: _, **rest}: pass
";
    let parsed = parse_module(source).unwrap();
    assert_eq!(parsed.ast().len(), parsed.root().descendants().count());
}

#[test]
fn recovered_class_patterns_share_literal_rows() {
    let source = "match x:\n    case [[['value']()]()](): pass\n";
    let parsed = crate::parse_unchecked(source, ParseOptions::from(Mode::Module));
    assert_eq!(parsed.errors().len(), 3);

    // The outer class pattern has two recovered calls nested in its callee.
    let root = parsed.root();
    assert_eq!(
        root.descendants()
            .filter(|node| node.node_kind() == ast::NodeKind::ExprCall)
            .count(),
        2
    );
    let literal = root
        .descendants()
        .find_map(ast::AstNode::cast::<ast::StringLiteral>)
        .unwrap();
    assert_eq!(literal.value(), "value");
    assert!(!parsed.ast().any_node(|node| {
        node.node_kind() == ast::NodeKind::StringLiteral
            && node.node_id() != literal.syntax_node().node_id()
    }));
}

#[test]
fn flat_storage_list_lengths() {
    for count in 0..=8 {
        let source = format!("[{}]", vec!["x"; count].join(", "));
        let parsed = parse_expression(&source).unwrap();
        let elements = parsed.root().body().cast::<ast::ExprList>().unwrap().elts();
        assert_eq!(elements.len(), count);
        assert_eq!(elements.is_empty(), count == 0);
        assert!(elements.get(count).is_none());
        for (index, item) in elements.iter().enumerate() {
            assert_eq!(elements.get(index).unwrap().node_id(), item.node_id());
        }
    }
}

#[test]
fn flat_storage_literals_survive_pool_growth() {
    let long = "z".repeat(8192);
    let source = format!(r#"["early", b"\x00\xff", "{long}", "é" "\n", f"start{{1}}end"]"#);
    let mut builder = ast::Builder::default();
    let expr = {
        let parsed = parse_expression(&source).unwrap();
        builder.copy_node(parsed.expr())
    };
    let tree = builder.finish_tree(expr);
    let [early, bytes, large, joined, _] = tree
        .root()
        .as_list_expr()
        .unwrap()
        .elts()
        .as_array()
        .unwrap();
    assert_eq!(
        early.as_string_literal_expr().unwrap().value().to_str(),
        "early"
    );
    assert_eq!(
        bytes
            .as_bytes_literal_expr()
            .unwrap()
            .value()
            .as_slice()
            .at(0)
            .value(),
        [0, 255]
    );
    assert_eq!(
        large.as_string_literal_expr().unwrap().value().to_str(),
        long
    );
    assert_eq!(
        joined.as_string_literal_expr().unwrap().value().to_str(),
        "é\n"
    );
}

#[test]
fn flat_string_text_ranges() {
    for len in [0, 65_534, 65_535, 65_536] {
        let text = "x".repeat(len);
        let (left, right) = text.split_at(len / 2);
        let source = format!(r#"["prefix", "{text}", "{left}" "{right}"]"#);
        let parsed = parse_expression(&source).unwrap();
        let list = parsed.expr().as_list_expr().unwrap();
        let [_, single, joined] = list.elts().as_array().unwrap();
        for (expr, count) in [(single, 1), (joined, 2)] {
            let value = expr.as_string_literal_expr().unwrap().value();
            assert_eq!(value.as_slice().len(), count);
            assert_eq!(value.to_str(), text);
        }
    }
}

#[test]
fn flat_string_part_iteration() {
    for (source, expected) in [
        ("'a' 'b'", [ast::NodeKind::StringLiteral; 2]),
        ("b'a' b'b'", [ast::NodeKind::BytesLiteral; 2]),
        (
            "'a' f'{x}'",
            [ast::NodeKind::StringLiteral, ast::NodeKind::FString],
        ),
        ("t'{x}' t'b'", [ast::NodeKind::TString; 2]),
    ] {
        let parsed = parse_expression(source).unwrap();
        let literal = ast::StringLike::try_from(parsed.expr()).unwrap();
        assert!(literal.is_implicit_concatenated());
        let mut parts = literal.parts();
        assert_eq!(parts.len(), 2);
        let second = ast::SyntaxNode::from(parts.next_back().unwrap());
        let first = ast::SyntaxNode::from(parts.next().unwrap());
        assert_eq!([first.node_kind(), second.node_kind()], expected);
        assert!(first.end() < second.start());
        assert!(parts.next().is_none());
    }
}

#[test]
fn flat_storage_notebook_cells() {
    let source = "a = [one.first, two.second]\nb = [three.third, four.fourth]\n";
    let sep = TextSize::try_from(source.find('\n').unwrap()).unwrap();
    let end = TextSize::try_from(source.len() - 1).unwrap();
    let parsed = parse_cells_unchecked(
        source,
        [
            TextRange::up_to(sep),
            TextRange::new(sep + TextSize::new(1), end),
        ],
        &ParseOptions::from(Mode::Module),
    );
    let suite = parsed.root().body();
    assert_eq!(suite.len(), 2);
    for (index, statement) in suite.iter().enumerate() {
        assert_eq!(suite.get(index).unwrap().node_id(), statement.node_id());
        assert!(statement.cast::<ast::StmtAssign>().is_some());
    }
    let mut names = Vec::new();
    for statement in suite {
        let assignment = statement.as_assign_stmt().unwrap();
        for element in assignment.value().as_list_expr().unwrap().elts() {
            names.push(element.as_attribute_expr().unwrap().attr().id());
        }
    }
    assert_eq!(names, ["first", "second", "third", "fourth"]);
}

#[test]
fn argument_evaluation_order() {
    for (source, order) in [
        ("f()", &[][..]),
        ("f(x, y)", &["x", "y"]),
        ("f(a=x, b=y)", &["x", "y"]),
        ("f(a=x, *y, b=z)", &["*y", "x", "z"]),
        ("f(w, a=x, *y, b=z)", &["w", "*y", "x", "z"]),
    ] {
        let parsed = parse_expression(source).unwrap();
        let call = parsed.expr().as_call_expr().unwrap();
        let mut actual = Vec::new();
        call.arguments().for_each_in_evaluation_order(|argument| {
            actual.push(&source[argument.value().range()]);
        });
        assert_eq!(actual, order);
    }
    let a = parse_expression("f(first, a=x, *y, b=z)").unwrap();
    let b = parse_expression("f(first, *y, a=x, b=z)").unwrap();
    let reordered = parse_expression("f(first, *y, b=z, a=x)").unwrap();
    let a = ComparableExpr::from(a.expr());
    let b = ComparableExpr::from(b.expr());
    assert_eq!(a, b);
    assert_ne!(a, ComparableExpr::from(reordered.expr()));
    let hash = RandomState::new();
    assert_eq!(hash.hash_one(a), hash.hash_one(b));
}

#[test]
fn comparable_class_arguments_can_be_absent_or_empty() {
    let absent = parse_module("class C: pass").unwrap();
    let empty = parse_module("class C(): pass").unwrap();
    let base = parse_module("class C(B): pass").unwrap();
    let absent = ComparableStmt::from(absent.suite().first().unwrap());
    let empty = ComparableStmt::from(empty.suite().first().unwrap());
    assert_eq!(absent, empty);
    assert_ne!(absent, ComparableStmt::from(base.suite().first().unwrap()));
    let hash = RandomState::new();
    assert_eq!(hash.hash_one(absent), hash.hash_one(empty));
}
