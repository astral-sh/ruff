# `non-pep695-type-alias` (`UP040`)

## `TypeVar` defaults before Python 3.13

`typing_extensions` backports the `default` argument to Python 3.12 and earlier, but the PEP-695
syntax enforced by the rule is only available on 3.13 and later, so we have to avoid a diagnostic in
both of these cases.

```toml
target-version = "py312"

[lint]
preview = true
select = ["non-pep695-type-alias"]
```

### `TypeAlias`

```py
from typing import TypeAlias
from typing_extensions import TypeVar

T = TypeVar("T", default=int)
Alias: TypeAlias = list[T]
```

### `TypeAliasType`

```py
from typing_extensions import TypeAliasType, TypeVar

T = TypeVar("T", default=int)
Alias = TypeAliasType("Alias", list[T], type_params=(T,))
```

## Stub aliases in stable and preview

```toml
target-version = "py315"
lint.select = ["UP040"]
```

Aliases using either spelling of `TypeAlias` can use the `type` statement. The fix remains unsafe in stub files.

```pyi
import typing
from typing import TypeAlias

# snapshot: non-pep695-type-alias
x: typing.TypeAlias = int
# snapshot: non-pep695-type-alias
x: TypeAlias = int
```

```snapshot
error[UP040]: Type alias `x` uses `TypeAlias` annotation instead of the `type` keyword
 --> src/mdtest_snippet.pyi:5:1
  |
5 | x: typing.TypeAlias = int
  | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use the `type` keyword
  |
4 | # snapshot: non-pep695-type-alias
  - x: typing.TypeAlias = int
5 + type x = int
6 | # snapshot: non-pep695-type-alias
  |
note: This is an unsafe fix and may change runtime behavior


error[UP040]: Type alias `x` uses `TypeAlias` annotation instead of the `type` keyword
 --> src/mdtest_snippet.pyi:7:1
  |
7 | x: TypeAlias = int
  | ^^^^^^^^^^^^^^^^^^
help: Use the `type` keyword
  |
6 | # snapshot: non-pep695-type-alias
  - x: TypeAlias = int
7 + type x = int
8 | # snapshot: non-pep695-type-alias
  |
note: This is an unsafe fix and may change runtime behavior
```

Comments inside the alias value are preserved.

```pyi
# snapshot: non-pep695-type-alias
x: TypeAlias = tuple[
    int,  # preserved
    float,
]
```

```snapshot
error[UP040]: Type alias `x` uses `TypeAlias` annotation instead of the `type` keyword
  --> src/mdtest_snippet.pyi:9:1
   |
 9 | / x: TypeAlias = tuple[
10 | |     int,  # preserved
11 | |     float,
12 | | ]
   | |_^
help: Use the `type` keyword
   |
8  | # snapshot: non-pep695-type-alias
   - x: TypeAlias = tuple[
9  + type x = tuple[
10 |     int,  # preserved
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```pyi
# snapshot: non-pep695-type-alias
T: TypeAlias = ( # comment0
    # comment1
    int  # comment2
    # comment3
    | # comment4
    # comment5
    str  # comment6
    # comment7
) # comment8
```

```snapshot
error[UP040]: Type alias `T` uses `TypeAlias` annotation instead of the `type` keyword
  --> src/mdtest_snippet.pyi:14:1
   |
14 | / T: TypeAlias = ( # comment0
15 | |     # comment1
16 | |     int  # comment2
17 | |     # comment3
18 | |     | # comment4
19 | |     # comment5
20 | |     str  # comment6
21 | |     # comment7
22 | | ) # comment8
   | |_^
help: Use the `type` keyword
   |
13 | # snapshot: non-pep695-type-alias
   - T: TypeAlias = ( # comment0
14 + type T = ( # comment0
15 |     # comment1
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
