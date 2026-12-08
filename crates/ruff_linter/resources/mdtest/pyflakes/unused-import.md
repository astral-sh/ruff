# `unused-import` (`F401`)

```toml
target-version = "py315"

[lint]
select = ["F401"]
```

## Standard-library generic types

For standard-library generic types such as `slice` and `frozendict`, Ruff visits subscript arguments as
type expressions. Names in quoted annotations therefore mark their imports as used.

```py
from decimal import Decimal  # ok
from fractions import Fraction  # ok

DecimalSlice = slice["Decimal"]
FractionMap = frozendict[str, "Fraction"]
```

## Other subscription arguments

For an arbitrary subscription such as `foo["Decimal"]`, the string argument is not treated as a type
expression. The import of `Decimal` is therefore unused.

```py
from decimal import Decimal  # error: [unused-import]

from somewhere import foo

NotAnAlias = foo["Decimal"]
```

## Imports before a continued statement

When an unused import precedes another statement on the same logical line, the fix removes the import and moves the remaining statement into the surrounding suite. The semicolon can appear before or after the explicit line continuation.

<!-- fmt:off -->

```py
if True:
    # snapshot: unused-import
    import foo3; \
x = 1
```

```snapshot
error[F401]: `foo3` imported but unused
 --> src/mdtest_snippet.py:3:12
  |
3 |     import foo3; \
  |            ^^^^
help: Remove unused import: `foo3`
  |
2 |     # snapshot: unused-import
  -     import foo3; \
  - x = 1
3 +     x = 1
4 | if True:
  |
```

```py
if True:
    # snapshot: unused-import
    import foo4 \
        ; x = 1
```

```snapshot
error[F401]: `foo4` imported but unused
 --> src/mdtest_snippet.py:7:12
  |
7 |     import foo4 \
  |            ^^^^
help: Remove unused import: `foo4`
  |
6 |     # snapshot: unused-import
  -     import foo4 \
  -         ; x = 1
7 +     x = 1
  |
```

<!-- fmt:on -->

## Type parameters shadow imports

A reference to a type parameter does not use an import with the same name.

```py
from somewhere import T  # error: [unused-import]
from somewhere import U  # error: [unused-import]

def identity[T](value: T) -> T:
    return value
```

## Class type parameters shadow imports

```py
from somewhere import T  # error: [unused-import]

class Container[T]:
    value: T

    def get(self) -> T:
        return self.value
```

## Imports used outside a generic definition

```py
from somewhere import T  # ok

def identity[T](value: T) -> T:
    return value

value: T
```

## Type parameter bounds use imports

```py
from somewhere import Bound  # ok

def identity[T: Bound](value: T) -> T:
    return value
```

## Variadic type parameters shadow imports

```py
from somewhere import P  # error: [unused-import]
from somewhere import Ts  # error: [unused-import]
from collections.abc import Callable

def call[**P](callback: Callable[P, None], *args: P.args, **kwargs: P.kwargs) -> None:
    callback(*args, **kwargs)

def identity[*Ts](value: tuple[*Ts]) -> tuple[*Ts]:
    return value
```

## Decorators can evaluate deferred method annotations

When a decorator evaluates a method's annotations, the class namespace may not
yet contain the method itself or attributes defined later in the class body.

```toml
target-version = "py314"

[lint]
select = ["F401", "TC003"]
```

```py
from datetime import date, time
from typing import get_type_hints

class C:
    @get_type_hints
    def date(self) -> date: ...

    time: type

    @get_type_hints
    def other(self) -> time: ...

    time = int
```

## Deleted class attributes

A class attribute that is deleted before a decorator runs does not hide an
import. Deletions after the decorator runs do not affect its evaluation.

```py
from datetime import date, time
from typing import get_type_hints

class C:
    date = int
    del date

    @get_type_hints
    def first(self) -> date: ...

    @get_type_hints
    def second(self) -> time: ...

    time = int
    del time
```

## Class attributes defined before a decorated method

An attribute already present in the class namespace shadows the import when
the decorator evaluates the annotation.

```py
from datetime import date  # error: [unused-import]
from typing import get_type_hints

class C:
    date = int

    @get_type_hints
    def method(self) -> date: ...

    date = str
```

## Typing-only class attributes

A binding under `TYPE_CHECKING` is absent when a decorator runs.

```py
from datetime import date
from typing import TYPE_CHECKING, get_type_hints

class C:
    if TYPE_CHECKING:
        date = int

    @get_type_hints
    def method(self) -> date: ...

    date = str
```

## Imports in the class namespace

The decorator can also use an import from the class body before the name is
reassigned.

```toml
target-version = "py314"

[lint]
select = ["F401", "F811"]
```

```py
from typing import get_type_hints

class C:
    from datetime import date

    @get_type_hints
    def method(self) -> date: ...

    date = int
```

## Undecorated methods

```py
from datetime import date  # error: [unused-import]

class C:
    def method(self) -> date: ...

    date = int
```

## Type parameters in decorated methods

```py
from somewhere import T  # error: [unused-import]
from typing import get_type_hints

class C:
    @get_type_hints
    def method[T](self) -> T: ...
```
