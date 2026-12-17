# Unsupported base for dynamic `type()` classes

## `@final` class

Classes decorated with `@final` cannot be subclassed:

```py
from typing import final

@final
class FinalClass:
    pass

X = type("X", (FinalClass,), {})  # snapshot: subclass-of-final-class
```

```snapshot
error[subclass-of-final-class]: Class `X` cannot inherit from final class `FinalClass`
 --> src/mdtest_snippet.py:7:16
  |
7 | X = type("X", (FinalClass,), {})  # snapshot: subclass-of-final-class
  |                ^^^^^^^^^^
```

## `Generic` base

Dynamic classes created via `type()` cannot inherit from `Generic`:

```py
from typing import Generic, TypeVar

T = TypeVar("T")

X = type("X", (Generic[T],), {})  # snapshot: invalid-base
```

```snapshot
error[invalid-base]: Invalid base for class created via `type()`
 --> src/mdtest_snippet.py:5:16
  |
5 | X = type("X", (Generic[T],), {})  # snapshot: invalid-base
  |                ^^^^^^^^^^ Has type `<special-form 'typing.Generic[T]'>`
info: Classes created via `type()` cannot be generic
info: Consider using `class X(Generic[...]): ...` instead
```

## `Protocol` base

Dynamic classes created via `type()` cannot inherit from `Protocol`:

```py
from typing import Protocol

X = type("X", (Protocol,), {})  # snapshot: unsupported-dynamic-base
```

```snapshot
info[unsupported-dynamic-base]: Unsupported base for class created via `type()`
 --> src/mdtest_snippet.py:3:16
  |
3 | X = type("X", (Protocol,), {})  # snapshot: unsupported-dynamic-base
  |                ^^^^^^^^ Has type `<special-form 'typing.Protocol'>`
info: Classes created via `type()` cannot be protocols
info: Consider using `class X(Protocol): ...` instead
```

## `TypedDict` base

Dynamic classes created via `type()` cannot inherit from `TypedDict` directly. Use
`TypedDict("Name", ...)` instead:

```py
from typing_extensions import TypedDict

X = type("X", (TypedDict,), {})  # snapshot: invalid-base
```

```snapshot
error[invalid-base]: Invalid base for class created via `type()`
 --> src/mdtest_snippet.py:3:16
  |
3 | X = type("X", (TypedDict,), {})  # snapshot: invalid-base
  |                ^^^^^^^^^ Has type `<special-form 'typing_extensions.TypedDict'>`
info: Classes created via `type()` cannot be TypedDicts
info: Consider using `TypedDict("X", {})` instead
```

## Enum base

Dynamic classes created via `type()` cannot inherit from Enum classes because `EnumMeta` expects
special dict attributes that `type()` doesn't provide:

```py
from enum import Enum

class MyEnum(Enum):
    pass

X = type("X", (MyEnum,), {})  # snapshot: invalid-base
```

```snapshot
error[invalid-base]: Invalid base for class created via `type()`
 --> src/mdtest_snippet.py:6:16
  |
6 | X = type("X", (MyEnum,), {})  # snapshot: invalid-base
  |                ^^^^^^ Has type `<class 'MyEnum'>`
info: Creating an enum class via `type()` is not supported
info: Consider using `Enum("X", [])` instead
```

## Enum with members

Enums with members are final and cannot be subclassed at all:

```py
from enum import Enum

class Color(Enum):
    RED = 1
    GREEN = 2

X = type("X", (Color,), {})  # snapshot: subclass-of-final-class
```

```snapshot
error[subclass-of-final-class]: Class `X` cannot inherit from final class `Color`
 --> src/mdtest_snippet.py:7:16
  |
7 | X = type("X", (Color,), {})  # snapshot: subclass-of-final-class
  |                ^^^^^
```
