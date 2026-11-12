use std::hash::{BuildHasher, RandomState};

use ruff_python_ast::ParameterRole;
use ruff_python_ast::comparable::{ComparableExpr, ComparableStmt};
use ruff_python_ast::token::TokenKind;
use ruff_python_ast::{Expr, InterpolatedStringElement, IpyEscapeKind, Number, Stmt};
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::{
    Mode, ParseError, ParseErrorType, ParseOptions, parse, parse_cells_unchecked, parse_expression,
    parse_module, parse_unchecked,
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
    let suite = parse_module(source).unwrap().into_suite();

    insta::assert_debug_snapshot!(suite);
}

#[test]
fn nfkc_normalizes_names() {
    let parsed = parse_expression("𝒞").unwrap();
    let Expr::Name(name) = parsed.expr() else {
        panic!("expected name expression, got {:?}", parsed.expr());
    };

    assert_eq!(name.id.as_str(), "C");
}

#[test]
fn nfkc_normalizes_dotted_names() {
    let suite = parse_module("import 𝒞.𝒟").unwrap().into_suite();
    let [Stmt::Import(import)] = suite.as_slice() else {
        panic!("expected a single import statement, got {suite:?}");
    };
    let [alias] = import.names.as_slice() else {
        panic!("expected a single import alias, got {:?}", import.names);
    };

    assert_eq!(alias.name.id.as_str(), "C.D");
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
            Number::Int("123456789123456789123456789123456789".parse().unwrap()),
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
        let Expr::NumberLiteral(number) = parsed.expr() else {
            panic!(
                "expected number expression for {source:?}, got {:?}",
                parsed.expr()
            );
        };

        assert_eq!(number.value, expected, "source: {source:?}");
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
        let elements = match parsed.expr() {
            Expr::FString(string) => &string.as_single_part_fstring().unwrap().elements,
            Expr::TString(string) => &string.as_single_part_tstring().unwrap().elements,
            expression => panic!("expected interpolated string for {source:?}, got {expression:?}"),
        };
        let [InterpolatedStringElement::Literal(literal)] = &**elements else {
            panic!("expected one literal element for {source:?}");
        };

        assert_eq!(&*literal.value, expected, "source: {source:?}");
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
        let suite = parse(source, ParseOptions::from(Mode::Ipython))
            .unwrap()
            .try_into_module()
            .unwrap()
            .into_suite();
        let [Stmt::IpyEscapeCommand(command)] = suite.as_slice() else {
            panic!("expected one IPython escape command for {source:?}, got {suite:?}");
        };

        assert_eq!(command.kind, expected_kind, "source: {source:?}");
        assert_eq!(&*command.value, expected_value, "source: {source:?}");
    }
}

#[test]
fn ipython_escape_command_expression_values() {
    let cases = [
        ("x = !!foo", IpyEscapeKind::Shell, "!foo"),
        ("x = %%foo", IpyEscapeKind::Magic, "%foo"),
    ];

    for (source, expected_kind, expected_value) in cases {
        let suite = parse(source, ParseOptions::from(Mode::Ipython))
            .unwrap()
            .try_into_module()
            .unwrap()
            .into_suite();
        let [Stmt::Assign(assign)] = suite.as_slice() else {
            panic!("expected one assignment for {source:?}, got {suite:?}");
        };
        let Expr::IpyEscapeCommand(command) = assign.value.as_ref() else {
            panic!(
                "expected an IPython escape command for {source:?}, got {:?}",
                assign.value
            );
        };

        assert_eq!(command.kind, expected_kind, "source: {source:?}");
        assert_eq!(&*command.value, expected_value, "source: {source:?}");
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

    use ruff_python_ast::Stmt;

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

        assert_matches!(parsed.suite().first(), Some(Stmt::Assign(_)));
        assert_matches!(parsed.suite().last(), Some(Stmt::Assign(_)));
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
fn recovered_parameter_roles() {
    let source = "def f(p, /, x, **kw, *args, y): pass";
    let parsed = parse_unchecked(source, ParseOptions::from(Mode::Module))
        .try_into_module()
        .unwrap();
    let [Stmt::FunctionDef(function)] = parsed.suite().as_slice() else {
        panic!("expected one function")
    };
    let parameters = &function.parameters;
    let expected = [
        ParameterRole::PositionalOnly,
        ParameterRole::PositionalOrKeyword,
        ParameterRole::Kwarg,
        ParameterRole::Vararg,
        ParameterRole::KeywordOnly,
    ];
    assert!(parameters.roles().eq(expected));
    assert!(parameters.roles().rev().eq(expected.into_iter().rev()));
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
        let [Stmt::FunctionDef(function)] = parsed.suite().as_slice() else {
            panic!("expected one function")
        };
        let parameters = &function.parameters;
        let names = parameters.iter_keyword_params().map(|p| p.name().as_str());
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
    let [Stmt::FunctionDef(function)] = parsed.suite().as_slice() else {
        panic!("expected one function")
    };
    let parameters = &function.parameters;
    assert_eq!(parameters.len(), 7);
    assert!(!parameters.includes("old"));
    assert!(!parameters.includes("second"));
    assert!(
        parameters
            .items_in_binding_order()
            .map(|item| item.as_ref().name().as_str())
            .eq(parameters.iter().map(|p| p.name().as_str()))
    );
    assert_eq!(
        parameters
            .iter_source_order()
            .map(|p| p.name().as_str())
            .collect::<Vec<_>>(),
        ["old", "x", "first", "second", "y", "last", "z"],
    );
    assert_eq!(
        parameters
            .iter()
            .map(|p| p.name().as_str())
            .collect::<Vec<_>>(),
        ["x", "first", "y", "z", "last"],
    );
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
        call.arguments.for_each_in_evaluation_order(|argument| {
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
