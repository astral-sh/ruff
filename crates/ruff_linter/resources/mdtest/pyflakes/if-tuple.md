# `if-tuple` (`F634`)

```toml
target-version = "py315"
lint.select = ["F634"]
```

## Conditional tests

A nonempty tuple is always truthy, so Ruff reports it as an `if` test.

```py
# snapshot: if-tuple
if (1, 2):
    pass

# error: [if-tuple] "If test is a tuple, which is always `True`"
if (3, 4):
    pass
elif foo:
    pass
```

```snapshot
error[F634]: If test is a tuple, which is always `True`
 --> src/mdtest_snippet.py:2:4
  |
2 | if (1, 2):
  |    ^^^^^^
```

The same check applies to `elif`. An empty tuple is accepted.

```py
for _ in range(5):
    if True:
        pass
    # snapshot: if-tuple
    elif (3, 4):
        pass
    elif ():
        pass
```

```snapshot
error[F634]: If test is a tuple, which is always `True`
  --> src/mdtest_snippet.py:14:10
   |
14 |     elif (3, 4):
   |          ^^^^^^
```
