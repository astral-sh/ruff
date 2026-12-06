# `continue-outside-loop` (`F702`)

```toml
target-version = "py315"
lint.select = ["F702"]
```

## Loop and non-loop scopes

`continue` is valid inside a loop body but not in its `else` suite.

```py
for i in range(10):
    continue
else:
    continue  # snapshot: continue-outside-loop
```

```snapshot
error[F702]: `continue` not properly in loop
 --> src/mdtest_snippet.py:4:5
  |
4 |     continue  # snapshot: continue-outside-loop
  |     ^^^^^^^^
```

A `continue` inside a `while` body is accepted.

```py
i = 0
while i < 10:
    i += 1
    continue
```

A function can use `continue` inside its loop, but not after the loop ends.

```py
def f():
    for i in range(10):
        continue

    continue  # error: [continue-outside-loop] "`continue` not properly in loop"
```

A class body is not a loop scope.

```py
class Foo:
    continue  # error: [continue-outside-loop] "`continue` not properly in loop"
```

The same check applies at module scope.

```py
continue  # error: [continue-outside-loop] "`continue` not properly in loop"
```
