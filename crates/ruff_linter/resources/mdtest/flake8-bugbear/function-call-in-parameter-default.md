# `function-call-in-parameter-default` (`B008`)

```toml
lint.select = ["B008"]
```

## Frozen dataclasses

Like `RUF009`, `B008` allows frozen dataclass instances as defaults even when their fields are mutable.

```py
from dataclasses import dataclass, field


@dataclass(frozen=True)
class Frozen:
    items: list[int] = field(default_factory=list)


def f(value=Frozen()): ...
```

A non-frozen dataclass still triggers `B008`.

```py
@dataclass
class Mutable: ...


def f(value=Mutable()): ...  # error: [function-call-in-parameter-default]
```

Calls inside the constructor arguments are still checked.

```py
def get_items() -> list[int]:
    return []


def f(
    # error: [function-call-in-parameter-default] "Do not perform function call `get_items`"
    value=Frozen(get_items()),
): ...
```

## Name resolution in defaults

A method default can refer to a frozen dataclass in the enclosing class body, even when the parameter
has the same name.

```py
from dataclasses import dataclass


class Client:
    @dataclass(frozen=True)
    class Config: ...

    def connect(self, Config=Config()): ...
```

## Additional immutable calls

Configured immutable FastAPI calls and immutable annotations are exempt; an unresolved name is
not treated as an imported call. The module-qualified `B008_extended.Class` setting exempts the
class defined in that module. A `NewType` based on an immutable type is allowed, while one based
on a mutable type is reported.

```toml
target-version = "py315"
lint.select = ["B008"]
lint.flake8-bugbear.extend-immutable-calls = [
    "fastapi.Depends",
    "fastapi.Query",
    "custom.ImmutableTypeA",
    "B008_extended.Class",
]
```

`B008_extended.py`:

```py
from typing import List

import fastapi
import custom
from fastapi import Query


def okay(db=fastapi.Depends(get_db)): ...


def okay(data: List[str] = fastapi.Query(None)): ...


def okay(data: List[str] = Query(None)): ...


def okay(data: custom.ImmutableTypeA = foo()): ...


# snapshot: function-call-in-parameter-default
def error_due_to_missing_import(data: List[str] = Depends(None)): ...


class Class:
    pass


def okay(obj=Class()): ...


# snapshot: function-call-in-parameter-default
def error(obj=OtherClass()): ...


# https://github.com/astral-sh/ruff/issues/12717

from typing import NewType

N = NewType("N", int)
L = NewType("L", list[str])


def okay(obj=N()): ...
# snapshot: function-call-in-parameter-default
def error(obj=L()): ...


def okay(obj: frozenset[str] = foo()): ...
```

```snapshot
error[B008]: Do not perform function call `Depends` in parameter defaults; instead, perform the call within the function, or read the default from a module-level singleton variable
  --> src/B008_extended.py:21:51
   |
21 | def error_due_to_missing_import(data: List[str] = Depends(None)): ...
   |                                                   ^^^^^^^^^^^^^


error[B008]: Do not perform function call `OtherClass` in parameter defaults; instead, perform the call within the function, or read the default from a module-level singleton variable
  --> src/B008_extended.py:32:15
   |
32 | def error(obj=OtherClass()): ...
   |               ^^^^^^^^^^^^


error[B008]: Do not perform function call `L` in parameter defaults; instead, perform the call within the function, or read the default from a module-level singleton variable
  --> src/B008_extended.py:45:15
   |
45 | def error(obj=L()): ...
   |               ^^^
```
