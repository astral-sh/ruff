# `non-unique-enums` (`PIE796`)

```toml
target-version = "py315"
lint.select = ["PIE796"]
```

## Enum values

A repeated enum value is reported with the value rendered in the diagnostic.

```py
import enum
from enum import Enum, unique

class FakeEnum1(enum.Enum):
    A = "A"
    B = "B"
    C = "B"  # snapshot: non-unique-enums
```

```snapshot
error[PIE796]: Enum contains duplicate value: `"B"`
 --> src/mdtest_snippet.py:7:5
  |
7 |     C = "B"  # snapshot: non-unique-enums
  |     ^^^^^^^
```

Integer values are checked too.

```py
class FakeEnum2(Enum):
    A = 1
    B = 2
    C = 2  # snapshot: non-unique-enums
```

```snapshot
error[PIE796]: Enum contains duplicate value: `2`
  --> src/mdtest_snippet.py:11:5
   |
11 |     C = 2  # snapshot: non-unique-enums
   |     ^^^^^
```

A `str` mixin does not suppress the check.

```py
class FakeEnum3(str, Enum):
    A = "1"
    B = "2"
    C = "2"  # snapshot: non-unique-enums
```

```snapshot
error[PIE796]: Enum contains duplicate value: `"2"`
  --> src/mdtest_snippet.py:15:5
   |
15 |     C = "2"  # snapshot: non-unique-enums
   |     ^^^^^^^
```

Float, boolean, and `None` values are rendered separately.

```py
class FakeEnum4(Enum):
    A = 1.0
    B = 2.5
    C = 2.5  # snapshot: non-unique-enums

class FakeEnum5(Enum):
    A = 1.0
    B = True
    C = False
    D = False  # snapshot: non-unique-enums

class FakeEnum6(Enum):
    A = 1
    B = 2
    C = None
    D = None  # snapshot: non-unique-enums
```

```snapshot
error[PIE796]: Enum contains duplicate value: `2.5`
  --> src/mdtest_snippet.py:19:5
   |
19 |     C = 2.5  # snapshot: non-unique-enums
   |     ^^^^^^^

error[PIE796]: Enum contains duplicate value: `False`
  --> src/mdtest_snippet.py:25:5
   |
25 |     D = False  # snapshot: non-unique-enums
   |     ^^^^^^^^^

error[PIE796]: Enum contains duplicate value: `None`
  --> src/mdtest_snippet.py:31:5
   |
31 |     D = None  # snapshot: non-unique-enums
   |     ^^^^^^^^
```

A `@unique` decorator does not suppress duplicate-value diagnostics. Unique assignments
and calls to `enum.auto()` are accepted.

```py
@enum.unique
class FakeEnum7(enum.Enum):  # ok
    A = "A"
    B = "B"
    C = "C"

@unique
class FakeEnum8(Enum):
    A = 1
    B = 2
    C = 2  # error: [non-unique-enums] "duplicate value: `2`"

class FakeEnum9(enum.Enum):  # ok
    A = "A"
    B = "B"
    C = "C"

class FakeEnum10(enum.Enum):  # ok
    A = enum.auto()
    B = enum.auto()
    C = enum.auto()
```

In Python source files, repeated ellipses and casts of ellipses are still duplicates.

```py
class FakeEnum10(enum.Enum):
    A = ...
    B = ...  # snapshot: non-unique-enums
    C = ...  # error: [non-unique-enums] "duplicate value: `...`"
```

```snapshot
error[PIE796]: Enum contains duplicate value: `...`
  --> src/mdtest_snippet.py:55:5
   |
55 |     B = ...  # snapshot: non-unique-enums
   |     ^^^^^^^
```

```py
from typing import cast

class FakeEnum11(enum.Enum):
    A = cast(SomeType, ...)
    B = cast(SomeType, ...)  # snapshot: non-unique-enums
    C = cast(SomeType, ...)  # error: [non-unique-enums] "duplicate value: `cast(SomeType, ...)`"
```

```snapshot
error[PIE796]: Enum contains duplicate value: `cast(SomeType, ...)`
  --> src/mdtest_snippet.py:61:5
   |
61 |     B = cast(SomeType, ...)  # snapshot: non-unique-enums
   |     ^^^^^^^^^^^^^^^^^^^^^^^
```

Tuples containing `enum.auto()` are not compared as duplicate values.

```py
class FakeEnum12(enum.Enum):  # ok
    A = enum.auto(), 0
    B = enum.auto(), 1
    C = enum.auto(), 0

```

## Distinct objects

Each call to the built-in `object()` creates a distinct value. Reusing the same
object creates an alias.

```py
from enum import Enum

shared = object()

class Sentinel(Enum):
    A = object()
    B = object()
    C = shared
    D = shared  # error: [non-unique-enums]
```

The same applies to qualified and aliased calls.

```py
import builtins
from builtins import object as new

class Qualified(Enum):
    A = builtins.object()
    B = builtins.object()
    C = new()
    D = new()
```

## Calls that can return the same value

The class can shadow the built-in `object`.

```py
from enum import Enum

class Shadowed(Enum):
    object = int
    A = object()
    B = object()  # error: [non-unique-enums]
```

Passing a fresh object to a function does not guarantee a distinct return value.

```py
class Wrapped(Enum):
    A = bool(object())
    B = bool(object())  # error: [non-unique-enums]
```

## Stub files

Ellipses and casts of ellipses stand for unknown values in a stub, so they are not
reported as duplicates.

```pyi
import enum

class FakeEnum1(enum.Enum):
    A = ...
    B = ...
    C = ...

from typing import cast

class FakeEnum2(enum.Enum):
    A = cast(SomeType, ...)
    B = cast(SomeType, ...)
    C = cast(SomeType, ...)

```
