# If statements

## Simple if

```py
def _(flag: bool):
    y = 1
    y = 2

    if flag:
        y = 3

    reveal_type(y)  # revealed: Literal[2, 3]
```

## Simple if-elif-else

```py
def _(flag: bool, flag2: bool):
    y = 1
    y = 2

    if flag:
        y = 3
    elif flag2:
        y = 4
    else:
        r = y
        y = 5
        s = y
    x = y

    reveal_type(x)  # revealed: Literal[3, 4, 5]

    # revealed: Literal[2]
    # error: [possibly-unresolved-reference]
    reveal_type(r)

    # revealed: Literal[5]
    # error: [possibly-unresolved-reference]
    reveal_type(s)
```

## Single symbol across if-elif-else

```py
def _(flag: bool, flag2: bool):
    if flag:
        y = 1
    elif flag2:
        y = 2
    else:
        y = 3

    reveal_type(y)  # revealed: Literal[1, 2, 3]
```

## if-elif-else without else assignment

```py
def _(flag: bool, flag2: bool):
    y = 0

    if flag:
        y = 1
    elif flag2:
        y = 2
    else:
        pass

    reveal_type(y)  # revealed: Literal[0, 1, 2]
```

## if-elif-else with intervening assignment

```py
def _(flag: bool, flag2: bool):
    y = 0

    if flag:
        y = 1
        z = 3
    elif flag2:
        y = 2
    else:
        pass

    reveal_type(y)  # revealed: Literal[0, 1, 2]
```

## Nested if statement

```py
def _(flag: bool, flag2: bool):
    y = 0

    if flag:
        if flag2:
            y = 1

    reveal_type(y)  # revealed: Literal[0, 1]
```

## if-elif without else

```py
def _(flag: bool, flag2: bool):
    y = 1
    y = 2

    if flag:
        y = 3
    elif flag2:
        y = 4

    reveal_type(y)  # revealed: Literal[2, 3, 4]
```

## if-elif with assignment expressions in tests

```py
def check(x: int) -> bool:
    return bool(x)

if check(x := 1):
    x = 2
elif check(x := 3):
    x = 4

reveal_type(x)  # revealed: Literal[2, 3, 4]
```

## constraints apply to later test expressions

```py
from typing import Literal

def check(x) -> bool:
    return bool(x)

def _(x: Literal[1] | None):
    y = 0

    if x is None:
        pass
    elif check(y := x):
        pass

    reveal_type(y)  # revealed: Literal[0, 1]
```

## Condition with object that implements `__bool__` incorrectly

```py
class NotBoolable:
    __bool__: int = 3

# error: [unsupported-bool-conversion] "Boolean conversion is not supported for type `NotBoolable`"
if NotBoolable():
    pass
# error: [unsupported-bool-conversion] "Boolean conversion is not supported for type `NotBoolable`"
elif NotBoolable():
    pass
```

## Repeated checks in nested conditions

An object can belong to several of these classes. Each outer test can split the remaining
possibilities again, even though the inner test always checks the same condition. Once we rule out
the earlier classes, the only restriction is that an instance of `Last` must be `Ready`.

```py
class Ready: ...
class Earlier: ...
class A(Earlier): ...
class B(Earlier): ...
class C(Earlier): ...
class D(Earlier): ...
class E(Earlier): ...
class F(Earlier): ...
class Last: ...

def check(x: object):
    if isinstance(x, A):
        if not isinstance(x, Ready):
            return
    if isinstance(x, B):
        if not isinstance(x, Ready):
            return
    if isinstance(x, C):
        if not isinstance(x, Ready):
            return
    if isinstance(x, D):
        if not isinstance(x, Ready):
            return
    if isinstance(x, E):
        if not isinstance(x, Ready):
            return
    if isinstance(x, F):
        if not isinstance(x, Ready):
            return
    if isinstance(x, Last):
        if not isinstance(x, Ready):
            return

    if not isinstance(x, Earlier):
        reveal_type(x)  # revealed: (~Last & ~Earlier) | (Ready & ~Earlier)
```

Here a `Handler` can never be a `ReadyText`. Applying the check for `Extra` on each path before
combining them lets us retain the handler's signature and diagnose the missing argument.

```py
class Text(str): ...
class ReadyText(str): ...
class Extra: ...

class Handler(bytes):
    def __call__(self, data: bytes) -> None: ...

def dispatch(x: object):
    if x is None:
        return
    if isinstance(x, Text):
        if isinstance(x, ReadyText):
            return
    if isinstance(x, Handler):
        if isinstance(x, ReadyText):
            return
    if isinstance(x, Extra) and callable(x):
        x()  # error: [missing-argument] "data"
```
