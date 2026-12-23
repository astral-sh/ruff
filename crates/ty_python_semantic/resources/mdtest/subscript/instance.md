# Instance subscript

## `__getitem__` unbound

```py
class NotSubscriptable: ...

# snapshot: not-subscriptable
a = NotSubscriptable()[0]
```

```snapshot
error[not-subscriptable]: Cannot subscript object of type `NotSubscriptable` with no `__getitem__` method
 --> src/mdtest_snippet.py:4:5
  |
4 | a = NotSubscriptable()[0]
  |     ^^^^^^^^^^^^^^^^^^^^^
```

## `__getitem__` not callable

```py
class NotSubscriptable:
    __getitem__ = None

# TODO: this would be more user-friendly if the `not-callable` diagnostic was
# transformed into a `not-subscriptable` diagnostic with a subdiagnostic explaining
# that this was because `__getitem__` was possibly not callable
#
# error: [not-callable] "Method `__getitem__` of type `None | Unknown` may not be callable on object of type `NotSubscriptable`"
a = NotSubscriptable()[0]
```

## Valid `__getitem__`

```py
class Identity:
    def __getitem__(self, index: int) -> int:
        return index

reveal_type(Identity()[0])  # revealed: int
```

## Slice bounds for user-defined `__getitem__`

```py
class IntegerSlices:
    def __getitem__(self, key: slice[int | None, int | None, int | None]) -> str:
        return ""

class ArbitrarySlices:
    def __getitem__(self, key: slice) -> str:
        return ""

def _(
    integer_slices: IntegerSlices,
    arbitrary_slices: ArbitrarySlices,
    bound: object,
    invalid_bound: float,
) -> None:
    integer_slices[invalid_bound:]  # error: [invalid-argument-type]
    arbitrary_slices[bound:bound:bound]
```

## Tuple keys

Each part of a multi-axis key is inferred in order, including expressions in slice bounds.

```toml
[environment]
python-version = "3.11"
```

```py
class Grid:
    def __getitem__(self, key: tuple[int, slice[int, None, None]]) -> str:
        return ""

def _(grid: Grid):
    reveal_type(grid[(row := 1), row:])  # revealed: str
    reveal_type(grid[*(1,), 2:])  # revealed: str
    grid[1, "x":]  # error: [invalid-argument-type]
    grid[1, (2,)[1] :]  # error: [index-out-of-bounds]
```

An annotated tuple can also supply element types for nested collections in a key.

```py
class Table:
    def __getitem__(self, key: tuple[int, tuple[list[str], int]]) -> bool:
        return True

def _(table: Table):
    key: tuple[int, tuple[list[str], int]] = (0, ([], 1))
    reveal_type(key[1][0])  # revealed: list[str]
    reveal_type(table[key])  # revealed: bool
```

## `__getitem__` union

```py
def _(flag: bool):
    class Identity:
        if flag:
            def __getitem__(self, index: int) -> int:
                return index

        else:
            def __getitem__(self, index: int) -> str:
                return str(index)

    reveal_type(Identity()[0])  # revealed: int | str
```

## Enum complement as overloaded `__getitem__` receiver

`overloaded.pyi`:

```pyi
from enum import Enum
from typing import Literal, overload

class Color(Enum):
    RED = 1
    GREEN = 2
    BLUE = 3

    @overload
    def __getitem__(self: Literal[Color.GREEN], index: int) -> int: ...
    @overload
    def __getitem__(self: Literal[Color.BLUE], index: int) -> str: ...
```

```py
from overloaded import Color

def _(color: Color):
    if color is Color.RED:
        return
    reveal_type(color[0])  # revealed: int | str
```

## Enum complement as overloaded subscript mutation receiver

`overloaded.pyi`:

```pyi
from enum import Enum
from typing import Literal, overload

class Color(Enum):
    RED = 1
    GREEN = 2
    BLUE = 3

    @overload
    def __setitem__(self: Literal[Color.GREEN], index: int, value: int) -> None: ...
    @overload
    def __setitem__(self: Literal[Color.BLUE], index: int, value: int) -> None: ...
    @overload
    def __delitem__(self: Literal[Color.GREEN], index: int) -> None: ...
    @overload
    def __delitem__(self: Literal[Color.BLUE], index: int) -> None: ...
```

```py
from typing import Literal

from overloaded import Color

def narrowed(color: Color):
    if color is Color.RED:
        return
    color[0] = 1
    del color[0]

def explicit(color: Literal[Color.GREEN, Color.BLUE]):
    color[0] = 1
    del color[0]
```

## `__getitem__` with invalid index argument

```py
class Identity:
    def __getitem__(self, index: int) -> int:
        return index

a = Identity()
# error: [invalid-argument-type] "Method `__getitem__` of type `bound method Identity.__getitem__(index: int) -> int` cannot be called with key of type `Literal["a"]` on object of type `Identity`"
a["a"]
```

## `__setitem__` with no `__getitem__`

```py
class NoGetitem:
    def __setitem__(self, index: int, value: int) -> None:
        pass

a = NoGetitem()
a[0] = 0
```

## Subscript store with no `__setitem__`

Even when the assignment is invalid, we still infer the types of the key and the value.

```py
class NoSetitem: ...

a = NoSetitem()
# error: [invalid-assignment] "Cannot assign to a subscript on an object of type `NoSetitem`"
# revealed: Literal[0]
a[reveal_type(0)] = reveal_type("value")  # revealed: Literal["value"]

def write(out: object) -> None:
    if out is not None:
        out[0] = 1  # error: [invalid-assignment]
```

## `__setitem__` not callable

```py
class NoSetitem:
    __setitem__ = None

a = NoSetitem()
a[0] = 0  # error: "Method `__setitem__` of type `None | Unknown` may not be callable on object of type `NoSetitem`"
```

## Valid `__setitem__` method

```py
class Identity:
    def __setitem__(self, index: int, value: int) -> None:
        pass

a = Identity()
a[0] = 0
```

## `__setitem__` with invalid index argument

```py
class Identity:
    def __setitem__(self, index: int, value: int) -> None:
        pass

a = Identity()
# error: [invalid-assignment] "Invalid subscript assignment with key of type `Literal["a"]` and value of type `Literal[0]` on object of type `Identity`"
a["a"] = 0
```
