# Diagnostics for invalid attribute access on special forms

```py
from typing_extensions import Any, Final, LiteralString, Self

X = Any

class Foo:
    X: Final = LiteralString
    a: int
    b: Self

    class Bar:
        def __init__(self):
            self.y: Final = LiteralString

X.foo  # snapshot: missing-attribute
X.aaaaooooooo  # snapshot: missing-attribute
Foo.X.startswith  # snapshot: missing-attribute
Foo.Bar().y.startswith  # snapshot: missing-attribute

# `Foo().b` resolves `Self` to `Foo`, so `.a` is valid.
Foo().b.a
```

```snapshot
error[missing-attribute]: Special form `typing.Any` has no attribute `foo`
  --> src/mdtest_snippet.py:14:1
   |
14 | X.foo  # snapshot: missing-attribute
   | ^^^^^
help: Objects with type `Any` have a `foo` attribute, but the symbol `typing.Any` does not itself inhabit the type `Any`
help: This error may indicate that `X` was defined as `X = typing.Any` when `X: typing.Any` was intended


error[missing-attribute]: Special form `typing.Any` has no attribute `aaaaooooooo`
  --> src/mdtest_snippet.py:15:1
   |
15 | X.aaaaooooooo  # snapshot: missing-attribute
   | ^^^^^^^^^^^^^
help: Objects with type `Any` have an `aaaaooooooo` attribute, but the symbol `typing.Any` does not itself inhabit the type `Any`
help: This error may indicate that `X` was defined as `X = typing.Any` when `X: typing.Any` was intended


error[missing-attribute]: Special form `typing.LiteralString` has no attribute `startswith`
  --> src/mdtest_snippet.py:16:1
   |
16 | Foo.X.startswith  # snapshot: missing-attribute
   | ^^^^^^^^^^^^^^^^
help: Objects with type `LiteralString` have a `startswith` attribute, but the symbol `typing.LiteralString` does not itself inhabit the type `LiteralString`
help: This error may indicate that `Foo.X` was defined as `Foo.X = typing.LiteralString` when `Foo.X: typing.LiteralString` was intended


error[missing-attribute]: Special form `typing.LiteralString` has no attribute `startswith`
  --> src/mdtest_snippet.py:17:1
   |
17 | Foo.Bar().y.startswith  # snapshot: missing-attribute
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Objects with type `LiteralString` have a `startswith` attribute, but the symbol `typing.LiteralString` does not itself inhabit the type `LiteralString`
```
