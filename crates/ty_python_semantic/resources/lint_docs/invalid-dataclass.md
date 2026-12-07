## What it does

Checks for invalid applications of the `@dataclass` decorator.

## Why is this bad?

Applying `@dataclass` with incompatible arguments raises an exception while creating the class:

- `order=True` with `eq=False`
- `weakref_slot=True` with `slots=False`
- `slots=True` when the class already defines `__slots__`

Applying `@dataclass` to a class that inherits from `NamedTuple`, `TypedDict`, `Enum`, or `Protocol`
is also invalid:

- `NamedTuple` classes will raise an exception at runtime when instantiating the class.
- `Enum` classes with `@dataclass` are [explicitly not supported] at runtime.
- `Protocol` classes define interfaces and cannot be instantiated.
- `TypedDict` classes always create instances of `dict` at runtime when they are instantiated, so
    applying the `@dataclass` decorator to these classes serves no useful purpose and is likely a
    mistake.

## Examples

```python
from dataclasses import dataclass
from typing import NamedTuple


@dataclass(order=True, eq=False)  # error: [invalid-dataclass]
class Ordered: ...


@dataclass
class Foo(NamedTuple):  # error: [invalid-dataclass]
    x: int
```

See: <https://docs.python.org/3/library/dataclasses.html#dataclasses.dataclass>

## Rule history

- v0.0.105: `invalid-dataclass-post-init` was split into a separate rule.

[explicitly not supported]: https://docs.python.org/3/howto/enum.html#dataclass-support
