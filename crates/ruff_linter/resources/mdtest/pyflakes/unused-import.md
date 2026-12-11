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

## Import forms and exports

### Package aliases

Using a submodule through a package alias counts as a use.

```py
"""Access a sub-importation via an alias."""

import pyarrow as pa
import pyarrow.csv

print(pa.csv.read_csv("test.csv"))
```

### Dotted and aliased imports

Unused imports can be removed for each spelling of a module or imported member.

```py
"""Test: removal of multi-segment and aliases imports."""

# snapshot: unused-import
from a.b import c

# snapshot: unused-import
from d.e import f as g

# snapshot: unused-import
import h.i

# snapshot: unused-import
import j.k as l
```

```snapshot
error[F401]: `a.b.c` imported but unused
 --> src/mdtest_snippet.py:4:17
  |
4 | from a.b import c
  |                 ^
help: Remove unused import: `a.b.c`
  |
3 | # snapshot: unused-import
  - from a.b import c
4 |
  |


error[F401]: `d.e.f` imported but unused
 --> src/mdtest_snippet.py:7:22
  |
7 | from d.e import f as g
  |                      ^
help: Remove unused import: `d.e.f`
  |
6 | # snapshot: unused-import
  - from d.e import f as g
7 |
  |


error[F401]: `h.i` imported but unused
  --> src/mdtest_snippet.py:10:8
   |
10 | import h.i
   |        ^^^
help: Remove unused import: `h.i`
   |
9  | # snapshot: unused-import
   - import h.i
10 |
   |


error[F401]: `j.k` imported but unused
  --> src/mdtest_snippet.py:13:15
   |
13 | import j.k as l
   |               ^
help: Remove unused import: `j.k`
   |
12 | # snapshot: unused-import
   - import j.k as l
   |
```

### Explicit re-exports

An explicit same-name alias is an accepted re-export; other unused aliases are reported.

```py
"""Test: explicit re-export."""

# OK
from .applications import FastAPI as FastAPI

# F401 `background.BackgroundTasks` imported but unused
# snapshot: unused-import
from .background import BackgroundTasks

# F401 `datastructures.UploadFile` imported but unused
# snapshot: unused-import
from .datastructures import UploadFile as FileUpload

# OK
import applications as applications

# F401 `background` imported but unused
# snapshot: unused-import
import background

# F401 `datastructures` imported but unused
# snapshot: unused-import
import datastructures as structures
```

```snapshot
error[F401]: `.background.BackgroundTasks` imported but unused
 --> src/mdtest_snippet.py:8:25
  |
8 | from .background import BackgroundTasks
  |                         ^^^^^^^^^^^^^^^
help: Remove unused import: `.background.BackgroundTasks`
  |
7 | # snapshot: unused-import
  - from .background import BackgroundTasks
8 |
  |


error[F401]: `.datastructures.UploadFile` imported but unused
  --> src/mdtest_snippet.py:12:43
   |
12 | from .datastructures import UploadFile as FileUpload
   |                                           ^^^^^^^^^^
help: Remove unused import: `.datastructures.UploadFile`
   |
11 | # snapshot: unused-import
   - from .datastructures import UploadFile as FileUpload
12 |
   |


error[F401]: `background` imported but unused
  --> src/mdtest_snippet.py:19:8
   |
19 | import background
   |        ^^^^^^^^^^
help: Remove unused import: `background`
   |
18 | # snapshot: unused-import
   - import background
19 |
   |


error[F401]: `datastructures` imported but unused
  --> src/mdtest_snippet.py:23:26
   |
23 | import datastructures as structures
   |                          ^^^^^^^^^^
help: Remove unused import: `datastructures`
   |
22 | # snapshot: unused-import
   - import datastructures as structures
   |
```

### Re-exported builtins

A same-name alias re-exports a name even when it shadows a builtin.

```py
"""Test: explicit re-export of shadowed builtins."""

from concurrent.futures import (
    CancelledError as CancelledError,
    TimeoutError as TimeoutError,
)
```

### Exports declared before imports

An earlier `__all__` declaration marks only its named imports as used.

```py
"""Test: late-binding of `__all__`."""

__all__ = ("bar",)
# snapshot: unused-import
from foo import bar, baz
```

```snapshot
error[F401]: `foo.baz` imported but unused
 --> src/mdtest_snippet.py:5:22
  |
5 | from foo import bar, baz
  |                      ^^^
help: Remove unused import: `foo.baz`
  |
4 | # snapshot: unused-import
  - from foo import bar, baz
5 + from foo import bar
  |
```

### Conditional exports

An import is accepted when it is exported on the branch that imports it.

```py
"""Test that `__all__` exports are respected even with multiple declarations."""

import random


def some_dependency_check():
    return random.uniform(0.0, 1.0) > 0.49999


if some_dependency_check():
    import math

    __all__ = ["math"]
else:
    __all__ = []
```

## Annotations and type expressions

### Quoted type aliases

Names inside a quoted type alias mark their imports as used.

```py
"""Test: referencing an import via TypeAlias."""

import sys

import numpy as np

if sys.version_info >= (3, 10):
    from typing import TypeAlias
else:
    from typing_extensions import TypeAlias


CustomInt: TypeAlias = "np.int8 | np.int16"
```

### Deferred type aliases

Deferred annotations also account for runtime type-alias expressions.

```py
"""Test: referencing an import via TypeAlias (with future annotations)."""

from __future__ import annotations

import sys

import numpy as np

if sys.version_info >= (3, 10):
    from typing import TypeAlias
else:
    from typing_extensions import TypeAlias


CustomInt: TypeAlias = np.int8 | np.int16
```

### Quoted deferred type aliases

Quoted aliases are recognized when annotations are deferred.

```py
"""Test: referencing an import via TypeAlias (with future annotations and quotes)."""

from __future__ import annotations

import sys

import numpy as np

if sys.version_info >= (3, 10):
    from typing import TypeAlias
else:
    from typing_extensions import TypeAlias


CustomInt: TypeAlias = "np.int8 | np.int16"
```

### Nested annotation strings

A nested quoted name marks its import as used.

```py
"""Test: parsing of nested string annotations."""

from typing import List

# error: 27 [unused-import]
from pathlib import Path, PurePath


x: """List['Path']""" = []
```

### Deferred attribute annotations

Module bindings are used when evaluating deferred class annotations.

```py
"""Test: module bindings are preferred over local bindings, for deferred annotations."""

from __future__ import annotations

import datetime
from typing import Optional


class Class:
    datetime: Optional[datetime.datetime]
```

### Class attributes and deferred names

A class attribute does not hide the module binding in deferred annotations.

```py
"""Test: module bindings are preferred over local bindings, for deferred annotations."""

from __future__ import annotations

from typing import TypeAlias, List


class Class:
    List: TypeAlias = List

    def bar(self) -> List:
        pass
```

### Quoted class annotations

Quoted annotations can refer to the imported module on a class attribute.

```py
"""Test: module bindings are preferred over local bindings, for deferred annotations."""

import datetime
from typing import Optional


class Class:
    datetime: "Optional[datetime.datetime]"
```

### References in nested scopes

Quoted type references use the applicable outer binding, while an unquoted runtime reference can use the local import.

```py
"""Test that runtime typing references are properly attributed to scoped imports."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

if TYPE_CHECKING:
    from threading import Thread


def fn(thread: Thread):
    # snapshot: unused-import
    from threading import Thread

    # The `Thread` on the left-hand side should resolve to the `Thread` imported at the
    # top level.
    x: Thread


def fn(thread: Thread):
    # error: 27 [unused-import]
    from threading import Thread

    # The `Thread` on the left-hand side should resolve to the `Thread` imported at the
    # top level.
    cast("Thread", thread)


def fn(thread: Thread):
    from threading import Thread

    # The `Thread` on the right-hand side should resolve to the`Thread` imported within
    # `fn`.
    cast(Thread, thread)
```

```snapshot
error[F401]: `threading.Thread` imported but unused
  --> src/mdtest_snippet.py:13:27
   |
13 |     from threading import Thread
   |                           ^^^^^^
help: Remove unused import: `threading.Thread`
   |
12 |     # snapshot: unused-import
   -     from threading import Thread
13 |
   |
```

### Type parameter bounds

Imports referenced by type parameter bounds and aliases count as used.

```py
"""Test that type parameters are considered used."""

from __future__ import annotations

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

    from .foo import Record as Record1
    from .bar import Record as Record2

type RecordCallback[R: Record1] = Callable[[R], None]


def process_record[R: Record2](record: R) -> None: ...
```

### Lambdas in annotated types

A lambda in an annotated type expression can use imported names.

```py
import re
from typing import Annotated

type X = Annotated[int, lambda: re.compile("x")]
```

### Lambda return expressions

Ruff visits type expressions within lambda bodies.

```py
"""Test: ensure that we visit type definitions and lambdas recursively."""

from __future__ import annotations

from collections import Counter
from typing import cast


def get_most_common_fn(k):
    return lambda c: cast(Counter, c).most_common(k)
```

### Nested lambdas

Nested lambda expressions can use imported names recursively.

```py
"""Test: ensure that we visit type definitions and lambdas recursively."""

from __future__ import annotations

import re
import os
from typing import cast

cast(lambda: re.match, 1)

cast(lambda: cast(lambda: os.path, 1), 1)
```

### Annotated metadata

A quoted annotation uses `Path`; the unrelated metadata import is unused.

```py
"""Test: ensure that we treat strings in `typing.Annotation` as type definitions."""

from pathlib import Path

# error: 16 [unused-import]
from re import RegexFlag
from typing import Annotated

p: Annotated["Path", int] = 1
```

### No-type-check functions

Annotations on a function decorated with `no_type_check` still account for imported names.

```py
from datetime import datetime
from typing import no_type_check


# No errors


@no_type_check
def f(a: datetime, b: "datetime"): ...
```

### TypeAliasType arguments

Ruff recognizes type expressions passed directly to `TypeAliasType`; it cannot recognize the strings when the arguments are unpacked.

```py
"""Regression tests for https://github.com/astral-sh/ruff/issues/15812"""


def f():
    from typing import Union

    from typing_extensions import TypeAliasType

    Json = TypeAliasType(
        "Json",
        "Union[dict[str, Json], list[Json], str, int, float, bool, None]",
    )


def f():
    from typing import Union

    from typing_extensions import TypeAliasType, TypeVar

    T = TypeVar("T")
    V = TypeVar("V")
    Json = TypeAliasType(
        "Json",
        "Union[dict[str, Json], list[Json], str, int, float, bool, T, V, None]",
        type_params=(T, V),
    )


def f():
    from typing import Union

    from typing_extensions import TypeAliasType

    Json = TypeAliasType(
        value="Union[dict[str, Json], list[Json], str, int, float, bool, None]",
        name="Json",
    )
```

Unpacked positional arguments leave the import unrecognized.

```py
# strictly speaking it's a false positive to emit F401 for both of these, but
# we can't really be expected to understand that the strings here are type
# expressions (and type checkers probably wouldn't understand them as type
# expressions either!)
def f():
    # snapshot: unused-import
    from typing import Union

    from typing_extensions import TypeAliasType

    args = [
        "Json",
        "Union[dict[str, Json], list[Json], str, int, float, bool, None]",
    ]

    Json = TypeAliasType(*args)
```

```snapshot
error[F401]: `typing.Union` imported but unused
  --> src/mdtest_snippet.py:44:24
   |
44 |     from typing import Union
   |                        ^^^^^
help: Remove unused import: `typing.Union`
   |
43 |     # snapshot: unused-import
   -     from typing import Union
44 |
   |
```

The same applies to unpacked keyword arguments.

```py
def f():
    # error: 24 [unused-import]
    from typing import Union

    from typing_extensions import TypeAliasType

    kwargs = {
        "name": "Json",
        "value": "Union[dict[str, Json], list[Json], str, int, float, bool, None]",
    }

    Json = TypeAliasType(**kwargs)
```

## Suppressions and runtime guards

### Noqa directives

A directive can suppress an entire from-import or individual imported names. Unrelated rule codes do not suppress F401.

```py
"""Test: noqa directives."""

# This should ignore both errors.
from typing import (  # noqa: F401
    List,
    Sequence,
)

# This should ignore both errors.
from typing import (  # noqa
    List,
    Sequence,
)

# This should ignore both errors.
from typing import (
    List,  # noqa: F401
    Sequence,  # noqa: F401
)

# This should ignore both errors.
from typing import (
    List,  # noqa
    Sequence,  # noqa
)

# This should ignore the first error.
from typing import (
    Mapping,  # noqa: F401
    # snapshot: unused-import
    Union,
)

# This should ignore both errors.
from typing import (  # noqa
    List,
    Sequence,
)

# The outer directive suppresses the unused import, even with an inner directive.
from typing import (  # noqa: F401
    Optional,  # noqa: F401
)

# The outer directive suppresses the unused import, even with an inner directive.
from typing import (  # noqa
    Optional,  # noqa: F401
)

# The outer F401 directive suppresses the unused import.
from typing import (  # noqa: F401
    Dict,  # noqa: F501
)

# The directive on Tuple suppresses its unused import.
from typing import (  # noqa: F501
    Tuple,  # noqa: F401
)

# This should ignore both errors.
from typing import Any, AnyStr  # noqa: F401

# This should ignore both errors.
from typing import AsyncIterable, AsyncGenerator  # noqa

# The unrelated F501 directive does not suppress either unused import.
# snapshot: unused-import
# error: 31 [unused-import]
from typing import Awaitable, AwaitableGenerator  # noqa: F501
```

```snapshot
error[F401]: `typing.Union` imported but unused
  --> src/mdtest_snippet.py:31:5
   |
31 |     Union,
   |     ^^^^^
help: Remove unused import: `typing.Union`
   |
30 |     # snapshot: unused-import
   -     Union,
   - )
31 +     )
32 |
   |


error[F401]: `typing.Awaitable` imported but unused
  --> src/mdtest_snippet.py:69:20
   |
69 | from typing import Awaitable, AwaitableGenerator  # noqa: F501
   |                    ^^^^^^^^^
help: Remove unused import
   |
68 | # error: 31 [unused-import]
   - from typing import Awaitable, AwaitableGenerator  # noqa: F501
   |
```

### Import availability checks

Imports in `ModuleNotFoundError` or `ImportError` guards are reported without a fix.

```py
"""Test: imports within `ModuleNotFoundError` and `ImportError` handlers."""


def module_not_found_error():
    try:
        # snapshot: unused-import
        import orjson

        return True
    except ModuleNotFoundError:
        return False


def import_error():
    try:
        # snapshot: unused-import
        import orjson

        return True
    except ImportError:
        return False
```

```snapshot
error[F401]: `orjson` imported but unused; consider using `importlib.util.find_spec` to test for availability
 --> src/mdtest_snippet.py:7:16
  |
7 |         import orjson
  |                ^^^^^^
help: Remove unused import: `orjson`


error[F401]: `orjson` imported but unused; consider using `importlib.util.find_spec` to test for availability
  --> src/mdtest_snippet.py:17:16
   |
17 |         import orjson
   |                ^^^^^^
help: Remove unused import: `orjson`
```

### Straight future imports

A straight import of `__future__` is checked like an ordinary import.

```py
"""Test that straight `__future__` imports are considered unused."""


def f():
    # snapshot: unused-import
    import __future__


def f():
    import __future__

    print(__future__.absolute_import)
```

```snapshot
error[F401]: `__future__` imported but unused
 --> src/mdtest_snippet.py:6:12
  |
6 |     import __future__
  |            ^^^^^^^^^^
help: Remove unused import: `__future__`
  |
5 |     # snapshot: unused-import
  -     import __future__
6 +     pass
7 |
  |
```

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
