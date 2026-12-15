# `assert-false` (`B011`)

```toml
target-version = "py315"
lint.select = ["B011"]
```

## Unconditional assertion failures

`assert False` disappears when Python runs with `-O`. Ruff suggests raising `AssertionError`
explicitly, preserving an optional message. The fix is unsafe because it changes behavior when
assertions are disabled.

```py
assert 1 != 2
# snapshot: assert-false
assert False
```

```snapshot
error[B011]: Do not `assert False` (`python -O` removes these calls), raise `AssertionError()`
 --> src/mdtest_snippet.py:3:8
  |
3 | assert False
  |        ^^^^^
help: Replace `assert False`
  |
2 | # snapshot: assert-false
  - assert False
3 + raise AssertionError()
4 | assert 1 != 2, "message"
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
assert 1 != 2, "message"
# snapshot: assert-false
assert False, "message"
```

```snapshot
error[B011]: Do not `assert False` (`python -O` removes these calls), raise `AssertionError()`
 --> src/mdtest_snippet.py:6:8
  |
6 | assert False, "message"
  |        ^^^^^
help: Replace `assert False`
  |
5 | # snapshot: assert-false
  - assert False, "message"
6 + raise AssertionError("message")
  |
note: This is an unsafe fix and may change runtime behavior
```
