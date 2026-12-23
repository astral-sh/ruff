# `mutable-class-default` (`RUF012`)

```toml
target-version = "py315"
lint.select = ["RUF012"]
```

## Mutable class attributes

Mutable class defaults are reported unless an immutable, `ClassVar`, or `Final` annotation is
recognized.

```py
from typing import ClassVar, Sequence, Final


class A:
    __slots__ = {
        "mutable_default": "A mutable default value",
    }

    # snapshot: mutable-class-default
    mutable_default: list[int] = []
    immutable_annotation: Sequence[int] = []
    # error: 26 [mutable-class-default] "Mutable default value for class attribute"
    without_annotation = []
    class_variable: ClassVar[list[int]] = []
    final_variable: Final[list[int]] = []
    class_variable_without_subscript: ClassVar = []
    final_variable_without_subscript: Final = []
```

```snapshot
error[RUF012]: Mutable default value for class attribute
  --> src/mdtest_snippet.py:10:34
   |
10 |     mutable_default: list[int] = []
   |                                  ^^
help: Consider initializing in `__init__` or annotating with `typing.ClassVar`
```

On dataclasses, annotated fields and a `default_factory` are accepted, but an unannotated mutable
attribute is reported.

```py
from dataclasses import dataclass, field


@dataclass
class C:
    mutable_default: list[int] = []
    immutable_annotation: Sequence[int] = []
    # error: 26 [mutable-class-default] "Mutable default value for class attribute"
    without_annotation = []
    perfectly_fine: list[int] = field(default_factory=list)
    class_variable: ClassVar[list[int]] = []
    final_variable: Final[list[int]] = []
```

Pydantic model defaults have copy semantics and are accepted.

```py
from pydantic import BaseModel


class D(BaseModel):
    mutable_default: list[int] = []
    immutable_annotation: Sequence[int] = []
    without_annotation = []
    class_variable: ClassVar[list[int]] = []
    final_variable: Final[list[int]] = []
```

The same exemption applies to a `msgspec.Struct`.

```py
from msgspec import Struct


class E(Struct):
    mutable_default: list[int] = []
    immutable_annotation: Sequence[int] = []
    without_annotation = []
    class_variable: ClassVar[list[int]] = []
    final_variable: Final[list[int]] = []
```

Pydantic settings classes and their subclasses are accepted too.

```py
from pydantic_settings import BaseSettings


class F(BaseSettings):
    mutable_default: list[int] = []
    immutable_annotation: Sequence[int] = []
    without_annotation = []
    class_variable: ClassVar[list[int]] = []
    final_variable: Final[list[int]] = []


class G(F):
    mutable_default: list[int] = []
    immutable_annotation: Sequence[int] = []
    without_annotation = []
    class_variable: ClassVar[list[int]] = []
    final_variable: Final[list[int]] = []
```

A nested Pydantic configuration class is accepted.

```py
from pydantic import BaseConfig


class H(BaseModel):
    class Config(BaseConfig):
        mutable_default: list[int] = []
        immutable_annotation: Sequence[int] = []
        without_annotation = []
        class_variable: ClassVar[list[int]] = []
        final_variable: Final[list[int]] = []
```

Pydantic v1 models and generic models are recognized.

```py
from pydantic.v1 import BaseModel as V1BaseModel


class I(V1BaseModel):
    mutable_default: list[int] = []


from pydantic.v1.generics import GenericModel


class J(GenericModel):
    mutable_default: list[int] = []
```

The direct `sqlmodel.SQLModel` base is recognized; importing `SQLModel` from `sqlmodel.main` is not.

```py
def sqlmodel_import_checker():
    from sqlmodel.main import SQLModel

    class K(SQLModel):
        id: int
        # error: 38 [mutable-class-default] "Mutable default value for class attribute"
        mutable_default: list[int] = []


from sqlmodel import SQLModel


class L(SQLModel):
    id: int
    name: str


class M(SQLModel):
    id: int
    i_s: list[J] = []


class N(SQLModel):
    id: int
    i_j: list[L] = list()
```

Stringized annotations follow the same exemptions as ordinary annotations
([#12288](https://github.com/astral-sh/ruff/issues/12288)).

```py
class AWithQuotes:
    __slots__ = {
        "mutable_default": "A mutable default value",
    }

    # error: 36 [mutable-class-default] "Mutable default value for class attribute"
    mutable_default: "list[int]" = []
    immutable_annotation: "Sequence[int]" = []
    # error: 26 [mutable-class-default] "Mutable default value for class attribute"
    without_annotation = []
    class_variable: "ClassVar[list[int]]" = []
    final_variable: "Final[list[int]]" = []
    class_variable_without_subscript: "ClassVar" = []
    final_variable_without_subscript: "Final" = []
```

Reassigning a name already declared `ClassVar` is accepted.

```py
class P:
    class_variable: ClassVar[list] = [10, 20, 30, 40, 50]
    class_variable = [*class_variable[0::1], *class_variable[2::3]]
```

For `ctypes.Structure`, `_fields_` is accepted, while an unrelated mutable attribute is reported.

```py
import ctypes


class S(ctypes.Structure):
    # snapshot: mutable-class-default
    test = [""]
    _fields_ = [
        ("attr_set", ctypes.c_uint64),
        ("attr_clr", ctypes.c_uint64),
        ("propagation", ctypes.c_uint64),
        ("userns_fd", ctypes.c_uint64),
    ]
```

```snapshot
error[RUF012]: Mutable default value for class attribute
   --> src/mdtest_snippet.py:134:12
    |
134 |     test = [""]
    |            ^^^^
help: Consider initializing in `__init__` or annotating with `typing.ClassVar`
```

Little-endian and big-endian structures follow the same rule.

```py
class LES(ctypes.LittleEndianStructure):
    # error: 12 [mutable-class-default] "Mutable default value for class attribute"
    test = [""]
    _fields_ = [
        ("attr_set", ctypes.c_uint64),
        ("attr_clr", ctypes.c_uint64),
        ("propagation", ctypes.c_uint64),
        ("userns_fd", ctypes.c_uint64),
    ]


class BES(ctypes.BigEndianStructure):
    # error: 12 [mutable-class-default] "Mutable default value for class attribute"
    test = [""]
    _fields_ = [
        ("attr_set", ctypes.c_uint64),
        ("attr_clr", ctypes.c_uint64),
        ("propagation", ctypes.c_uint64),
        ("userns_fd", ctypes.c_uint64),
    ]
```

The corresponding union classes also allow `_fields_` but report the unrelated mutable attribute.

```py
class U(ctypes.Union):
    # error: 12 [mutable-class-default] "Mutable default value for class attribute"
    test = [""]
    _fields_ = [
        ("a", LES),
        ("b", BES),
    ]


class LEU(ctypes.LittleEndianUnion):
    # error: 12 [mutable-class-default] "Mutable default value for class attribute"
    test = [""]
    _fields_ = [
        ("a", LES),
        ("b", BES),
    ]


class BEU(ctypes.BigEndianUnion):
    # error: 12 [mutable-class-default] "Mutable default value for class attribute"
    test = [""]
    _fields_ = [
        ("a", LES),
        ("b", BES),
    ]
```

## Deferred annotations

With deferred annotations, a `ClassVar` imported only for type checking is recognized
([#15857](https://github.com/astral-sh/ruff/issues/15857)).

```py
from __future__ import annotations

import typing


class Example:
    """Class that uses ClassVar."""

    options: ClassVar[dict[str, str]] = {}


if typing.TYPE_CHECKING:
    from typing import ClassVar
```

## Stringized annotations

Single-quoted annotations, qualified `typing` names, reassignment after a stringized `ClassVar`,
and `TYPE_CHECKING`-only imports are handled consistently
([#12288](https://github.com/astral-sh/ruff/issues/12288)). Invalid annotation syntax still
reports `RUF012`.

```py
import typing
from typing import ClassVar, Final


class C:
    cv_orig: ClassVar[list[int]] = []
    cv_str: 'ClassVar[list[int]]' = []

    cv_final_orig: Final[list[int]] = []
    cv_final_str: 'Final[list[int]]' = []

    use_case: 'Final[list[C]]' = []

    typing_cv_str: 'typing.ClassVar[list[int]]' = []
    typing_final_str: 'typing.Final[list[int]]' = []

    cv_reassigned: 'ClassVar[list[int]]' = []
    cv_reassigned = []

    # error: 37 [mutable-class-default] "Mutable default value for class attribute"
    invalid_syntax: 'not valid [' = []
    # error: 32 [mutable-class-default] "Mutable default value for class attribute"
    mutable_str: 'list[int]' = []


class DeferredStringized:
    options: 'DeferredClassVar[dict[str, str]]' = {}


if typing.TYPE_CHECKING:
    from typing import ClassVar as DeferredClassVar
```
