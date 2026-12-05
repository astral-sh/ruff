# `unused-private-type-alias` (`PYI047`)

```toml
target-version = "py315"
lint.select = ["PYI047"]
```

## Annotated aliases

An unused private type alias is reported. References in annotations, including references to an
alias declared in conditional branches, count as uses.

```pyi
import typing
import sys
from typing import TypeAlias

_UnusedPrivateTypeAlias: TypeAlias = int | None  # snapshot: unused-private-type-alias
```

```snapshot
error[PYI047]: Private TypeAlias `_UnusedPrivateTypeAlias` is never used
 --> src/mdtest_snippet.pyi:5:1
  |
5 | _UnusedPrivateTypeAlias: TypeAlias = int | None  # snapshot: unused-private-type-alias
  | ^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
# error: [unused-private-type-alias] "Private TypeAlias `_T` is never used"
_T: typing.TypeAlias = str
_UsedPrivateTypeAlias: TypeAlias = int | None

def func(arg: _UsedPrivateTypeAlias) -> _UsedPrivateTypeAlias: ...

if sys.version_info > (3, 9):
    _PrivateTypeAlias: TypeAlias = str | None
else:
    _PrivateTypeAlias: TypeAlias = float | None

def func2(arg: _PrivateTypeAlias) -> None: ...
```

## PEP 695 aliases

Unused generic and non-generic `type` statements are reported; used aliases are accepted.

```pyi
type _UnusedPEP695 = int  # snapshot: unused-private-type-alias
```

```snapshot
error[PYI047]: Private TypeAlias `_UnusedPEP695` is never used
 --> src/mdtest_snippet.pyi:1:6
  |
1 | type _UnusedPEP695 = int  # snapshot: unused-private-type-alias
  |      ^^^^^^^^^^^^^
```

```pyi
type _UnusedGeneric695[T] = list[T]  # snapshot: unused-private-type-alias
type _UsedPEP695 = str
type _UsedGeneric695[T] = tuple[T, ...]

def func4(arg: _UsedPEP695) -> None: ...
def func5(arg: _UsedGeneric695[bytes]) -> None: ...
```

```snapshot
error[PYI047]: Private TypeAlias `_UnusedGeneric695` is never used
 --> src/mdtest_snippet.pyi:2:6
  |
2 | type _UnusedGeneric695[T] = list[T]  # snapshot: unused-private-type-alias
  |      ^^^^^^^^^^^^^^^^^
```
