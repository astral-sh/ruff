# `t-suffixed-type-alias` (`PYI043`)

```toml
target-version = "py315"
lint.select = ["PYI043"]
```

## Private aliases

A private alias ending in a lowercase letter followed by `T`, optionally with a digit, is reported
because that spelling suggests a type variable.

```pyi
import typing
from collections.abc import Mapping
from typing import Annotated, TypeAlias, Union, Literal

_PrivateAliasT: TypeAlias = str | int  # snapshot: t-suffixed-type-alias
```

```snapshot
error[PYI043]: Private type alias `_PrivateAliasT` should not be suffixed with `T` (the `T` suffix implies that an object is a `TypeVar`)
 --> src/mdtest_snippet.pyi:5:1
  |
5 | _PrivateAliasT: TypeAlias = str | int  # snapshot: t-suffixed-type-alias
  | ^^^^^^^^^^^^^^
```

```pyi
# error: [t-suffixed-type-alias] "Private type alias `_PrivateAliasT2` should not be suffixed with `T`"
_PrivateAliasT2: TypeAlias = typing.Any
```

<!-- fmt:off -->

```pyi
# snapshot: t-suffixed-type-alias
_PrivateAliasT3: TypeAlias = Literal[
    "not", "a", "chance"
]
```

<!-- fmt:on -->

```snapshot
error[PYI043]: Private type alias `_PrivateAliasT3` should not be suffixed with `T` (the `T` suffix implies that an object is a `TypeVar`)
 --> src/mdtest_snippet.pyi:9:1
  |
9 | _PrivateAliasT3: TypeAlias = Literal[
  | ^^^^^^^^^^^^^^^
```

Public aliases and private aliases without that suffix are accepted, including the `_` edge case.

```pyi
just_literals_pipe_union: TypeAlias = Literal[True] | Literal["idk"]
PublicAliasT: TypeAlias = str | int
PublicAliasT2: TypeAlias = Union[str, bytes]
_ABCDEFGHIJKLMNOPQRST: TypeAlias = typing.Any
_PrivateAliasS: TypeAlias = Literal["I", "guess", "this", "is", "okay"]
_PrivateAliasS2: TypeAlias = Annotated[str, "also okay"]
_: TypeAlias = str | int
```

## PEP 695 aliases

```pyi
type _FooT = str | int  # snapshot: t-suffixed-type-alias
type Foo = str | int
```

```snapshot
error[PYI043]: Private type alias `_FooT` should not be suffixed with `T` (the `T` suffix implies that an object is a `TypeVar`)
 --> src/mdtest_snippet.pyi:1:6
  |
1 | type _FooT = str | int  # snapshot: t-suffixed-type-alias
  |      ^^^^^
```

## Private aliases in Python source

For private annotated and PEP 695 aliases, Ruff reports a lowercase letter followed by a `T`
suffix, optionally followed by a digit. Other alias names and a standalone underscore are accepted.

```py
import typing
from collections.abc import Mapping
from typing import (
    Annotated,
    TypeAlias,
    Union,
    Literal,
)

# snapshot: t-suffixed-type-alias
_PrivateAliasT: TypeAlias = str | int  # PYI043, since this ends in a T
# error: 1 [t-suffixed-type-alias] "Private type alias `_PrivateAliasT2` should not be suffixed with `T` (the `T` suffix implies that an object is a `TypeVar`)"
_PrivateAliasT2: TypeAlias = typing.Any  # PYI043, digit after T suffix
# error: 1 [t-suffixed-type-alias] "Private type alias `_PrivateAliasT3` should not be suffixed with `T` (the `T` suffix implies that an object is a `TypeVar`)"
_PrivateAliasT3: TypeAlias = Literal[
    "not", "a", "chance"
]  # PYI043, digit after T suffix
just_literals_pipe_union: TypeAlias = Literal[True] | Literal["idk"]
PublicAliasT: TypeAlias = str | int
PublicAliasT2: TypeAlias = Union[str, bytes]
_ABCDEFGHIJKLMNOPQRST: TypeAlias = typing.Any
_PrivateAliasS: TypeAlias = Literal["I", "guess", "this", "is", "okay"]
_PrivateAliasS2: TypeAlias = Annotated[str, "also okay"]

# check that this edge case doesn't crash
_: TypeAlias = str | int

# PEP 695
# snapshot: t-suffixed-type-alias
type _FooT = str | int
type Foo = str | int
```

```snapshot
error[PYI043]: Private type alias `_PrivateAliasT` should not be suffixed with `T` (the `T` suffix implies that an object is a `TypeVar`)
  --> src/mdtest_snippet.py:11:1
   |
11 | _PrivateAliasT: TypeAlias = str | int  # PYI043, since this ends in a T
   | ^^^^^^^^^^^^^^


error[PYI043]: Private type alias `_FooT` should not be suffixed with `T` (the `T` suffix implies that an object is a `TypeVar`)
  --> src/mdtest_snippet.py:30:6
   |
30 | type _FooT = str | int
   |      ^^^^^
```
