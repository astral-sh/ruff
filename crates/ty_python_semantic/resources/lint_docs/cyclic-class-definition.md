## What it does

Checks for class definitions that inherit (directly or indirectly) from themselves.

## Why is it bad?

It is impossible to resolve a consistent [method resolution order] for a class that inherits from
itself.

## Examples

In a stub file, this diagnostic can be triggered simply using forward references:

`foo.pyi`:

```pyi
class A(B): ...  # error
class B(A): ...  # error
```

In `.py` files, the diagnostic can only occur if your code uses cyclic imports:

`a.py`:

```py
from b import B


class A(B): ...  # error
```

`b.py`:

```py
from a import A


class B(A): ...  # error
```

[method resolution order]: https://docs.python.org/3/glossary.html#term-method-resolution-order
