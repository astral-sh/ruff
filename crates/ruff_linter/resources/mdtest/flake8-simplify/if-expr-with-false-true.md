# `if-expr-with-false-true` (`SIM211`)

```toml
target-version = "py315"
lint.select = ["SIM211"]
```

## Negated conditions

A conditional expression with `False` and `True` branches is replaced with `not condition`. The
fix is unsafe.

```py
a = False if b else True  # snapshot: if-expr-with-false-true

a = False if b != c else True  # snapshot: if-expr-with-false-true

a = False if b + c else True  # snapshot: if-expr-with-false-true

a = True if b else False  # OK
```

```snapshot
error[SIM211]: Use `not ...` instead of `False if ... else True`
 --> src/mdtest_snippet.py:1:5
  |
1 | a = False if b else True  # snapshot: if-expr-with-false-true
  |     ^^^^^^^^^^^^^^^^^^^^
help: Replace with `not ...`
  |
  - a = False if b else True  # snapshot: if-expr-with-false-true
1 + a = not b  # snapshot: if-expr-with-false-true
2 |
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM211]: Use `not ...` instead of `False if ... else True`
 --> src/mdtest_snippet.py:3:5
  |
3 | a = False if b != c else True  # snapshot: if-expr-with-false-true
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `not ...`
  |
2 |
  - a = False if b != c else True  # snapshot: if-expr-with-false-true
3 + a = not b != c  # snapshot: if-expr-with-false-true
4 |
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM211]: Use `not ...` instead of `False if ... else True`
 --> src/mdtest_snippet.py:5:5
  |
5 | a = False if b + c else True  # snapshot: if-expr-with-false-true
  |     ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `not ...`
  |
4 |
  - a = False if b + c else True  # snapshot: if-expr-with-false-true
5 + a = not b + c  # snapshot: if-expr-with-false-true
6 |
  |
note: This is an unsafe fix and may change runtime behavior
```
