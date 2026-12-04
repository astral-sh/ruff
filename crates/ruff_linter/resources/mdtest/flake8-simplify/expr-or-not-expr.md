# `expr-or-not-expr` (`SIM221`)

```toml
target-version = "py315"
lint.select = ["SIM221"]
```

## Complementary operands

A name joined to its negation with `or` is reported. The unsafe fix replaces that subexpression
with `True`, including when it appears inside another boolean operation.

```py
# snapshot: expr-or-not-expr
if a or not a:
    pass

# snapshot: expr-or-not-expr
if (a or not a) or b:
    pass

# snapshot: expr-or-not-expr
if (a or not a) and b:
    pass
```

```snapshot
error[SIM221]: Use `True` instead of `a or not a`
 --> src/mdtest_snippet.py:2:4
  |
2 | if a or not a:
  |    ^^^^^^^^^^
help: Replace with `True`
  |
1 | # snapshot: expr-or-not-expr
  - if a or not a:
2 + if True:
3 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM221]: Use `True` instead of `a or not a`
 --> src/mdtest_snippet.py:6:5
  |
6 | if (a or not a) or b:
  |     ^^^^^^^^^^
help: Replace with `True`
  |
5 | # snapshot: expr-or-not-expr
  - if (a or not a) or b:
6 + if (True) or b:
7 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM221]: Use `True` instead of `a or not a`
  --> src/mdtest_snippet.py:10:5
   |
10 | if (a or not a) and b:
   |     ^^^^^^^^^^
help: Replace with `True`
   |
9  | # snapshot: expr-or-not-expr
   - if (a or not a) and b:
10 + if (True) and b:
11 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

## Unrelated operands

An expression, its negation alone, and two distinct operands are accepted.

```py
if a:
    pass

if not a:
    pass

if a or not b:
    pass
```
