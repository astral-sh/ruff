# `pass-statement-stub-body` (`PYI009`)

```toml
target-version = "py315"
lint.select = ["PYI009"]
```

## Empty bodies

An empty stub function or class uses `...` rather than `pass`. Ruff preserves a trailing comment when
replacing `pass`.

```pyi
def bar(): ...
def foo():
    # snapshot: pass-statement-stub-body
    pass  # ERROR PYI009, since we're in a stub file
```

```snapshot
error[PYI009]: Empty body should contain `...`, not `pass`
 --> src/mdtest_snippet.pyi:4:5
  |
4 |     pass  # ERROR PYI009, since we're in a stub file
  |     ^^^^
help: Replace `pass` with `...`
  |
3 |     # snapshot: pass-statement-stub-body
  -     pass  # ERROR PYI009, since we're in a stub file
4 +     ...  # ERROR PYI009, since we're in a stub file
5 | class Bar: ...
  |
```

```pyi
class Bar: ...

class Foo:
    # snapshot: pass-statement-stub-body
    pass  # ERROR PYI009, since we're in a stub file
```

```snapshot
error[PYI009]: Empty body should contain `...`, not `pass`
 --> src/mdtest_snippet.pyi:9:5
  |
9 |     pass  # ERROR PYI009, since we're in a stub file
  |     ^^^^
help: Replace `pass` with `...`
  |
8 |     # snapshot: pass-statement-stub-body
  -     pass  # ERROR PYI009, since we're in a stub file
9 +     ...  # ERROR PYI009, since we're in a stub file
  |
```

## Python source

`pass` is accepted in runtime functions and classes.

```py
def bar(): ...


def foo():
    pass


class Bar: ...


class Foo:
    pass
```
