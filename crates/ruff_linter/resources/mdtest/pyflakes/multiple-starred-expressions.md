# `multiple-starred-expressions` (`F622`)

```toml
target-version = "py315"
lint.select = ["F622"]
```

## Assignment targets

An assignment target can contain one starred expression, but not two.

```py
# snapshot: multiple-starred-expressions
*a, *b, c = (1, 2, 3)
*a, b, c = (1, 2, 3)
a, b, *c = (1, 2, 3)
```

```snapshot
error[F622]: Two starred expressions in assignment
 --> src/mdtest_snippet.py:2:1
  |
2 | *a, *b, c = (1, 2, 3)
  | ^^^^^^^^^
```
