## What it does

Checks for expressions that are used as [type expressions] but cannot validly be interpreted as
such.

## Why is this bad?

Such expressions cannot be understood by ty. In some cases, they might raise errors at runtime.

## Examples

```python
from typing import Annotated

# Int literals are not allowed in this context in type expressions
a: list[1]  # error
# `Annotated` expects at least two arguments
b: Annotated[int]  # error
```

[type expressions]: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions

## Fix safety

This rule offers several fixes that replace an invalid type expression with the valid one it most
likely meant:

- A literal value such as `1` or `b"data"` is wrapped in `Literal[...]`, importing `Literal` if
    needed.
- `[int]` is replaced with `list[int]`, `(int, str)` with `tuple[int, str]`, `{int}` with
    `set[int]`, and `{str: int}` with `dict[str, int]`.
- A module such as `datetime` is replaced with the class of the same name inside it, such as
    `datetime.datetime`.
- `Callable[[...], int]` is replaced with `Callable[..., int]`.
- `LiteralString[...]` is replaced with `Literal[...]`.

These fixes are always marked as unsafe because ty can only guess what you meant, and changing an
annotation can change the behavior of code that evaluates annotations at runtime, such as
`dataclasses` or `typing.get_type_hints()`.
