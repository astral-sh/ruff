# `unannotated-attrs-field`

```toml
lint.preview = true
lint.select = ["unannotated-attrs-field"]
```

## Explicit types

Classic decorators collect only explicit fields by default, so annotating `year` leaves `label`
as a class variable.

```py
import attr

@attr.attrs(slots=True)
class VersionInfo:
    label: str = "year"
    year = attr.attrib(type=int)  # snapshot: unannotated-attrs-field

@attr.define
class A:
    a = attr.ib(type=int | None, default=None)  # snapshot: unannotated-attrs-field
```

```snapshot
error[unannotated-attrs-field]: Missing type annotation for attrs field
 --> src/mdtest_snippet.py:6:5
  |
6 |     year = attr.attrib(type=int)  # snapshot: unannotated-attrs-field
  |     ^^^^
help: Replace the `type` argument with a field annotation
  |
5 |     label: str = "year"
  -     year = attr.attrib(type=int)  # snapshot: unannotated-attrs-field
6 +     year: int = attr.attrib()  # snapshot: unannotated-attrs-field
7 |
  |
note: This is an unsafe fix and may change runtime behavior


error[unannotated-attrs-field]: Missing type annotation for attrs field
  --> src/mdtest_snippet.py:10:5
   |
10 |     a = attr.ib(type=int | None, default=None)  # snapshot: unannotated-attrs-field
   |     ^
help: Replace the `type` argument with a field annotation
   |
9  | class A:
   -     a = attr.ib(type=int | None, default=None)  # snapshot: unannotated-attrs-field
10 +     a: int | None = attr.ib(default=None)  # snapshot: unannotated-attrs-field
   |
note: This is an unsafe fix and may change runtime behavior
```

## Aliases and nested classes

An annotated explicit field and a `ClassVar` do not prevent the fix.

```py
from attrs import frozen as immutable, field as member
from typing import ClassVar
import attr as a

def make_class():
    @immutable()
    class Node:
        kind: ClassVar[str] = "node"
        name: str = member()
        children = member(factory=list, type="list[Node]")  # snapshot: unannotated-attrs-field

    return Node

@a.attributes
class Legacy:
    value = a.attr(type=int)  # error: [unannotated-attrs-field]

@a.mutable
class Modern:
    value = a.field(type=int)  # error: [unannotated-attrs-field]
```

```snapshot
error[unannotated-attrs-field]: Missing type annotation for attrs field
  --> src/mdtest_snippet.py:10:9
   |
10 |         children = member(factory=list, type="list[Node]")  # snapshot: unannotated-attrs-field
   |         ^^^^^^^^
help: Replace the `type` argument with a field annotation
   |
9  |         name: str = member()
   -         children = member(factory=list, type="list[Node]")  # snapshot: unannotated-attrs-field
10 +         children: "list[Node]" = member(factory=list)  # snapshot: unannotated-attrs-field
11 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Missing types

Ruff does not infer an annotation from a default, factory, or converter. `type=None` is the
default and does not provide a type.

```py
import attrs

@attrs.define
class Example:
    required = attrs.field()  # snapshot: unannotated-attrs-field
    optional = attrs.field(default=0, type=None)  # error: [unannotated-attrs-field]
    items = attrs.field(factory=list, converter=list)  # error: [unannotated-attrs-field]
```

```snapshot
error[unannotated-attrs-field]: Missing type annotation for attrs field
 --> src/mdtest_snippet.py:5:5
  |
5 |     required = attrs.field()  # snapshot: unannotated-attrs-field
  |     ^^^^^^^^
help: Add a type annotation to the field
```

## Field collection

With automatic field discovery, annotating `value` would turn `label` into another field.
Ruff reports the missing annotation but withholds the fix.

```py
import attrs

@attrs.define
class Mixed:
    label: str = "value"
    value = attrs.field(type=int)  # snapshot: unannotated-attrs-field
```

```snapshot
error[unannotated-attrs-field]: Missing type annotation for attrs field
 --> src/mdtest_snippet.py:6:5
  |
6 |     value = attrs.field(type=int)  # snapshot: unannotated-attrs-field
  |     ^^^^^
help: Replace the `type` argument with a field annotation
info: Annotating all explicit fields may cause attrs to collect other annotated attributes
```

Setting `auto_attribs=False` keeps `label` out of the constructor.

```py
@attrs.define(auto_attribs=False)
class Explicit:
    label: str = "value"
    # snapshot: unannotated-attrs-field
    values = attrs.field(
        factory=list,
        type=list[int],
        repr=False,
    )
```

```snapshot
error[unannotated-attrs-field]: Missing type annotation for attrs field
  --> src/mdtest_snippet.py:11:5
   |
11 |     values = attrs.field(
   |     ^^^^^^
help: Replace the `type` argument with a field annotation
   |
10 |     # snapshot: unannotated-attrs-field
   -     values = attrs.field(
11 +     values: list[int] = attrs.field(
12 |         factory=list,
   -         type=list[int],
13 |         repr=False,
   |
note: This is an unsafe fix and may change runtime behavior
```

## Other assignments

```py
import attr
import attrs
from dataclasses import dataclass, field

@attr.s
class Example:
    plain = 1
    default = attr.Factory(list)
    other = field()
    annotated: int = attr.ib()
    before: int
    before = attr.ib()
    after = attr.ib()
    after: str
    temporary = attr.ib()
    temporary = 1

    def method(self):
        local = attr.ib()

@attrs.define
class Shadowed:
    field = object
    value = field()

@attr.s(these={"x": attr.ib()})
class Explicit:
    other = attr.ib()

@dataclass
class Record:
    x = attr.ib()

class Plain:
    x = attrs.field()
```

## Stringified annotations

With postponed annotations, attrs can miss an aliased `ClassVar` and treat it as a field.

```py
from __future__ import annotations
from typing import ClassVar as CV
import attrs

@attrs.define
class Example:
    label: CV[str] = "value"
    value = attrs.field(type=int)  # snapshot: unannotated-attrs-field
```

```snapshot
error[unannotated-attrs-field]: Missing type annotation for attrs field
 --> src/mdtest_snippet.py:8:5
  |
8 |     value = attrs.field(type=int)  # snapshot: unannotated-attrs-field
  |     ^^^^^
help: Replace the `type` argument with a field annotation
info: Annotating all explicit fields may cause attrs to collect other annotated attributes
```

## Fixes that require manual review

Ruff withholds the fix if it would discard a comment, conflict with a type comment, or move a
function call into an annotation.

```py
from attr import s, ib

@s
class Example:
    # snapshot: unannotated-attrs-field
    first = ib(
        type=int,  # keep this comment
    )
    # snapshot: unannotated-attrs-field
    second = ib(type=str)  # type: str
    third = ib(type=choose_type())  # snapshot: unannotated-attrs-field
    (fourth) = ib(type=float)  # error: [unannotated-attrs-field]
```

```snapshot
error[unannotated-attrs-field]: Missing type annotation for attrs field
 --> src/mdtest_snippet.py:6:5
  |
6 |     first = ib(
  |     ^^^^^
help: Replace the `type` argument with a field annotation


error[unannotated-attrs-field]: Missing type annotation for attrs field
  --> src/mdtest_snippet.py:10:5
   |
10 |     second = ib(type=str)  # type: str
   |     ^^^^^^
help: Replace the `type` argument with a field annotation


error[unannotated-attrs-field]: Missing type annotation for attrs field
  --> src/mdtest_snippet.py:11:5
   |
11 |     third = ib(type=choose_type())  # snapshot: unannotated-attrs-field
   |     ^^^^^
help: Replace the `type` argument with a field annotation
```
