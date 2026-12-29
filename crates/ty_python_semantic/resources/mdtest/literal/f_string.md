# f-strings

## Expression

```py
from typing_extensions import Annotated, Literal

def _(x: Literal[0], y: str, z: Literal[False]):
    reveal_type(f"hello")  # revealed: Literal["hello"]
    reveal_type(f"h {x}")  # revealed: Literal["h 0"]
    reveal_type("one " f"single " f"literal")  # revealed: Literal["one single literal"]  # fmt:skip
    reveal_type("first " f"second({x})" f" third")  # revealed: Literal["first second(0) third"]  # fmt:skip
    reveal_type(f"-{y}-")  # revealed: str
    reveal_type(f"-{y}-" f"--" "--")  # revealed: str  # fmt:skip
    reveal_type(f"{z} == {False} is {True}")  # revealed: Literal["False == False is True"]

    # The string representation of `Annotated` includes the value of `y`.
    reveal_type(f"{Annotated[int, y]}")  # revealed: str
```

## Narrowed enum complements

```py
from enum import Enum

class Color(Enum):
    RED = 1
    BLUE = 2

def _(color: Color):
    if color is Color.RED:
        return

    reveal_type(f"{color}")  # revealed: Literal["Color.BLUE"]
```

## Conversion Flags

```py
string = "hello"

# TODO: should be `Literal["'hello'"]`
reveal_type(f"{string!r}")  # revealed: str
```

## Debug Specifier

The `=` specifier causes the expression text and value to be included in the output:

```py
# f"{1=}" evaluates to "1=1", but we fall back to `str` for now
reveal_type(f"{1=}")  # revealed: str
reveal_type(f"value: {42=}")  # revealed: str
```

## Format Specifiers

```py
# TODO: should be `Literal["01"]`
reveal_type(f"{1:02}")  # revealed: str
```
