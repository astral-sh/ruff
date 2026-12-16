# Whitespace rules on syntax errors

```toml
lint.preview = false
target-version = "py315"
lint.select = ["E225", "E275", "E202"]
```

Whitespace checks do not hide the parser errors for malformed expressions.

<!-- fmt:off -->

```py
# snapshot: invalid-syntax
a = (1 or)

def foo():
    # snapshot: invalid-syntax
    yield, x
```

```snapshot
error[invalid-syntax]: Expected an expression
 --> src/mdtest_snippet.py:2:10
  |
2 | a = (1 or)
  |          ^


error[invalid-syntax]: Unparenthesized yield expression cannot be used here
 --> src/mdtest_snippet.py:6:5
  |
6 |     yield, x
  |     ^^^^^
```

<!-- fmt:on -->
