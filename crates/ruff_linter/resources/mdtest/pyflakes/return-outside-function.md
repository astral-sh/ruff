# `return-outside-function` (`F706`)

```toml
target-version = "py315"
lint.select = ["F706"]
```

## Function, class, and module scopes

A `return` inside a function is accepted.

```py
def f() -> int:
    return 1
```

A `return` in a class body is reported.

```py
class Foo:
    return 2  # snapshot: return-outside-function
```

```snapshot
error[F706]: `return` statement outside of a function/method
 --> src/mdtest_snippet.py:4:5
  |
4 |     return 2  # snapshot: return-outside-function
  |     ^^^^^^^^
```

A module-level `return` is reported as well.

```py
return 3  # error: [return-outside-function] "`return` statement outside of a function/method"
```
