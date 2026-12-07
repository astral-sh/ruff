# `snake-case-type-alias` (`PYI042`)

```toml
target-version = "py315"
lint.select = ["PYI042"]
```

## Annotated aliases

Ruff reports alias names that start with a lowercase letter after an optional leading underscore.
Names beginning with an uppercase letter are accepted, even if they contain an underscore.

```pyi
import typing
from collections.abc import Mapping
from typing import Annotated, TypeAlias, Union, Literal
```

<!-- fmt:off -->

```pyi
# snapshot: snake-case-type-alias
just_literals_pipe_union: TypeAlias = (
    Literal[True] | Literal["idk"]
)
```

<!-- fmt:on -->

```snapshot
error[PYI042]: Type alias `just_literals_pipe_union` should be CamelCase
 --> src/mdtest_snippet.pyi:5:1
  |
5 | just_literals_pipe_union: TypeAlias = (
  | ^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
PublicAliasT: TypeAlias = str | int
PublicAliasT2: TypeAlias = Union[str, bytes]
_ABCDEFGHIJKLMNOPQRST: TypeAlias = typing.Any
_PrivateAliasS: TypeAlias = Literal["I", "guess", "this", "is", "okay"]
_PrivateAliasS2: TypeAlias = Annotated[str, "also okay"]

# error: [snake-case-type-alias] "Type alias `snake_case_alias1` should be CamelCase"
snake_case_alias1: TypeAlias = str | int
# error: [snake-case-type-alias] "Type alias `_snake_case_alias2` should be CamelCase"
_snake_case_alias2: TypeAlias = Literal["whatever"]
Snake_case_alias: TypeAlias = int | float
_: TypeAlias = str | int
```

## PEP 695 aliases

The naming convention applies to `type` statements too.

```pyi
type foo_bar = int | str  # snapshot: snake-case-type-alias
type FooBar = int | str
```

```snapshot
error[PYI042]: Type alias `foo_bar` should be CamelCase
 --> src/mdtest_snippet.pyi:1:6
  |
1 | type foo_bar = int | str  # snapshot: snake-case-type-alias
  |      ^^^^^^^
```
