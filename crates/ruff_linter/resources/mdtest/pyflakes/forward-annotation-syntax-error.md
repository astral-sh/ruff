# `forward-annotation-syntax-error` (`F722`)

```toml
target-version = "py312"

[lint]
select = ["F722"]
```

## Parse errors

Quoted annotations must parse as Python expressions.

```py
# error: [forward-annotation-syntax-error] "Expected an expression"
invalid: "/"
```

## Semantic syntax errors

An expression can parse successfully but still contain a semantic syntax error.

```py
# error: [forward-annotation-syntax-error] "Duplicate parameter"
invalid: "(lambda x, x: 0)"
```

## Semantic syntax errors currently mapped to disabled lint rules

`F722` reports semantic syntax errors even when their overlapping lint rules are disabled, in this
case `yield-outside-function` (`F704`).

```py
# error: [forward-annotation-syntax-error] "`yield` statement outside of a function"
invalid: "(yield 1)"
```

## Semantic syntax errors currently mapped to enabled lint rules

Disabling `F722` suppresses the semantic syntax error even when `F704` remains enabled.

```toml
target-version = "py312"

[lint]
select = ["F704"]
```

```py
invalid: "(yield 1)"
```

## Decorator scope

```toml
target-version = "py315"
lint.select = ["F722"]
```

Applying `no_type_check` to a class does not suppress invalid annotations in its method.

```py
from typing import no_type_check


@no_type_check
class C:
    # snapshot: forward-annotation-syntax-error
    # snapshot: forward-annotation-syntax-error
    def f(self, arg: "this isn't python") -> "this isn't python either":
        x: "this also isn't python" = 1  # snapshot: forward-annotation-syntax-error
```

```snapshot
error[F722]: Syntax error in forward annotation: Unexpected token at the end of an expression
 --> src/mdtest_snippet.py:8:22
  |
8 |     def f(self, arg: "this isn't python") -> "this isn't python either":
  |                      ^^^^^^^^^^^^^^^^^^^


error[F722]: Syntax error in forward annotation: Unexpected token at the end of an expression
 --> src/mdtest_snippet.py:8:46
  |
8 |     def f(self, arg: "this isn't python") -> "this isn't python either":
  |                                              ^^^^^^^^^^^^^^^^^^^^^^^^^^


error[F722]: Syntax error in forward annotation: Unexpected token at the end of an expression
 --> src/mdtest_snippet.py:9:12
  |
9 |         x: "this also isn't python" = 1  # snapshot: forward-annotation-syntax-error
  |            ^^^^^^^^^^^^^^^^^^^^^^^^
```

Applying the decorator directly to a function suppresses checks on its signature and local
annotations.

```py
@no_type_check
def f(arg: "this isn't python") -> "this isn't python either":
    x: "this also isn't python" = 0
```

## Adjacent names

```toml
target-version = "py315"
lint.select = ["F"]
```

Adjacent names do not form a valid annotation expression.

```py
a: "A B"  # error: [forward-annotation-syntax-error] "Syntax error in forward annotation: Unexpected token at the end of an expression"
```

## Multiple statements

```toml
target-version = "py315"
lint.select = ["F"]
```

A semicolon cannot separate multiple statements in an annotation expression.

```py
a: "A; B"  # error: [forward-annotation-syntax-error] "Syntax error in forward annotation: Unexpected token at the end of an expression"
```

## Valid expression

```toml
target-version = "py315"
lint.select = ["F"]
```

A quoted arithmetic expression parses successfully.

```py
a: "1 + 2"
```

## Annotated assignment

```toml
target-version = "py315"
lint.select = ["F"]
```

An annotated assignment is not a valid annotation expression.

```py
a: 'a: "A"'  # error: [forward-annotation-syntax-error] "Syntax error in forward annotation: Unexpected token at the end of an expression"
```

## Invalid quoted return and concatenated annotations

```toml
target-version = "py315"
lint.select = ["F722"]
```

A quoted reference to a defined class is accepted. A return annotation that is not an expression is
reported, and an implicitly concatenated annotation is parsed as one complete string.

<!-- fmt:off -->

```py
class A:
    pass


def f() -> "A":
    pass


# snapshot: forward-annotation-syntax-error
def g() -> "///":
    pass


# snapshot: forward-annotation-syntax-error
X: """List[int]"""'☃' = []


```

```snapshot
error[F722]: Syntax error in forward annotation: Expected an expression
  --> src/mdtest_snippet.py:10:12
   |
10 | def g() -> "///":
   |            ^^^^^


error[F722]: Syntax error in forward annotation: Got unexpected token ☃
  --> src/mdtest_snippet.py:15:4
   |
15 | X: """List[int]"""'☃' = []
   |    ^^^^^^^^^^^^^^^^^^
```

<!-- fmt:on -->

## Multiline forward annotations

```toml
target-version = "py315"
lint.select = ["F722"]
```

Triple-quoted annotations can contain newlines and indentation ([typing-council#9](https://github.com/python/typing-council/issues/9)).

```py
y: """

   int |
   str
"""

z: """(

    int |
    str
)
"""
```

Ruff reports unexpected tokens and unmatched parentheses across the entire quoted annotation.

<!-- markdownlint-disable MD010 -->

```py
# snapshot: forward-annotation-syntax-error
invalid1: """
		int |
str)
"""

# error: 11 [forward-annotation-syntax-error]
invalid2: """
		int) |
str
"""
```

```snapshot
error[F722]: Syntax error in forward annotation: Unexpected token at the end of an expression
  --> src/mdtest_snippet.py:14:11
   |
14 |   invalid1: """
   |  ___________^
15 | |         int |
16 | | str)
17 | | """
   | |___^
```

```py
# snapshot: forward-annotation-syntax-error
invalid3: """
		((int)
"""
# error: 11 [forward-annotation-syntax-error]
invalid4: """
		(int
"""
```

```snapshot
error[F722]: Syntax error in forward annotation: unexpected EOF while parsing
  --> src/mdtest_snippet.py:25:11
   |
25 |   invalid3: """
   |  ___________^
26 | |         ((int)
27 | | """
   | |___^
```

<!-- markdownlint-enable MD010 -->
