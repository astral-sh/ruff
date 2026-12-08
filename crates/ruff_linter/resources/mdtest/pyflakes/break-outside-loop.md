# `break-outside-loop` (`F701`)

```toml
target-version = "py315"
lint.select = ["F701"]
```

## Loop and non-loop scopes

`break` is valid inside a loop body but not in its `else` suite.

```py
for i in range(10):
    break
else:
    break  # snapshot: break-outside-loop
```

```snapshot
error[F701]: `break` outside loop
 --> src/mdtest_snippet.py:4:5
  |
4 |     break  # snapshot: break-outside-loop
  |     ^^^^^
```

A `break` inside a `while` body is accepted.

```py
i = 0
while i < 10:
    i += 1
    break
```

A function can use `break` inside its loop, but not after the loop ends.

```py
def f():
    for i in range(10):
        break

    break  # error: [break-outside-loop] "`break` outside loop"
```

A class body is not a loop scope.

```py
class Foo:
    break  # error: [break-outside-loop] "`break` outside loop"
```

The same check applies at module scope.

```py
break  # error: [break-outside-loop] "`break` outside loop"
```
