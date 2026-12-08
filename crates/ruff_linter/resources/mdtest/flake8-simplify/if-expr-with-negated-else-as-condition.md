# `if-expr-with-negated-else-as-condition` (`SIM212`)

```toml
target-version = "py315"
lint.select = ["SIM212"]
```

## Swap branches to remove negation

When the else branch repeats the name negated in the condition, the branches can be swapped to use
that name directly. The fix is unsafe.

```py
c = b if not a else a  # snapshot: if-expr-with-negated-else-as-condition

c = b + c if not a else a  # snapshot: if-expr-with-negated-else-as-condition

c = b if not x else a  # OK

c = a if a else b  # OK
```

```snapshot
error[SIM212]: Use `a if a else b` instead of `b if not a else a`
 --> src/mdtest_snippet.py:1:5
  |
1 | c = b if not a else a  # snapshot: if-expr-with-negated-else-as-condition
  |     ^^^^^^^^^^^^^^^^^
help: Replace with `a if a else b`
  |
  - c = b if not a else a  # snapshot: if-expr-with-negated-else-as-condition
1 + c = a if a else b  # snapshot: if-expr-with-negated-else-as-condition
2 |
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM212]: Use `a if a else b + c` instead of `b + c if not a else a`
 --> src/mdtest_snippet.py:3:5
  |
3 | c = b + c if not a else a  # snapshot: if-expr-with-negated-else-as-condition
  |     ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `a if a else b + c`
  |
2 |
  - c = b + c if not a else a  # snapshot: if-expr-with-negated-else-as-condition
3 + c = a if a else b + c  # snapshot: if-expr-with-negated-else-as-condition
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```
