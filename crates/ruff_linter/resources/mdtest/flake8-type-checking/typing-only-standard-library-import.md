# Deferring standard-library imports (`TC003`)

```toml
target-version = "py315"
lint.select = ["TC003"]
```

A standard-library import used only for annotations can be deferred, while runtime uses must keep it
available.

## Runtime exports

### Export via __all__

A name exported through `__all__` is a runtime use and is not reported.

`flake8_type_checking/snapshot.py`:

```py
"""Regression test: ensure that we don't treat the export entry as a typing-only reference."""

from __future__ import annotations

from logging import getLogger

__all__ = ("getLogger",)


def foo() -> None:
    pass
```

## Single-dispatch methods

### Registered and ordinary methods

Registered method annotations supply runtime dispatch types; the ordinary method’s `Path` annotation
does not.

`flake8_type_checking/singledispatchmethod.py`:

```py
from __future__ import annotations

from collections.abc import MutableMapping, Mapping

# snapshot: typing-only-standard-library-import
from pathlib import Path
from functools import singledispatchmethod
from typing import Union


class Foo:
    @singledispatchmethod
    def foo(self, x: Union[MutableMapping, Mapping]) -> int:
        raise NotImplementedError

    @foo.register
    def _(self, x: MutableMapping) -> int:
        return 0

    @foo.register
    def _(self, x: Mapping) -> int:
        return 0


class Foo2:
    @singledispatchmethod
    def process_path(self, a: Union[int, str]) -> int:
        """Convert arg to array or leaves it as sparse matrix."""
        msg = f"Unhandled type {type(a)}"
        raise NotImplementedError(msg)

    @process_path.register
    def _(self, a: int) -> int:
        return a

    @process_path.register
    def _(self, a: str) -> int:
        return len(a)

    def _(self, p: Path) -> Path:
        return p
```

```snapshot
error[TC003]: Make standard library import `pathlib.Path` lazy
 --> src/flake8_type_checking/singledispatchmethod.py:6:21
  |
6 | from pathlib import Path
  |                     ^^^^
help: Convert to a lazy import (or move into a type-checking block)
  |
5 | # snapshot: typing-only-standard-library-import
  - from pathlib import Path
6 + lazy from pathlib import Path
7 | from functools import singledispatchmethod
  |
note: This is an unsafe fix and may change runtime behavior
```

## Non-exempt typing module

```toml
target-version = "py315"
lint.select = ["TC003"]
lint.flake8-type-checking.exempt-modules = []
lint.flake8-type-checking.strict = true
```

### Adding TYPE_CHECKING

Ruff adds `TYPE_CHECKING` to the existing typing import and moves the annotation-only member.

`flake8_type_checking/exempt_type_checking_1.py`:

```py
"""Add `TYPE_CHECKING` to an existing `typing` import. Another member is moved."""

from __future__ import annotations

# snapshot: typing-only-standard-library-import
from typing import Final

Const: Final[dict] = {}
```

```snapshot
error[TC003]: Make standard library import `typing.Final` lazy
 --> src/flake8_type_checking/exempt_type_checking_1.py:6:20
  |
6 | from typing import Final
  |                    ^^^^^
help: Convert to a lazy import (or move into a type-checking block)
  |
5 | # snapshot: typing-only-standard-library-import
  - from typing import Final
6 + lazy from typing import Final
7 |
  |
note: This is an unsafe fix and may change runtime behavior
```

### Existing TYPE_CHECKING

The existing `TYPE_CHECKING` binding is reused.

`flake8_type_checking/exempt_type_checking_2.py`:

```py
"""Using `TYPE_CHECKING` from an existing `typing` import. Another member is moved."""

from __future__ import annotations

# snapshot: typing-only-standard-library-import
from typing import Final, TYPE_CHECKING

Const: Final[dict] = {}
```

```snapshot
error[TC003]: Move standard library import `typing.Final` into a type-checking block
 --> src/flake8_type_checking/exempt_type_checking_2.py:6:20
  |
6 | from typing import Final, TYPE_CHECKING
  |                    ^^^^^
help: Move into type-checking block
   |
5  | # snapshot: typing-only-standard-library-import
   - from typing import Final, TYPE_CHECKING
6  + from typing import TYPE_CHECKING
7  +
8  + if TYPE_CHECKING:
9  +     from typing import Final
10 |
   |
note: This is an unsafe fix and may change runtime behavior
```

### Multiple imported members

Unrelated members stay available while the annotation-only member moves into the guarded block.

`flake8_type_checking/exempt_type_checking_3.py`:

```py
"""Using `TYPE_CHECKING` from an existing `typing` import. Another member is moved."""

from __future__ import annotations

# snapshot: typing-only-standard-library-import
from typing import Final, Mapping

Const: Final[dict] = {}
```

```snapshot
error[TC003]: Move standard library import `typing.Final` into a type-checking block
 --> src/flake8_type_checking/exempt_type_checking_3.py:6:20
  |
6 | from typing import Final, Mapping
  |                    ^^^^^
help: Move into type-checking block
   |
5  | # snapshot: typing-only-standard-library-import
   - from typing import Final, Mapping
6  + from typing import Mapping
7  + from typing import TYPE_CHECKING
8  +
9  + if TYPE_CHECKING:
10 +     from typing import Final
11 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Runtime-evaluated base classes

```toml
target-version = "py315"
lint.select = ["TC003"]
[lint.flake8-type-checking.runtime-evaluated-base-classes]
"pydantic.BaseModel" = "required"
"sqlalchemy.orm.DeclarativeBase" = "ambiguous"
```

### Unconfigured subclass

A standard-library type used on an unrelated subclass can be deferred; annotations on configured
required bases stay runtime uses.

`flake8_type_checking/runtime_evaluated_base_classes_3.py`:

```py
from __future__ import annotations

import datetime
import pathlib
from uuid import UUID  # snapshot: typing-only-standard-library-import

import pydantic
from pydantic import BaseModel


class A(pydantic.BaseModel):
    x: datetime.datetime


class B(BaseModel):
    x: pathlib.Path


class C:
    pass


class D(C):
    x: UUID


import collections


class E(BaseModel[int]):
    x: collections.Awaitable
```

```snapshot
error[TC003]: Make standard library import `uuid.UUID` lazy
 --> src/flake8_type_checking/runtime_evaluated_base_classes_3.py:5:18
  |
5 | from uuid import UUID  # snapshot: typing-only-standard-library-import
  |                  ^^^^
help: Convert to a lazy import (or move into a type-checking block)
  |
4 | import pathlib
  - from uuid import UUID  # snapshot: typing-only-standard-library-import
5 + lazy from uuid import UUID  # snapshot: typing-only-standard-library-import
6 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Runtime-evaluated decorators

```toml
target-version = "py315"
lint.select = ["TC003"]
[lint.flake8-type-checking.runtime-evaluated-decorators]
"attrs.define" = "required"
"attrs.frozen" = "required"
"pydantic.validate_call" = "required"
"sqlalchemy.orm.declared_attr" = "ambiguous"
```

### Unconfigured decorator

An annotation on an unconfigured decorator can still use a deferred import, unlike annotations on
configured required decorators.

`flake8_type_checking/runtime_evaluated_decorators_3.py`:

```py
from __future__ import annotations

import datetime
from array import array
from dataclasses import dataclass
from uuid import UUID  # snapshot: typing-only-standard-library-import
from collections.abc import Sequence
from pydantic import validate_call

import attrs
from attrs import frozen


@attrs.define(auto_attribs=True)
class A:
    x: datetime.datetime


@frozen
class B:
    x: array


@dataclass
class C:
    x: UUID


@validate_call(config={"arbitrary_types_allowed": True})
def test(user: Sequence): ...
```

```snapshot
error[TC003]: Make standard library import `uuid.UUID` lazy
 --> src/flake8_type_checking/runtime_evaluated_decorators_3.py:6:18
  |
6 | from uuid import UUID  # snapshot: typing-only-standard-library-import
  |                  ^^^^
help: Convert to a lazy import (or move into a type-checking block)
  |
5 | from dataclasses import dataclass
  - from uuid import UUID  # snapshot: typing-only-standard-library-import
6 + lazy from uuid import UUID  # snapshot: typing-only-standard-library-import
7 | from collections.abc import Sequence
  |
note: This is an unsafe fix and may change runtime behavior
```

### Decorator globs

The ambiguous pattern matches `router.get`, so Ruff leaves both `date` and `Artist` where they are.
It doesn't match `other.get`, so Ruff can defer `UUID`.

```toml
target-version = "py315"
lint.select = ["TC003", "TC004"]
[lint.flake8-type-checking.runtime-evaluated-decorators]
"routes.router.*" = "ambiguous"
```

```py
from datetime import date
from typing import TYPE_CHECKING
from uuid import UUID  # error: [typing-only-standard-library-import]
from routes import other, router

if TYPE_CHECKING:
    from artists import Artist

@router.get("/where-and-when")
def feat_artist(day: date) -> Artist: ...

@other.get("/")
def get_song(song_id: UUID): ...
```

## Preview with an explicit type-checking flag

```toml
target-version = "py315"
lint.select = ["TC"]
lint.preview = true
```

### Guarded annotation import

A guarded import used only by a postponed annotation does not need to move to runtime.

```py
from __future__ import annotations

TYPE_CHECKING = False
if TYPE_CHECKING:
    from types import TracebackType


def foo(tb: TracebackType): ...
```

### Independent standard-library import

The separate `pathlib` import is still diagnosed and can be made lazy.

```py
from __future__ import annotations

import pathlib  # snapshot: typing-only-standard-library-import

TYPE_CHECKING = False
if TYPE_CHECKING:
    from types import TracebackType


def foo(tb: TracebackType) -> pathlib.Path: ...
```

```snapshot
error[TC003]: Make standard library import `pathlib` lazy
 --> src/mdtest_snippet.py:3:8
  |
3 | import pathlib  # snapshot: typing-only-standard-library-import
  |        ^^^^^^^
help: Convert to a lazy import (or move into a type-checking block)
  |
2 |
  - import pathlib  # snapshot: typing-only-standard-library-import
3 + lazy import pathlib  # snapshot: typing-only-standard-library-import
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```

## Existing `elif TYPE_CHECKING:` clause

```toml
target-version = "py312"
lint.select = ["TC003"]
```

An `elif TYPE_CHECKING:` clause is not a target for moved imports, because it only
runs when the preceding branches do not. The fix creates a separate
`if TYPE_CHECKING:` block instead.

```py
from __future__ import annotations

# snapshot: typing-only-standard-library-import
from pathlib import Path
from typing import TYPE_CHECKING

if False:
    pass
elif TYPE_CHECKING:
    from os import PathLike


def example(path: Path) -> None:
    pass
```

```snapshot
error[TC003]: Move standard library import `pathlib.Path` into a type-checking block
 --> src/mdtest_snippet.py:4:21
  |
4 | from pathlib import Path
  |                     ^^^^
help: Move into type-checking block
  |
3 | # snapshot: typing-only-standard-library-import
  - from pathlib import Path
4 | from typing import TYPE_CHECKING
5 |
6 + if TYPE_CHECKING:
7 +     from pathlib import Path
8 +
9 | if False:
  |
note: This is an unsafe fix and may change runtime behavior
```
