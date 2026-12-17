# `quoted-annotation-in-stub` (`PYI020`)

```toml
target-version = "py315"
lint.select = ["PYI020"]
```

## Annotation positions

Stub annotations support forward references without quotes. Ruff removes quotes from parameters,
returns, type aliases, base classes, and annotations nested in other types. String arguments to
`Literal` and empty strings are accepted.

```pyi
import sys
import typing
from typing import Annotated, Literal, TypeAlias, TypeVar

import typing_extensions
```

```pyi
# snapshot: quoted-annotation-in-stub
def f(x: "int"): ...  # Y020 Quoted annotations should never be used in stubs
```

```snapshot
error[PYI020]: Quoted annotations should not be included in stubs
 --> src/mdtest_snippet.pyi:7:10
  |
7 | def f(x: "int"): ...  # Y020 Quoted annotations should never be used in stubs
  |          ^^^^^
help: Remove quotes
  |
6 | # snapshot: quoted-annotation-in-stub
  - def f(x: "int"): ...  # Y020 Quoted annotations should never be used in stubs
7 + def f(x: int): ...  # Y020 Quoted annotations should never be used in stubs
8 | # snapshot: quoted-annotation-in-stub
  |
```

```pyi
# snapshot: quoted-annotation-in-stub
def g(x: list["int"]): ...  # Y020 Quoted annotations should never be used in stubs
```

```snapshot
error[PYI020]: Quoted annotations should not be included in stubs
 --> src/mdtest_snippet.pyi:9:15
  |
9 | def g(x: list["int"]): ...  # Y020 Quoted annotations should never be used in stubs
  |               ^^^^^
help: Remove quotes
   |
8  | # snapshot: quoted-annotation-in-stub
   - def g(x: list["int"]): ...  # Y020 Quoted annotations should never be used in stubs
9  + def g(x: list[int]): ...  # Y020 Quoted annotations should never be used in stubs
10 | # snapshot: quoted-annotation-in-stub
   |
```

```pyi
# snapshot: quoted-annotation-in-stub
_T = TypeVar("_T", bound="int")  # Y020 Quoted annotations should never be used in stubs
```

```snapshot
error[PYI020]: Quoted annotations should not be included in stubs
  --> src/mdtest_snippet.pyi:11:26
   |
11 | _T = TypeVar("_T", bound="int")  # Y020 Quoted annotations should never be used in stubs
   |                          ^^^^^
help: Remove quotes
   |
10 | # snapshot: quoted-annotation-in-stub
   - _T = TypeVar("_T", bound="int")  # Y020 Quoted annotations should never be used in stubs
11 + _T = TypeVar("_T", bound=int)  # Y020 Quoted annotations should never be used in stubs
12 | def h(
   |
```

```pyi
def h(
    w: Literal["a", "b"],
    x: typing.Literal["c"],
    y: typing_extensions.Literal["d"],
    z: _T,
) -> _T: ...
```

```pyi
# snapshot: quoted-annotation-in-stub
def j() -> "int": ...  # Y020 Quoted annotations should never be used in stubs
```

```snapshot
error[PYI020]: Quoted annotations should not be included in stubs
  --> src/mdtest_snippet.pyi:19:12
   |
19 | def j() -> "int": ...  # Y020 Quoted annotations should never be used in stubs
   |            ^^^^^
help: Remove quotes
   |
18 | # snapshot: quoted-annotation-in-stub
   - def j() -> "int": ...  # Y020 Quoted annotations should never be used in stubs
19 + def j() -> int: ...  # Y020 Quoted annotations should never be used in stubs
20 | # snapshot: quoted-annotation-in-stub
   |
```

```pyi
# snapshot: quoted-annotation-in-stub
Alias: TypeAlias = list["int"]  # Y020 Quoted annotations should never be used in stubs
```

```snapshot
error[PYI020]: Quoted annotations should not be included in stubs
  --> src/mdtest_snippet.pyi:21:25
   |
21 | Alias: TypeAlias = list["int"]  # Y020 Quoted annotations should never be used in stubs
   |                         ^^^^^
help: Remove quotes
   |
20 | # snapshot: quoted-annotation-in-stub
   - Alias: TypeAlias = list["int"]  # Y020 Quoted annotations should never be used in stubs
21 + Alias: TypeAlias = list[int]  # Y020 Quoted annotations should never be used in stubs
22 | # snapshot: quoted-annotation-in-stub
   |
```

```pyi
# snapshot: quoted-annotation-in-stub
class Child(list["int"]):  # Y020 Quoted annotations should never be used in stubs
    """Documented and guaranteed useful."""
```

```snapshot
error[PYI020]: Quoted annotations should not be included in stubs
  --> src/mdtest_snippet.pyi:23:18
   |
23 | class Child(list["int"]):  # Y020 Quoted annotations should never be used in stubs
   |                  ^^^^^
help: Remove quotes
   |
22 | # snapshot: quoted-annotation-in-stub
   - class Child(list["int"]):  # Y020 Quoted annotations should never be used in stubs
23 + class Child(list[int]):  # Y020 Quoted annotations should never be used in stubs
24 |     """Documented and guaranteed useful."""
   |
```

```pyi
if sys.platform == "linux":
    # snapshot: quoted-annotation-in-stub
    f: "int"  # Y020 Quoted annotations should never be used in stubs
elif sys.platform == "win32":
    # error: [quoted-annotation-in-stub]
    f: "str"  # Y020 Quoted annotations should never be used in stubs
else:
    # error: [quoted-annotation-in-stub]
    f: "bytes"  # Y020 Quoted annotations should never be used in stubs
```

```snapshot
error[PYI020]: Quoted annotations should not be included in stubs
  --> src/mdtest_snippet.pyi:27:8
   |
27 |     f: "int"  # Y020 Quoted annotations should never be used in stubs
   |        ^^^^^
help: Remove quotes
   |
26 |     # snapshot: quoted-annotation-in-stub
   -     f: "int"  # Y020 Quoted annotations should never be used in stubs
27 +     f: int  # Y020 Quoted annotations should never be used in stubs
28 | elif sys.platform == "win32":
   |
```

```pyi
k = ""
el = r""
```
