# `getattr`

Typeshed annotates `getattr` as returning `Any`. If the attribute name is a string literal, we look
up the attribute and infer a more precise type.

## Known attributes

`getattr(obj, "x")` has the same type as `obj.x`:

```py
class C:
    declared: int
    optional: str | None = None

    def __init__(self) -> None:
        self.inferred = 1

    def method(self) -> str:
        return ""

    @property
    def prop(self) -> bytes:
        return b""

def _(c: C) -> None:
    reveal_type(getattr(c, "declared"))  # revealed: int
    reveal_type(getattr(c, "optional"))  # revealed: str | None
    reveal_type(getattr(c, "inferred"))  # revealed: int
    reveal_type(getattr(c, "method"))  # revealed: bound method C.method() -> str
    reveal_type(getattr(c, "prop"))  # revealed: bytes
```

This includes descriptors and custom `__getattr__` methods:

```py
class Descriptor:
    def __get__(self, instance: object, owner: type) -> str:
        return ""

class HasDescriptor:
    descriptor = Descriptor()

class CustomGetattr:
    def __getattr__(self, name: str) -> float:
        return 1.0

reveal_type(getattr(HasDescriptor(), "descriptor"))  # revealed: str
reveal_type(getattr(CustomGetattr(), "anything"))  # revealed: float
```

## Default values

The type of the default is always part of the result, even if we consider the attribute to be
defined. We do not track whether an attribute has been assigned yet, and `getattr` with a default is
a common way to handle an attribute that might be missing:

```py
class C:
    x: int
    items: list[int]

def _(c: C, default: str | None) -> None:
    reveal_type(getattr(c, "x", None))  # revealed: int | None
    reveal_type(getattr(c, "x", ""))  # revealed: int | Literal[""]
    reveal_type(getattr(c, "x", default))  # revealed: int | str | None
    reveal_type(getattr(c, "items", []))  # revealed: list[int] | list[Any]
```

The branch that initializes an attribute on first access is therefore reachable:

```py
class Lazy:
    @property
    def value(self) -> int:
        if getattr(self, "_value", None) is None:
            reveal_type(self)  # revealed: Self@value
            self._value = 1
        return self._value
```

An attribute can also be defined in terms of its own previous value:

```py
class Counter:
    def increment(self) -> None:
        self.count = getattr(self, "count", 0) + 1
        reveal_type(self.count)  # revealed: int
```

## Unknown attributes

`getattr` is often used to read attributes that the type of the object does not declare. We do not
report an error, and fall back to the return type in typeshed:

```py
class C: ...

def _(c: C) -> None:
    reveal_type(getattr(c, "unknown"))  # revealed: Any
    reveal_type(getattr(c, "unknown", None))  # revealed: Any | None
    getattr(c, "unknown").anything  # ok
```

The same applies if we only know that the attribute exists because of a `hasattr` check. Accessing
the attribute directly gives `object` in this case:

```py
def _(c: C) -> None:
    if hasattr(c, "close"):
        reveal_type(c.close)  # revealed: object
        reveal_type(getattr(c, "close"))  # revealed: Any
        getattr(c, "close")()  # ok
```

## Possibly missing attributes

```py
def _(flag: bool) -> None:
    class C:
        if flag:
            x: int = 1

    reveal_type(getattr(C, "x"))  # revealed: int | Any
    reveal_type(getattr(C, "x", None))  # revealed: int | Any | None
```

## Attribute names that are not a single literal

```toml
[environment]
python-version = "3.13"
```

If the name is not known, we fall back to the return type in typeshed:

```py
class C:
    a: int
    b: str

def _(c: C, name: str) -> None:
    reveal_type(getattr(c, name))  # revealed: Any
    reveal_type(getattr(c, name, None))  # revealed: Any | None
```

A name can also have a literal type without being written as a literal in the call:

```py
from typing import Literal

type A = Literal["a"]

def _(c: C, name: Literal["a"], alias: A) -> None:
    reveal_type(getattr(c, name))  # revealed: int
    reveal_type(getattr(c, alias))  # revealed: int
```

We also fall back to `Any` for a union of literals. A union of the attribute types would be correct,
but it would not record which attribute belongs to which name. This would lead to false positives in
code that uses different arguments for each name:

```py
class Shape:
    def move(self, distance: int) -> None: ...
    def rename(self, name: str) -> None: ...

def _(shape: Shape, name: Literal["move", "rename"]) -> None:
    reveal_type(getattr(shape, name))  # revealed: Any
    reveal_type(getattr(shape, name, None))  # revealed: Any | None

    for method, argument in (("move", 1), ("rename", "square")):
        getattr(shape, method)(argument)  # ok
```

## Unions of objects

```py
class A:
    common: int
    only_on_a: int

class B:
    common: str

def _(obj: A | B) -> None:
    reveal_type(getattr(obj, "common"))  # revealed: int | str
    reveal_type(getattr(obj, "common", None))  # revealed: int | str | None
    reveal_type(getattr(obj, "only_on_a"))  # revealed: int | Any
    reveal_type(getattr(obj, "only_on_a", None))  # revealed: int | Any | None
```

## Dynamic objects

```py
from typing import Any

def _(obj: Any) -> None:
    reveal_type(getattr(obj, "x"))  # revealed: Any
    reveal_type(getattr(obj, "x", None))  # revealed: Any | None
```

## Modules

```py
import sys

reveal_type(getattr(sys, "argv"))  # revealed: list[str]
reveal_type(getattr(sys, "frozen", False))  # revealed: Any | bool
```

## Class objects

```py
class Meta(type):
    meta_attribute: int = 1

class C(metaclass=Meta):
    attribute: str = ""

    def method(self) -> None: ...

def _(cls: type[C]) -> None:
    reveal_type(getattr(C, "attribute"))  # revealed: str
    reveal_type(getattr(C, "meta_attribute"))  # revealed: int
    reveal_type(getattr(C, "method"))  # revealed: def method(self) -> None
    reveal_type(getattr(cls, "attribute"))  # revealed: str
    reveal_type(getattr(cls, "__name__"))  # revealed: str
```

## Narrowing the result

```toml
[rules]
truthiness-test-of-none-union = "ignore"
```

A truthiness check removes `None` and the empty string, but keeps the type of the attribute:

```py
def documentation(target: type[object]) -> None:
    doc = getattr(target, "__doc__", "")
    reveal_type(doc)  # revealed: str | None
    if doc:
        reveal_type(doc)  # revealed: str & ~AlwaysFalsy
        doc.nonexistent()  # error: [missing-attribute]
```

Narrowing an attribute does not affect a later `getattr` call:

```py
class C:
    x: int | None

def _(c: C) -> None:
    if c.x is not None:
        reveal_type(c.x)  # revealed: int
        # TODO: this could be `int`
        reveal_type(getattr(c, "x"))  # revealed: int | None
```

## Invalid calls

```py
class C:
    x: int

getattr(C())  # error: [no-matching-overload]
getattr(C(), 1)  # error: [invalid-argument-type]
getattr(C(), "x", None, None)  # error: [no-matching-overload]
```
