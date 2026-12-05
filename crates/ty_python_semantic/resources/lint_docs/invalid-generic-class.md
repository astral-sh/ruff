## What it does

Checks for the creation of invalid generic classes

## Why is this bad?

There are several requirements that you must follow when defining a generic class. Many of these
result in `TypeError` being raised at runtime if they are violated.

## Examples

```toml
[environment]
python-version = "3.12"
```

```python
from typing_extensions import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U", default=int)


# class uses both PEP-695 syntax and legacy syntax
class C[U](Generic[T]): ...  # error


# type parameter with default comes before type parameter without default
class D(Generic[U, T]): ...  # error
```

## References

- [Typing spec: Generics](https://typing.python.org/en/latest/spec/generics.html#introduction)

## Fix safety

If a `Protocol[...]` base repeats the same type parameters as a `Generic[...]` base or the class's
PEP 695 type parameters, this rule's fix removes the type parameters from the `Protocol` base. The
fix is always marked as unsafe because it changes the class's bases, which code that inspects the
class at runtime (for example, through `__orig_bases__`) can observe.
