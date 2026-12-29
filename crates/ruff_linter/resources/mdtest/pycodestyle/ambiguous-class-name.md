# `ambiguous-class-name` (`E742`)

```toml
target-version = "py315"
lint.select = ["E742"]
```

## Ambiguous class names

The class names `l`, `I`, and `O` can be confused with the digits `1` and `0`. Other names, such as
`X`, are not reported.

```py
# snapshot: ambiguous-class-name
class l:
    pass
```

```snapshot
error[E742]: Ambiguous class name: `l`
 --> src/mdtest_snippet.py:2:7
  |
2 | class l:
  |       ^
```

```py
# error: [ambiguous-class-name] "Ambiguous class name: `I`"
class I:
    pass


# error: [ambiguous-class-name] "Ambiguous class name: `O`"
class O:
    pass


class X:
    pass
```
