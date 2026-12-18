# Unary not

## None

```py
reveal_type(not None)  # revealed: Literal[True]

reveal_type(not not None)  # revealed: Literal[False]
```

## Function

```py
from typing_extensions import reveal_type

def f():
    return 1

# error: [redundant-condition] "always truthy"
reveal_type(not f)  # revealed: Literal[False]

# error: [redundant-condition] "always truthy"
reveal_type(not reveal_type)  # revealed: Literal[False]
```

## Module

```py
import b
import warnings

# error: [redundant-condition] "always truthy"
reveal_type(not b)  # revealed: Literal[False]

# error: [redundant-condition] "always truthy"
reveal_type(not warnings)  # revealed: Literal[False]
```

`b.py`:

```py
y = 1
```

## Dynamic

```py
from typing import Any

def _(value: Any) -> None:
    result = not value
    reveal_type(result)  # revealed: bool
    result.nonexistent()  # error: [missing-attribute] "Object of type `bool` has no attribute `nonexistent`"
```

## Union

```py
def _(flag: bool):
    if flag:
        p = 1
        q = 3.3
        r = "hello"
        s = "world"
        t = 0
    else:
        p = "hello"
        q = 4
        r = ""
        s = 0
        t = ""
    
    # error: [redundant-condition] "always truthy"
    reveal_type(not p)  # revealed: Literal[False]

    reveal_type(not q)  # revealed: bool
    reveal_type(not r)  # revealed: bool
    reveal_type(not s)  # revealed: bool

    # error: [redundant-condition] "always falsy"
    reveal_type(not t)  # revealed: Literal[True]
```

## Integer literal

```py
reveal_type(not 1)  # revealed: Literal[False]
reveal_type(not 1234567890987654321)  # revealed: Literal[False]
reveal_type(not 0)  # revealed: Literal[True]
reveal_type(not -1)  # revealed: Literal[False]
reveal_type(not -1234567890987654321)  # revealed: Literal[False]
reveal_type(not --987)  # revealed: Literal[False]
```

Even when an integer literal is too large for ty to infer a literal type, we know it's nonzero.

```py
reveal_type(9223372036854775808)  # revealed: int
reveal_type(not 9223372036854775808)  # revealed: Literal[False]
reveal_type(2 if 9223372036854775808 else 1)  # revealed: Literal[2]
reveal_type(1 if not 9223372036854775808 else 2)  # revealed: Literal[2]
```

## Float and imaginary literals

When the operand of `not` is a float or imaginary literal, ty knows whether it's zero.

```py
reveal_type(not 0.5)  # revealed: Literal[False]
reveal_type(not 0j)  # revealed: Literal[True]
```

## Boolean literal

```py
w = True
reveal_type(w)  # revealed: Literal[True]

x = False
reveal_type(x)  # revealed: Literal[False]

reveal_type(not w)  # revealed: Literal[False]

reveal_type(not x)  # revealed: Literal[True]
```

## String literal

```py
# error: [redundant-condition] "always truthy"
reveal_type(not "hello")  # revealed: Literal[False]
# error: [redundant-condition] "always falsy"
reveal_type(not "")  # revealed: Literal[True]
# error: [redundant-condition] "always truthy"
reveal_type(not "0")  # revealed: Literal[False]
# error: [redundant-condition] "always truthy"
reveal_type(not "hello" + "world")  # revealed: Literal[False]
```

## Bytes literal

```py
# error: [redundant-condition] "always truthy"
reveal_type(not b"hello")  # revealed: Literal[False]
# error: [redundant-condition] "always falsy"
reveal_type(not b"")  # revealed: Literal[True]
# error: [redundant-condition] "always truthy"
reveal_type(not b"0")  # revealed: Literal[False]
# error: [redundant-condition] "always truthy"
reveal_type(not b"hello" + b"world")  # revealed: Literal[False]
```

## Tuple

```py
# error: [redundant-condition] "Expression `(1,)` is always truthy (has type `tuple[Literal[1]]`)"
reveal_type(not (1,))  # revealed: Literal[False]
# error: [redundant-condition] "Expression `(1, 2)` is always truthy (has type `tuple[Literal[1], Literal[2]]`)"
reveal_type(not (1, 2))  # revealed: Literal[False]
# error: [redundant-condition] "Expression `(1, 2, 3)` is always truthy (has type `tuple[Literal[1], Literal[2], Literal[3]]`)"
reveal_type(not (1, 2, 3))  # revealed: Literal[False]
# error: [redundant-condition] "Expression `()` is always falsy (has type `tuple[()]`)"
reveal_type(not ())  # revealed: Literal[True]
# error: [redundant-condition] "always truthy"
reveal_type(not ("hello",))  # revealed: Literal[False]
# error: [redundant-condition] "always truthy"
reveal_type(not (1, "hello"))  # revealed: Literal[False]
```

## Instance

Not operator is inferred based on
<https://docs.python.org/3/library/stdtypes.html#truth-value-testing>. An instance is True or False
if the `__bool__` method says so.

At runtime, the `__len__` method is a fallback for `__bool__`, but we can't make use of that. If we
have a class that defines `__len__` but not `__bool__`, it is possible that any subclass could add a
`__bool__` method that would invalidate whatever conclusion we drew from `__len__`. So instances of
classes without a `__bool__` method, with or without `__len__`, must be inferred as unknown
truthiness.

```py
from typing import Literal

class AlwaysTrue:
    def __bool__(self) -> Literal[True]:
        return True

# error: [redundant-condition] "always truthy"
# revealed: Literal[False]
reveal_type(not AlwaysTrue())

class AlwaysFalse:
    def __bool__(self) -> Literal[False]:
        return False

# error: [redundant-condition] "always falsy"
# revealed: Literal[True]
reveal_type(not AlwaysFalse())

# At runtime, no `__bool__` and no `__len__` means truthy, but we can't rely on that, because
# a subclass could add a `__bool__` method.
class NoBoolMethod: ...

# revealed: bool
reveal_type(not NoBoolMethod())

# And we can't rely on `__len__` for the same reason: a subclass could add `__bool__`.
class LenZero:
    def __len__(self) -> Literal[0]:
        return 0

# revealed: bool
reveal_type(not LenZero())

class LenNonZero:
    def __len__(self) -> Literal[1]:
        return 1

# revealed: bool
reveal_type(not LenNonZero())

class WithBothLenAndBool1:
    def __bool__(self) -> Literal[False]:
        return False

    def __len__(self) -> Literal[2]:
        return 2

# error: [redundant-condition] "always falsy"
# revealed: Literal[True]
reveal_type(not WithBothLenAndBool1())

class WithBothLenAndBool2:
    def __bool__(self) -> Literal[True]:
        return True

    def __len__(self) -> Literal[0]:
        return 0

# error: [redundant-condition]
# revealed: Literal[False]
reveal_type(not WithBothLenAndBool2())

class MethodBoolInvalid:
    def __bool__(self) -> int:
        return 0

# error: [unsupported-bool-conversion] "Boolean conversion is not supported for type `MethodBoolInvalid`"
# revealed: bool
reveal_type(not MethodBoolInvalid())

# Don't trust a possibly-unbound `__bool__` method:
def get_flag() -> bool:
    return True

class PossiblyUnboundBool:
    if get_flag():
        def __bool__(self) -> Literal[False]:
            return False

# revealed: bool
reveal_type(not PossiblyUnboundBool())
```

## Object that implements `__bool__` incorrectly

```py
class NotBoolable:
    __bool__: int = 3

# snapshot: unsupported-bool-conversion
not NotBoolable()
```

```snapshot
error[unsupported-bool-conversion]: Boolean conversion is not supported for type `NotBoolable`
 --> src/mdtest_snippet.py:5:1
  |
5 | not NotBoolable()
  | ^^^^^^^^^^^^^^^^^
info: `__bool__` on `NotBoolable` must be callable
```
