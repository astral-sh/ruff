# `if-expr-with-identical-branches` (`RUF034`)

```toml
target-version = "py315"
lint.select = ["RUF034"]
```

## Identical conditional branches

A conditional expression with different branches is accepted.

```py
x = 1 if True else 2
```

Ruff reports a conditional expression when both branches are identical.

```py
# snapshot: if-expr-with-identical-branches
x = 1 if True else 1
```

```snapshot
error[RUF034]: Useless `if`-`else` condition
 --> src/mdtest_snippet.py:3:5
  |
3 | x = 1 if True else 1
  |     ^^^^^^^^^^^^^^^^
```

The same check applies to string and float literals, even when the condition is false.

```py
# error: 5 [if-expr-with-identical-branches] "Useless `if`-`else` condition"
x = "a" if True else "a"
# error: 5 [if-expr-with-identical-branches] "Useless `if`-`else` condition"
x = 0.1 if False else 0.1
```
