# Deferring third-party imports (`TC002`)

```toml
target-version = "py315"
src = []
lint.select = ["TC002"]
```

A third-party import used only for annotations can be moved into a type-checking block or made lazy.

## Typing imports

### Default exemptions

An empty `flake8-type-checking` table preserves the default exemptions for `typing` and
`typing_extensions`.

```toml
target-version = "py315"
src = []
lint.select = ["TC002", "TC003"]
lint.flake8-type-checking = {}
```

```py
from typing import Any
from typing_extensions import TypeIs

def is_str(value: Any) -> TypeIs[str]: ...
```

### Imported typing_extensions member

A typing-only local pandas import can move to a type-checking block even when `typing_extensions` is
already imported.

`flake8_type_checking/typing_modules_1.py`:

```py
from __future__ import annotations

from typing_extensions import Self


def func():
    # snapshot: typing-only-third-party-import
    from pandas import DataFrame

    df: DataFrame
```

```snapshot
error[TC002]: Move third-party import `pandas.DataFrame` into a type-checking block
 --> src/flake8_type_checking/typing_modules_1.py:8:24
  |
8 |     from pandas import DataFrame
  |                        ^^^^^^^^^
help: Move into type-checking block
   |
3  | from typing_extensions import Self
4  + from typing import TYPE_CHECKING
5  +
6  + if TYPE_CHECKING:
7  +     from pandas import DataFrame
8  |
9  |
10 | def func():
11 |     # snapshot: typing-only-third-party-import
   -     from pandas import DataFrame
12 |
   |
note: This is an unsafe fix and may change runtime behavior
```

### Imported typing_extensions module

The module form is recognized too; Ruff inserts the required `TYPE_CHECKING` import.

`flake8_type_checking/typing_modules_2.py`:

```py
from __future__ import annotations

import typing_extensions


def func():
    # snapshot: typing-only-third-party-import
    from pandas import DataFrame

    df: DataFrame
```

```snapshot
error[TC002]: Move third-party import `pandas.DataFrame` into a type-checking block
 --> src/flake8_type_checking/typing_modules_2.py:8:24
  |
8 |     from pandas import DataFrame
  |                        ^^^^^^^^^
help: Move into type-checking block
   |
4  |
5  + if typing_extensions.TYPE_CHECKING:
6  +     from pandas import DataFrame
7  +
8  |
9  | def func():
10 |     # snapshot: typing-only-third-party-import
   -     from pandas import DataFrame
11 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Single-dispatch registration

### Runtime registration and ordinary annotations

Registered dispatch implementations need their registered types at runtime. An import used only by
ordinary annotated functions can still be deferred.

`flake8_type_checking/singledispatch.py`:

```py
"""Test module."""

from __future__ import annotations

from collections.abc import Set
from functools import singledispatch
from pathlib import Path
from typing import TYPE_CHECKING

from numpy import asarray
from numpy.typing import ArrayLike
from scipy.sparse import spmatrix

# snapshot: typing-only-third-party-import
from pandas import DataFrame

if TYPE_CHECKING:
    from numpy import ndarray


@singledispatch
def to_array_or_mat(a: ArrayLike | spmatrix) -> ndarray | spmatrix:
    """Convert arg to array or leaves it as sparse matrix."""
    msg = f"Unhandled type {type(a)}"
    raise NotImplementedError(msg)


@to_array_or_mat.register
def _(a: ArrayLike) -> ndarray:
    return asarray(a)


@to_array_or_mat.register
def _(a: spmatrix) -> spmatrix:
    return a


def _(a: DataFrame) -> DataFrame:
    return a


@singledispatch
def process_path(a: int | str, p: Path) -> Set:
    """Convert arg to array or leaves it as sparse matrix."""
    msg = f"Unhandled type {type(a)}"
    raise NotImplementedError(msg)


@process_path.register
def _(a: int, p: Path) -> Set:
    return asarray(a)


@process_path.register
def _(a: str, p: Path) -> Set:
    return a


def _(a: DataFrame, p: Path) -> DataFrame:
    return a
```

```snapshot
error[TC002]: Make third-party import `pandas.DataFrame` lazy
  --> src/flake8_type_checking/singledispatch.py:15:20
   |
15 | from pandas import DataFrame
   |                    ^^^^^^^^^
help: Convert to a lazy import (or move into a type-checking block)
   |
14 | # snapshot: typing-only-third-party-import
   - from pandas import DataFrame
15 + lazy from pandas import DataFrame
16 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Exempt modules

```toml
target-version = "py315"
src = []
lint.select = ["TC002"]
lint.flake8-type-checking.exempt-modules = ["pandas"]
```

### Module prefix exemption

The configured pandas module and its submodules are exempt; the unrelated flask import is still
reported.

`flake8_type_checking/exempt_modules.py`:

```py
def f():
    import pandas as pd

    x: pd.DataFrame


def f():
    import pandas.core.frame as pd

    x: pd.DataFrame


def f():
    # snapshot: typing-only-third-party-import
    import flask

    x: flask
```

```snapshot
error[TC002]: Move third-party import `flask` into a type-checking block
  --> src/flake8_type_checking/exempt_modules.py:15:12
   |
15 |     import flask
   |            ^^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     import flask
5  | def f():
--------------------------------------------------------------------------------
18 |     # snapshot: typing-only-third-party-import
   -     import flask
19 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Runtime-evaluated base classes

```toml
target-version = "py315"
src = []
lint.select = ["TC002"]
[lint.flake8-type-checking.runtime-evaluated-base-classes]
"pydantic.BaseModel" = "required"
"sqlalchemy.orm.DeclarativeBase" = "ambiguous"
```

### Unconfigured subclasses

Imports used only in annotations on unrelated base classes remain typing-only, while annotations on
a configured required base keep their imports at runtime.

`flake8_type_checking/runtime_evaluated_base_classes_2.py`:

```py
from __future__ import annotations

import geopandas as gpd  # snapshot: typing-only-third-party-import
import pydantic
import pyproj  # snapshot: typing-only-third-party-import
from pydantic import BaseModel

import numpy


class A(BaseModel):
    x: pandas.DataFrame


class B(pydantic.BaseModel):
    x: numpy.ndarray


class C:
    pass


class D(C):
    x: pyproj.Transformer


class E(C):
    x: gpd.GeoDataFrame
```

```snapshot
error[TC002]: Make third-party import `geopandas` lazy
 --> src/flake8_type_checking/runtime_evaluated_base_classes_2.py:3:21
  |
3 | import geopandas as gpd  # snapshot: typing-only-third-party-import
  |                     ^^^
help: Convert to a lazy import (or move into a type-checking block)
  |
2 |
  - import geopandas as gpd  # snapshot: typing-only-third-party-import
3 + lazy import geopandas as gpd  # snapshot: typing-only-third-party-import
4 | import pydantic
  |
note: This is an unsafe fix and may change runtime behavior

error[TC002]: Make third-party import `pyproj` lazy
 --> src/flake8_type_checking/runtime_evaluated_base_classes_2.py:5:8
  |
5 | import pyproj  # snapshot: typing-only-third-party-import
  |        ^^^^^^
help: Convert to a lazy import (or move into a type-checking block)
  |
4 | import pydantic
  - import pyproj  # snapshot: typing-only-third-party-import
5 + lazy import pyproj  # snapshot: typing-only-third-party-import
6 | from pydantic import BaseModel
  |
note: This is an unsafe fix and may change runtime behavior
```

### Inherited required base

A subclass inherits the configured runtime requirements of its model base.

`flake8_type_checking/runtime_evaluated_base_classes_5.py`:

```py
from __future__ import annotations

from pandas import DataFrame
from pydantic import BaseModel


class Parent(BaseModel): ...


class Child(Parent):
    baz: DataFrame
```

## Runtime-evaluated decorators

```toml
target-version = "py315"
src = []
lint.select = ["TC002"]
[lint.flake8-type-checking.runtime-evaluated-decorators]
"attrs.define" = "required"
"attrs.frozen" = "required"
"pydantic.validate_call" = "required"
"sqlalchemy.orm.declared_attr" = "ambiguous"
```

### Unconfigured decorator

An unconfigured decorator does not make an otherwise typing-only annotation runtime-required.

`flake8_type_checking/runtime_evaluated_decorators_2.py`:

```py
from __future__ import annotations

from dataclasses import dataclass

import attrs
import pandas
import pyproj
from attrs import frozen

import numpy  # snapshot: typing-only-third-party-import


@attrs.define(auto_attribs=True)
class A:
    x: pyproj.Transformer


@attrs.define
class B:
    x: pandas.DataFrame


@frozen
class C:
    x: pandas.DataFrame


@dataclass
class D:
    x: numpy.ndarray
```

```snapshot
error[TC002]: Make third-party import `numpy` lazy
  --> src/flake8_type_checking/runtime_evaluated_decorators_2.py:10:8
   |
10 | import numpy  # snapshot: typing-only-third-party-import
   |        ^^^^^
help: Convert to a lazy import (or move into a type-checking block)
   |
9  |
   - import numpy  # snapshot: typing-only-third-party-import
10 + lazy import numpy  # snapshot: typing-only-third-party-import
11 |
   |
note: This is an unsafe fix and may change runtime behavior
```
