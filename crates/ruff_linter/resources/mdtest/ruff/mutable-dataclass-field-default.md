# `mutable-dataclass-field-default` (`RUF008`)

```toml
target-version = "py315"
lint.select = ["RUF008"]
```

## Dataclasses

Mutable field defaults are reported in both modes. Unannotated attributes, named defaults, factories, immutable annotations, and `ClassVar` attributes are accepted.

```py
import typing
from dataclasses import dataclass, field
from typing import ClassVar, Sequence

KNOWINGLY_MUTABLE_DEFAULT = []
```

```py
@dataclass
class A:
    # snapshot: mutable-dataclass-field-default
    mutable_default: list[int] = []
    immutable_annotation: typing.Sequence[int] = []
    without_annotation = []
    correct_code: list[int] = KNOWINGLY_MUTABLE_DEFAULT
    perfectly_fine: list[int] = field(default_factory=list)
    class_variable: typing.ClassVar[list[int]] = []
```

```snapshot
error[RUF008]: Do not use mutable default values for dataclass attributes
 --> src/mdtest_snippet.py:9:34
  |
9 |     mutable_default: list[int] = []
  |                                  ^^
```

```py
@dataclass
class B:
    # error: [mutable-dataclass-field-default]
    mutable_default: list[int] = []
    immutable_annotation: Sequence[int] = []
    without_annotation = []
    correct_code: list[int] = KNOWINGLY_MUTABLE_DEFAULT
    perfectly_fine: list[int] = field(default_factory=list)
    class_variable: ClassVar[list[int]] = []
```

Quoted annotations are not resolved in the same way as ordinary annotations ([#15857](https://github.com/astral-sh/ruff/issues/15857)).

```py
@dataclass
class AWithQuotes:
    # snapshot: mutable-dataclass-field-default
    mutable_default: "list[int]" = []
    # error: [mutable-dataclass-field-default]
    immutable_annotation: "typing.Sequence[int]" = []
    without_annotation = []
    correct_code: "list[int]" = KNOWINGLY_MUTABLE_DEFAULT
    perfectly_fine: "list[int]" = field(default_factory=list)
    # snapshot: mutable-dataclass-field-default
    class_variable: "typing.ClassVar[list[int]]" = []
```

```snapshot
error[RUF008]: Do not use mutable default values for dataclass attributes
  --> src/mdtest_snippet.py:27:36
   |
27 |     mutable_default: "list[int]" = []
   |                                    ^^


error[RUF008]: Do not use mutable default values for dataclass attributes
  --> src/mdtest_snippet.py:34:52
   |
34 |     class_variable: "typing.ClassVar[list[int]]" = []
   |                                                    ^^
```

## Stable and preview behavior

Stable mode accepts mutable defaults passed through `dataclasses.field`, `attrs.field`, and legacy `attr.ib`; preview reports them.

```py
from dataclasses import dataclass, field

import attr
import attrs

@dataclass
class Example:
    value: list[int] = field(default=[])  # error(preview): [mutable-dataclass-field-default]

@attrs.define
class AttrsExample:
    value: list[int] = attrs.field(default=[])  # error(preview): [mutable-dataclass-field-default]

@attr.s
class F:
    # snapshot(preview): mutable-dataclass-field-default
    mutable_default: list[int] = attr.ib(default=[])  # RUF008
    # error(preview): [mutable-dataclass-field-default]
    mutable_default2: dict[str, int] = attr.ib(default={})  # RUF008
    correct_factory: list[int] = attr.ib(factory=list)  # okay
    immutable_default: tuple[int, ...] = attr.ib(default=())  # okay
```

```snapshot
error[RUF008]: Do not use mutable default values for dataclass attributes
  --> src/mdtest_snippet.py:17:50
   |
17 |     mutable_default: list[int] = attr.ib(default=[])  # RUF008
   |                                                  ^^
```

## Dataclass field defaults in preview

```toml
target-version = "py315"
lint.select = ["RUF008"]
lint.preview = true
```

Preview mode also checks mutable values passed as the `default` argument to `dataclasses.field`. Factories, immutable defaults, named values, and class variables are accepted.

```py
from dataclasses import dataclass, field
from typing import ClassVar

KNOWINGLY_MUTABLE_DEFAULT = []
```

```py
@dataclass
class C:
    # snapshot: mutable-dataclass-field-default
    mutable_default: list[int] = field(default=[])  # RUF008
    # error: [mutable-dataclass-field-default]
    mutable_default2: dict[str, int] = field(default={})  # RUF008
    # snapshot: mutable-dataclass-field-default
    mutable_default3: set[int] = field(default=set())  # RUF008
    # snapshot: mutable-dataclass-field-default
    mutable_default4: dict[str, int] = field(default=dict())  # RUF008
    correct_factory: list[int] = field(default_factory=list)  # okay
    immutable_default: tuple[int, ...] = field(default=())  # okay
    immutable_default2: str = field(default="hello")  # okay
    immutable_default3: int = field(default=1)  # okay
    non_mutable_var: list[int] = field(default=KNOWINGLY_MUTABLE_DEFAULT)  # okay
    class_variable: ClassVar[list[int]] = field(default=[])  # okay
```

```snapshot
error[RUF008]: Do not use mutable default values for dataclass attributes
 --> src/mdtest_snippet.py:8:48
  |
8 |     mutable_default: list[int] = field(default=[])  # RUF008
  |                                                ^^


error[RUF008]: Do not use mutable default values for dataclass attributes
  --> src/mdtest_snippet.py:12:48
   |
12 |     mutable_default3: set[int] = field(default=set())  # RUF008
   |                                                ^^^^^


error[RUF008]: Do not use mutable default values for dataclass attributes
  --> src/mdtest_snippet.py:14:54
   |
14 |     mutable_default4: dict[str, int] = field(default=dict())  # RUF008
   |                                                      ^^^^^^
```

## attrs classes

Ruff recognizes both `attrs` and `attr` class decorators. The same exclusions apply to ordinary mutable defaults.

```py
import typing
from typing import ClassVar, Sequence

import attr, attrs
from attr import s
from attrs import define, frozen

KNOWINGLY_MUTABLE_DEFAULT = []
```

```py
@define
class A:
    # snapshot: mutable-dataclass-field-default
    mutable_default: list[int] = []
    immutable_annotation: typing.Sequence[int] = []
    without_annotation = []
    correct_code: list[int] = KNOWINGLY_MUTABLE_DEFAULT
    perfectly_fine: list[int] = field(default_factory=list)
    class_variable: typing.ClassVar[list[int]] = []
```

```snapshot
error[RUF008]: Do not use mutable default values for dataclass attributes
  --> src/mdtest_snippet.py:12:34
   |
12 |     mutable_default: list[int] = []
   |                                  ^^
```

```py
@frozen
class B:
    # error: [mutable-dataclass-field-default]
    mutable_default: list[int] = []
    immutable_annotation: Sequence[int] = []
    without_annotation = []
    correct_code: list[int] = KNOWINGLY_MUTABLE_DEFAULT
    perfectly_fine: list[int] = field(default_factory=list)
    class_variable: ClassVar[list[int]] = []
```

```py
@attr.s
class C:
    # error: [mutable-dataclass-field-default]
    mutable_default: list[int] = []
    immutable_annotation: Sequence[int] = []
    without_annotation = []
    correct_code: list[int] = KNOWINGLY_MUTABLE_DEFAULT
    perfectly_fine: list[int] = field(default_factory=list)
    class_variable: ClassVar[list[int]] = []
```

```py
@s
class D:
    # error: [mutable-dataclass-field-default]
    mutable_default: list[int] = []
    immutable_annotation: Sequence[int] = []
    without_annotation = []
    correct_code: list[int] = KNOWINGLY_MUTABLE_DEFAULT
    perfectly_fine: list[int] = field(default_factory=list)
    class_variable: ClassVar[list[int]] = []
```

## attrs field defaults in preview

```toml
target-version = "py315"
lint.select = ["RUF008"]
lint.preview = true
```

Preview mode checks `attrs.field`, `attr.ib`, and `attr.attrib` defaults. A factory, an immutable value, a named default, or a `ClassVar` remains accepted.

```py
from typing import ClassVar

import attr
import attrs
from attrs import define

KNOWINGLY_MUTABLE_DEFAULT = []
```

```py
@define
class E:
    # snapshot: mutable-dataclass-field-default
    mutable_default: list[int] = attrs.field(default=[])  # RUF008
    # error: [mutable-dataclass-field-default]
    mutable_default2: dict[str, int] = attrs.field(default={})  # RUF008
    # snapshot: mutable-dataclass-field-default
    mutable_default3: set[int] = attrs.field(default=set())  # RUF008
    # error: [mutable-dataclass-field-default]
    mutable_default4: dict[str, int] = attrs.field(default=dict())  # RUF008
    correct_factory: list[int] = attrs.field(factory=list)  # okay
    immutable_default: tuple[int, ...] = attrs.field(default=())  # okay
    immutable_default2: str = attrs.field(default="hello")  # okay
    immutable_default3: int = attrs.field(default=1)  # okay
    non_mutable_var: list[int] = attrs.field(default=KNOWINGLY_MUTABLE_DEFAULT)  # okay
    class_variable: ClassVar[list[int]] = attrs.field(default=[])  # okay
```

```snapshot
error[RUF008]: Do not use mutable default values for dataclass attributes
  --> src/mdtest_snippet.py:11:54
   |
11 |     mutable_default: list[int] = attrs.field(default=[])  # RUF008
   |                                                      ^^


error[RUF008]: Do not use mutable default values for dataclass attributes
  --> src/mdtest_snippet.py:15:54
   |
15 |     mutable_default3: set[int] = attrs.field(default=set())  # RUF008
   |                                                      ^^^^^
```

```py
@attr.s
class G:
    # error: [mutable-dataclass-field-default]
    mutable_default: list[int] = attr.attrib(default=[])  # RUF008
    # snapshot: mutable-dataclass-field-default
    mutable_default2: set[int] = attr.attrib(default=set())  # RUF008
    correct_factory: list[int] = attr.attrib(factory=list)  # okay
```

```snapshot
error[RUF008]: Do not use mutable default values for dataclass attributes
  --> src/mdtest_snippet.py:29:54
   |
29 |     mutable_default2: set[int] = attr.attrib(default=set())  # RUF008
   |                                                      ^^^^^
```

## A deferred `ClassVar` annotation

A mutable default is accepted for a class variable even when postponed annotations allow
`ClassVar` to be imported later under `TYPE_CHECKING` ([#15857](https://github.com/astral-sh/ruff/issues/15857)).

```py
from __future__ import annotations

import typing
from dataclasses import dataclass


@dataclass
class Example:
    """Class that uses ClassVar."""

    options: ClassVar[dict[str, str]] = {}


if typing.TYPE_CHECKING:
    from typing import ClassVar
```
