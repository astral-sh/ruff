# `if-expr-with-true-false` (`SIM210`)

```toml
target-version = "py315"
lint.select = ["SIM210"]
```

## Boolean and non-boolean conditions

A conditional expression with `True` and `False` branches is replaced with the condition when it
is a comparison, or with `bool(condition)` for the other conditions shown here. Both fixes are
unsafe.

```py
a = True if b else False  # snapshot: if-expr-with-true-false

a = True if b != c else False  # snapshot: if-expr-with-true-false

a = True if b + c else False  # snapshot: if-expr-with-true-false

a = False if b else True  # OK
```

```snapshot
error[SIM210]: Use `bool(...)` instead of `True if ... else False`
 --> src/mdtest_snippet.py:1:5
  |
1 | a = True if b else False  # snapshot: if-expr-with-true-false
  |     ^^^^^^^^^^^^^^^^^^^^
help: Replace with `bool(...)
  |
  - a = True if b else False  # snapshot: if-expr-with-true-false
1 + a = bool(b)  # snapshot: if-expr-with-true-false
2 |
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM210]: Remove unnecessary `True if ... else False`
 --> src/mdtest_snippet.py:3:5
  |
3 | a = True if b != c else False  # snapshot: if-expr-with-true-false
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary `True if ... else False`
  |
2 |
  - a = True if b != c else False  # snapshot: if-expr-with-true-false
3 + a = b != c  # snapshot: if-expr-with-true-false
4 |
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM210]: Use `bool(...)` instead of `True if ... else False`
 --> src/mdtest_snippet.py:5:5
  |
5 | a = True if b + c else False  # snapshot: if-expr-with-true-false
  |     ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `bool(...)
  |
4 |
  - a = True if b + c else False  # snapshot: if-expr-with-true-false
5 + a = bool(b + c)  # snapshot: if-expr-with-true-false
6 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Shadowed bool

When a local definition shadows `bool`, a diagnostic is still reported but no fix is offered.

```py
def f():
    # OK
    def bool():
        return False

    # snapshot: if-expr-with-true-false
    a = True if b else False
```

```snapshot
error[SIM210]: Use `bool(...)` instead of `True if ... else False`
 --> src/mdtest_snippet.py:7:9
  |
7 |     a = True if b else False
  |         ^^^^^^^^^^^^^^^^^^^^
help: Replace with `bool(...)
```

## Multiline condition

A multiline comparison keeps its original parentheses and layout when the boolean branches are
removed ([#7076](https://github.com/astral-sh/ruff/issues/7076)).

<!-- fmt:off -->

```py
# snapshot: if-expr-with-true-false
samesld = True if (psl.privatesuffix(urlparse(response.url).netloc) ==
                                   psl.privatesuffix(src.netloc)) else False

```

<!-- fmt:on -->

```snapshot
error[SIM210]: Remove unnecessary `True if ... else False`
 --> src/mdtest_snippet.py:2:11
  |
2 |   samesld = True if (psl.privatesuffix(urlparse(response.url).netloc) ==
  |  ___________^
3 | |                                    psl.privatesuffix(src.netloc)) else False
  | |____________________________________________________________________________^
help: Remove unnecessary `True if ... else False`
  |
1 | # snapshot: if-expr-with-true-false
  - samesld = True if (psl.privatesuffix(urlparse(response.url).netloc) ==
  -                                    psl.privatesuffix(src.netloc)) else False
2 + samesld = (psl.privatesuffix(urlparse(response.url).netloc) ==
3 +                                    psl.privatesuffix(src.netloc))
  |
note: This is an unsafe fix and may change runtime behavior
```
