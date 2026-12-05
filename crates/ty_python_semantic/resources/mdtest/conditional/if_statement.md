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

## Returning branches

A returning branch cannot change the bindings seen by later clauses or after the statement.

```py
def _(first: bool, second: bool, third: bool):
    value = 0
    if first:
        value = 1
        return value
    elif second:
        reveal_type(value)  # revealed: Literal[0]
        value = 2
    elif third:
        value = 3
        return value
    else:
        reveal_type(value)  # revealed: Literal[0]
        value = 4

    reveal_type(value)  # revealed: Literal[2, 4]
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
possibilities again, even though the inner test always checks the same condition. We keep both
outcomes of the final test. An instance of `Last` can reach the end only if it is `Ready`.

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
        reveal_type(x)  # revealed: (~Last & ~Earlier) | (Ready & Last & ~Earlier)
```

Each of the seven exceptions and `Earlier` can match `Last` or miss it. This gives 16 alternatives
known to exclude `Ready` when we reach the check for `Callback`. A checkpoint can split one of them,
`Earlier & ~Last & ~Ready`, into `A` and `~A` paths, raising the count to 17. Counting after joining
the earlier paths lets us keep the signature of `Callback` and diagnose the missing argument, even
with the intervening `None` check.

```py
Errors = OSError | TypeError | ValueError | ImportError | RuntimeError | SyntaxError | KeyError

class Callback:
    def __call__(self, data: bytes) -> None: ...

def call(x: Earlier | Errors | bool | None):
    # These tests add predicates for x, but both paths reach the first guard.
    if x is None or x is True or x is False:
        pass
    if isinstance(x, bool):
        return
    if not isinstance(x, A):
        if isinstance(x, Ready):
            return
    if not isinstance(x, Last):
        if x is None:
            return
        if isinstance(x, Ready):
            return
    if isinstance(x, Callback):
        if isinstance(x, Ready):
            return
    if isinstance(x, B):
        if isinstance(x, Ready):
            return
    if not isinstance(x, Errors | A | B | Last) and callable(x):
        x()  # error: [missing-argument] "data"
```

Each of the 17 exceptions can overlap with `Callback`. Rechecking `Callback` adds no new
possibilities. When we test `A` again, the existing `A & BaseException & Callback & ~Ready` path
covers the `A` part of every `E & Callback & ~Ready` path for an exception `E`. Keeping both
outcomes of the `Callback` test lets us diagnose the call on a `ValueError` that inherits from it.

```py
MoreErrors = AttributeError | BufferError | EOFError | MemoryError | NameError | ReferenceError
Cases = Errors | MoreErrors | ArithmeticError | AssertionError | SystemError | Warning

def repeat(x: Cases | A):
    if not isinstance(x, A):
        if isinstance(x, Ready):
            return
    if isinstance(x, BaseException):
        if isinstance(x, Ready):
            return
    if isinstance(x, Callback):
        if isinstance(x, Ready):
            return
    if isinstance(x, Callback):
        if isinstance(x, Ready):
            return
    if not isinstance(x, A):
        if isinstance(x, Ready):
            return
    if not isinstance(x, A) and isinstance(x, ValueError) and callable(x):
        x()  # error: [missing-argument] "data"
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

## Filtering after a repeated condition crosses a checkpoint

The extra classes give us more than 16 pairs of tagged and untagged alternatives. No later branch
repeats the guard, so we keep the split on `Tagged` across the checkpoint. Each `Handler`
alternative then matches one overload of `classify`. Combining them into `Handler` would lose that
distinction. Combining `Handler` with `bytes & ~Handler` would also lose the call signature.

```py
from typing import final, overload
from ty_extensions import Intersection, Not

class Tagged(bytes): ...
class Extra: ...

@final
class Ready(bytes): ...

class Handler(bytes):
    def __call__(self, data: bytes) -> None: ...

class C0: ...
class C1: ...
class C2: ...
class C3: ...
class C4: ...
class C5: ...
class C6: ...
class C7: ...
class C8: ...
class C9: ...
class C10: ...
class C11: ...
class C12: ...
class C13: ...
class C14: ...
class C15: ...
class C16: ...

Others = C0 | C1 | C2 | C3 | C4 | C5 | C6 | C7 | C8 | C9 | C10 | C11 | C12 | C13 | C14 | C15 | C16
Data = Intersection[bytes, Not[Handler]] | Intersection[Handler, Tagged] | Intersection[Handler, Not[Tagged]]

@overload
def classify(x: Tagged) -> int: ...
@overload
def classify(x: Not[Tagged]) -> str: ...
def classify(x: object) -> int | str:
    return 1 if isinstance(x, Tagged) else ""

def dispatch(x: Data | Others | None, flag: bool):
    # Move a narrowing checkpoint between the repeated test and the call.
    if flag:
        pass
    if flag:
        pass
    if flag:
        pass

    if x is None:
        return
    if isinstance(x, str):
        if isinstance(x, Ready):
            return
    if isinstance(x, Tagged):
        if isinstance(x, Ready):
            return
    if isinstance(x, Extra) and callable(x):
        if isinstance(x, Handler):
            reveal_type(classify(x))  # revealed: str | int
        if not isinstance(x, Tagged):
            x()  # error: [missing-argument] "data"
```
