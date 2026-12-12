# `dataclass-enum` (`RUF049`)

```toml
target-version = "py315"
lint.select = ["RUF049"]
```

## Dataclass-decorated enums

Ruff reports `@dataclass` on an enum class; a trailing comment is outside the highlighted decorator.

```py
from dataclasses import dataclass
from enum import Enum, Flag, IntEnum, IntFlag, StrEnum, ReprEnum

import attr
import attrs


# snapshot: dataclass-enum
@dataclass
class E(Enum): ...


# snapshot: dataclass-enum
@dataclass  # Foobar
class E(Flag): ...
```

```snapshot
error[RUF049]: An enum class should not be decorated with `@dataclass`
 --> src/mdtest_snippet.py:9:1
  |
9 | @dataclass
  | ^^^^^^^^^^
help: Remove either `@dataclass` or `Enum`


error[RUF049]: An enum class should not be decorated with `@dataclass`
  --> src/mdtest_snippet.py:14:1
   |
14 | @dataclass  # Foobar
   | ^^^^^^^^^^
help: Remove either `@dataclass` or `Enum`
```

Calling the decorator is reported as well, with or without a trailing comment.

```py
# snapshot: dataclass-enum
@dataclass()
class E(IntEnum): ...


# snapshot: dataclass-enum
@dataclass()  # Foobar
class E(IntFlag): ...
```

```snapshot
error[RUF049]: An enum class should not be decorated with `@dataclass`
  --> src/mdtest_snippet.py:17:1
   |
17 | @dataclass()
   | ^^^^^^^^^^^^
help: Remove either `@dataclass` or `Enum`


error[RUF049]: An enum class should not be decorated with `@dataclass`
  --> src/mdtest_snippet.py:22:1
   |
22 | @dataclass()  # Foobar
   | ^^^^^^^^^^^^
help: Remove either `@dataclass` or `Enum`
```

A multiline decorator is highlighted in full, excluding comments after its closing parenthesis.

<!-- fmt:off -->

```py

# snapshot: dataclass-enum
@dataclass(
    frozen=True
)
class E(StrEnum): ...


# snapshot: dataclass-enum
@dataclass(  # Foobar
    frozen=True
)
class E(ReprEnum): ...


# snapshot: dataclass-enum
@dataclass(
    frozen=True
)  # Foobar
class E(Enum): ...


```

```snapshot
error[RUF049]: An enum class should not be decorated with `@dataclass`
  --> src/mdtest_snippet.py:26:1
   |
26 | / @dataclass(
27 | |     frozen=True
28 | | )
   | |_^
help: Remove either `@dataclass` or `Enum`


error[RUF049]: An enum class should not be decorated with `@dataclass`
  --> src/mdtest_snippet.py:33:1
   |
33 | / @dataclass(  # Foobar
34 | |     frozen=True
35 | | )
   | |_^
help: Remove either `@dataclass` or `Enum`


error[RUF049]: An enum class should not be decorated with `@dataclass`
  --> src/mdtest_snippet.py:40:1
   |
40 | / @dataclass(
41 | |     frozen=True
42 | | )  # Foobar
   | |_^
help: Remove either `@dataclass` or `Enum`
```

<!-- fmt:on -->

The `attrs` and `attr` decorators in these examples are accepted.

```py
@attrs.define
class E(Enum): ...


@attrs.frozen
class E(Enum): ...


@attrs.mutable
class E(Enum): ...


@attr.s
class E(Enum): ...
```
