# `generic-not-last-base-class` (`PYI059`)

```toml
target-version = "py315"
lint.select = ["PYI059"]
```

## Generic base order

Move `Generic` to the end of a class’s base list. These reordering fixes are unsafe.

```pyi
from typing import Container, Generic, Iterable, Sized, Tuple, TypeVar
import typing as t

T = TypeVar("T")
K = TypeVar("K")
V = TypeVar("V")

# snapshot: generic-not-last-base-class
class LinkedList(Generic[T], Sized):  # PYI059
    def __init__(self) -> None: ...
    def push(self, item: T) -> None: ...
```

```snapshot
error[PYI059]: `Generic[]` should always be the last base class
 --> src/mdtest_snippet.pyi:9:17
  |
9 | class LinkedList(Generic[T], Sized):  # PYI059
  |                 ^^^^^^^^^^^^^^^^^^^
help: Move `Generic[]` to the end
   |
8  | # snapshot: generic-not-last-base-class
   - class LinkedList(Generic[T], Sized):  # PYI059
9  + class LinkedList(Sized, Generic[T]):  # PYI059
10 |     def __init__(self) -> None: ...
   |
note: This is an unsafe fix and may change runtime behavior
```

The same rewrite preserves multiline bases and qualified `Generic` references.

```pyi
# snapshot: generic-not-last-base-class
class MyMapping(  # PYI059
    t.Generic[K, V],
    Iterable[Tuple[K, V]],
    Container[Tuple[K, V]],
): ...
```

```snapshot
error[PYI059]: `Generic[]` should always be the last base class
  --> src/mdtest_snippet.pyi:13:16
   |
13 |   class MyMapping(  # PYI059
   |  ________________^
14 | |     t.Generic[K, V],
15 | |     Iterable[Tuple[K, V]],
16 | |     Container[Tuple[K, V]],
17 | | ): ...
   | |_^
help: Move `Generic[]` to the end
   |
13 | class MyMapping(  # PYI059
   -     t.Generic[K, V],
14 |     Iterable[Tuple[K, V]],
   -     Container[Tuple[K, V]],
15 +     Container[Tuple[K, V]], t.Generic[K, V],
16 | ): ...
   |
note: This is an unsafe fix and may change runtime behavior
```

A bare `Generic` is reported as well, even though that base independently raises a `TypeError`.

```pyi
# Inheriting from just `Generic` is a TypeError, but it's probably fine
# to flag this issue in this case as well, since after fixing the error
# the Generic's position issue persists.
# snapshot: generic-not-last-base-class
class Foo(Generic, LinkedList): ...  # PYI059
```

```snapshot
error[PYI059]: `Generic[]` should always be the last base class
  --> src/mdtest_snippet.pyi:22:10
   |
22 | class Foo(Generic, LinkedList): ...  # PYI059
   |          ^^^^^^^^^^^^^^^^^^^^^
help: Move `Generic[]` to the end
   |
21 | # snapshot: generic-not-last-base-class
   - class Foo(Generic, LinkedList): ...  # PYI059
22 + class Foo(LinkedList, Generic): ...  # PYI059
23 | # snapshot: generic-not-last-base-class
   |
note: This is an unsafe fix and may change runtime behavior
```

Reordering a heavily commented base list may remove comments attached to the moved base; the fix remains unsafe.

<!-- fmt:off -->

```pyi
# snapshot: generic-not-last-base-class
class Foo(  # comment about the bracket
    # Part 1 of multiline comment 1
    # Part 2 of multiline comment 1
    Generic[T]  # comment about Generic[T]  # PYI059
    # another comment?
    ,  # comment about the comma?
    # part 1 of multiline comment 2
    # part 2 of multiline comment 2
    int,  # comment about int
    # yet another comment?
):  # and another one for good measure
    ...
```

```snapshot
error[PYI059]: `Generic[]` should always be the last base class
  --> src/mdtest_snippet.pyi:24:10
   |
24 |   class Foo(  # comment about the bracket
   |  __________^
25 | |     # Part 1 of multiline comment 1
26 | |     # Part 2 of multiline comment 1
27 | |     Generic[T]  # comment about Generic[T]  # PYI059
28 | |     # another comment?
29 | |     ,  # comment about the comma?
30 | |     # part 1 of multiline comment 2
31 | |     # part 2 of multiline comment 2
32 | |     int,  # comment about int
33 | |     # yet another comment?
34 | | ):  # and another one for good measure
   | |_^
help: Move `Generic[]` to the end
   |
26 |     # Part 2 of multiline comment 1
   -     Generic[T]  # comment about Generic[T]  # PYI059
   -     # another comment?
   -     ,  # comment about the comma?
27 +     # comment about the comma?
28 |     # part 1 of multiline comment 2
29 |     # part 2 of multiline comment 2
   -     int,  # comment about int
30 +     int, Generic[T],  # comment about int
31 |     # yet another comment?
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

When `Generic` occurs more than once, Ruff reports the order without offering a fix. A sole
`Generic` base or one already in last position is accepted.

```pyi
# in case of multiple Generic[] inheritance, don't fix it.
# snapshot: generic-not-last-base-class
class C(Generic[T], Generic[K, V]): ...  # PYI059

# Negative cases
class MyList(Sized, Generic[T]):  # Generic already in last place
    def __init__(self) -> None: ...

class SomeGeneric(Generic[T]):  # Only one generic
    ...
```

```snapshot
error[PYI059]: `Generic[]` should always be the last base class
  --> src/mdtest_snippet.pyi:38:8
   |
38 | class C(Generic[T], Generic[K, V]): ...  # PYI059
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Move `Generic[]` to the end
```
