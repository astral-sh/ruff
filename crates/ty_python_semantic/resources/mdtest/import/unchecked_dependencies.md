# Function bodies in unchecked dependencies

ty can defer indexing a function body in a file it doesn't check. Callers still need the signature
and any types that depend on the body.

```toml
[environment]
extra-paths = ["/deps"]
python-version = "3.12"
```

## Signatures across a circular import

`/deps/dependency.py`:

```py
from other import width

DEFAULT_WIDTH = 4

def format_size(size: int = 0) -> str:
    label = str(size)
    return label.zfill(width())
```

`/deps/other.py`:

```py
import dependency

def width() -> int:
    return dependency.DEFAULT_WIDTH
```

```py
from dependency import format_size

reveal_type(format_size())  # revealed: str
format_size("large")  # error: [invalid-argument-type]
```

## Return type inference follows the dependency's settings

`/deps/ordinary.py`:

```py
def answer():
    value = 42
    return value
```

`/deps/inferred.py`:

```py
# /// script
# [tool.ty.analysis]
# return-type-inference = "always"
# ///

def answer():
    value = 42
    return value
```

```py
import ordinary
import inferred

reveal_type(ordinary.answer())  # revealed: Unknown
reveal_type(inferred.answer())  # revealed: Literal[42]
```

## Calling a stub from a deferred body

`/deps/codec.pyi`:

```pyi
def decode(*, data: bytes) -> str: ...
```

`/deps/reader.py`:

```py
# /// script
# [tool.ty.analysis]
# return-type-inference = "always"
# ///

from codec import decode

def read(data: bytes):
    return decode(data=data)
```

```py
from reader import read

reveal_type(read(b""))  # revealed: str
```

## Bindings visible outside a function

`/deps/dependency.py`:

```py
state = 0

def change() -> None:
    global state
    state = "written"

class User:
    def configure(self) -> None:
        self.number: int = 42
```

```py
from dependency import User, state

reveal_type(state)  # revealed: Literal[0, "written"]
reveal_type(User().number)  # revealed: int
```

## Generator functions

`/deps/dependency.py`:

```py
from collections.abc import Iterator

def numbers() -> Iterator[int]:
    yield 1
```

```py
from dependency import numbers

reveal_type(next(numbers()))  # revealed: int
```

## Implicitly abstract protocol methods

`/deps/dependency.py`:

```py
from typing import Protocol

class Reader(Protocol):
    def read(self) -> str:
        raise NotImplementedError
```

```py
from dependency import Reader

class EmptyReader(Reader): ...

EmptyReader()  # error: [abstract-class-instantiation]
```

## Attributes read through the receiver

Reading a dynamic attribute makes it visible when we enumerate the class's members, even if the
method calls its first parameter something other than `self`.

`/deps/dependency.py`:

```py
class Proxy:
    def __getattr__(self, name: str) -> str:
        return name

    def peek(this) -> str:
        return this.dynamic
```

```py
from dependency import Proxy
from ty_extensions import static_assert
from ty_extensions._internal import has_member

static_assert(has_member(Proxy(), "dynamic"))
```

## A descriptor read affects inferred variance

`/deps/dependency.py`:

```py
from typing import Generic, TypeVar

T = TypeVar("T", infer_variance=True)

class Descriptor(Generic[T]):
    value: T
    def __get__(self, obj: object, owner: type) -> None: ...

class Box(Generic[T]):
    field: Descriptor[T]

    def peek(self) -> None:
        print(self.field)
```

```py
from dependency import Box

def widen(box: Box[int]) -> Box[object]:
    return box  # error: [invalid-explicit-return]
```

## A mixin reads an inherited method

`/deps/dependency.py`:

```py
class Mixin:
    def look(self) -> None:
        self.foo()

class Left:
    def foo(self) -> int: ...

class Right:
    def foo(self) -> str: ...
```

```py
from dependency import Left, Mixin, Right

# TODO: As in a checked file, the read in Mixin currently masks the conflict.
class Combined(Mixin, Left, Right): ...
class WithoutMixin(Left, Right): ...  # error: [incompatible-method-override]
```
