# `ambiguous-function-name` (`E743`)

```toml
target-version = "py315"
lint.select = ["E743"]
```

## Ambiguous function and method names

The names `l`, `I`, and `O` are reported on functions and methods because they resemble digits.
An unambiguous name, such as `x`, is allowed.

```py
# snapshot: ambiguous-function-name
def l():
    pass
```

```snapshot
error[E743]: Ambiguous function name: `l`
 --> src/mdtest_snippet.py:2:5
  |
2 | def l():
  |     ^
```

```py
# error: [ambiguous-function-name] "Ambiguous function name: `I`"
def I():
    pass


class X:
    # snapshot: ambiguous-function-name
    def O(self):
        pass
```

```snapshot
error[E743]: Ambiguous function name: `O`
  --> src/mdtest_snippet.py:11:9
   |
11 |     def O(self):
   |         ^
```

```py
def x():
    pass
```
