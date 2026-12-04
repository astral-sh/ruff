# `expr-and-not-expr` (`SIM220`)

```toml
target-version = "py315"
lint.select = ["SIM220"]
```

## Contradictory operands

A name joined to its negation with `and` is reported. The unsafe fix replaces that subexpression
with `False`, including when it appears inside another boolean operation.

```py
# snapshot: expr-and-not-expr
if a and not a:
    pass

# snapshot: expr-and-not-expr
if (a and not a) and b:
    pass

# snapshot: expr-and-not-expr
if (a and not a) or b:
    pass
```

```snapshot
error[SIM220]: Use `False` instead of `a and not a`
 --> src/mdtest_snippet.py:2:4
  |
2 | if a and not a:
  |    ^^^^^^^^^^^
help: Replace with `False`
  |
1 | # snapshot: expr-and-not-expr
  - if a and not a:
2 + if False:
3 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM220]: Use `False` instead of `a and not a`
 --> src/mdtest_snippet.py:6:5
  |
6 | if (a and not a) and b:
  |     ^^^^^^^^^^^
help: Replace with `False`
  |
5 | # snapshot: expr-and-not-expr
  - if (a and not a) and b:
6 + if (False) and b:
7 |     pass
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM220]: Use `False` instead of `a and not a`
  --> src/mdtest_snippet.py:10:5
   |
10 | if (a and not a) or b:
   |     ^^^^^^^^^^^
help: Replace with `False`
   |
9  | # snapshot: expr-and-not-expr
   - if (a and not a) or b:
10 + if (False) or b:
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

if a and not b:
    pass
```
