# `non-string-literal-as-assert-message` (`RUF040`)

```toml
target-version = "py315"
lint.select = ["RUF040"]
```

## Assertion messages

Ruff reports a non-string literal used as an assertion message.

```py
fruits = ["apples", "plums", "pear"]
fruits.filter(lambda fruit: fruit.startswith("p"))
# snapshot: non-string-literal-as-assert-message
assert len(fruits), 2
```

```snapshot
error[RUF040]: Non-string literal used as assert message
 --> src/mdtest_snippet.py:4:21
  |
4 | assert len(fruits), 2
  |                     ^
```

A string literal is accepted.

```py
assert True, "always true"
```
