# `assert-tuple` (`F631`)

```toml
target-version = "py315"
lint.select = ["F631"]
```

## Assertion tests

A nonempty tuple is truthy even if its first element is false. Ruff reports both multi-element and
single-element tuple assertions; an empty tuple and a boolean assertion are accepted.

```py
# snapshot: assert-tuple
assert (False, "x")
# error: [assert-tuple] "Assert test is a non-empty tuple, which is always `True`"
assert (False,)
assert ()
assert True
```

```snapshot
error[F631]: Assert test is a non-empty tuple, which is always `True`
 --> src/mdtest_snippet.py:2:1
  |
2 | assert (False, "x")
  | ^^^^^^^^^^^^^^^^^^^
```
