# `unannotated-assignment-in-stub` (`PYI052`)

```toml
target-version = "py315"
lint.select = ["PYI052"]
```

## Assignment values

In a stub, assignments of simple values need an annotation. Existing annotations, type aliases,
and recognized type-parameter declarations are accepted.

```pyi
import builtins
import typing
from typing import TypeAlias, Final, NewType, TypeVar, TypeVarTuple, ParamSpec
```

```pyi
field1: int
field2: int = ...
field3 = ...  # type: int  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")
field4: int = 0
field41: int = 0xFFFFFFFF
field42: int = 1234567890
field43: int = -0xFFFFFFFF
field44: int = -1234567890
# snapshot: unannotated-assignment-in-stub
field5 = 0  # type: int  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")  # Y052 Need type annotation for "field5"
```

```snapshot
error[PYI052]: Need type annotation for `field5`
  --> src/mdtest_snippet.pyi:13:10
   |
13 | field5 = 0  # type: int  # Y033 Do not use type comments in stubs (e.g. use "x: int" instead of "x = ... # type: int")  # Y052 Need ty…
   |          ^
```

```pyi
# error: [unannotated-assignment-in-stub] "Need type annotation for `field6`"
field6 = 0  # Y052 Need type annotation for "field6"
# error: [unannotated-assignment-in-stub] "Need type annotation for `field7`"
field7 = b""  # Y052 Need type annotation for "field7"
# error: [unannotated-assignment-in-stub] "Need type annotation for `field71`"
field71 = "foo"  # Y052 Need type annotation for "field71"
field72: str = "foo"
# error: [unannotated-assignment-in-stub] "Need type annotation for `field8`"
field8 = False  # Y052 Need type annotation for "field8"
# snapshot: unannotated-assignment-in-stub
field81 = -1  # Y052 Need type annotation for "field81"
```

```snapshot
error[PYI052]: Need type annotation for `field81`
  --> src/mdtest_snippet.pyi:24:11
   |
24 | field81 = -1  # Y052 Need type annotation for "field81"
   |           ^^
```

```pyi
field82: float = -98.43
# error: [unannotated-assignment-in-stub] "Need type annotation for `field83`"
field83 = -42j  # Y052 Need type annotation for "field83"
# error: [unannotated-assignment-in-stub] "Need type annotation for `field84`"
field84 = 5 + 42j  # Y052 Need type annotation for "field84"
# snapshot: unannotated-assignment-in-stub
field85 = -5 - 42j  # Y052 Need type annotation for "field85"
```

```snapshot
error[PYI052]: Need type annotation for `field85`
  --> src/mdtest_snippet.pyi:31:11
   |
31 | field85 = -5 - 42j  # Y052 Need type annotation for "field85"
   |           ^^^^^^^^
```

```pyi
field9 = None  # Y026 Use typing_extensions.TypeAlias for type aliases, e.g. "field9: TypeAlias = None"
Field95: TypeAlias = None
Field96: TypeAlias = int | None
Field97: TypeAlias = None | typing.SupportsInt | builtins.str | float | bool
Field98 = NewType("MyInt", int)
Field99 = TypeVar("Field99")
Field100 = TypeVarTuple("Field100")
Field101 = ParamSpec("Field101")
```

```pyi
# snapshot: unannotated-assignment-in-stub
field19 = [1, 2, 3]  # Y052 Need type annotation for "field19"
```

```snapshot
error[PYI052]: Need type annotation for `field19`
  --> src/mdtest_snippet.pyi:41:11
   |
41 | field19 = [1, 2, 3]  # Y052 Need type annotation for "field19"
   |           ^^^^^^^^^
```

```pyi
field191: list[int] = [1, 2, 3]
# error: [unannotated-assignment-in-stub] "Need type annotation for `field20`"
field20 = (1, 2, 3)  # Y052 Need type annotation for "field20"
field201: tuple[int, ...] = (1, 2, 3)
# error: [unannotated-assignment-in-stub] "Need type annotation for `field21`"
field21 = {1, 2, 3}  # Y052 Need type annotation for "field21"
field211: set[int] = {1, 2, 3}
# snapshot: unannotated-assignment-in-stub
field212 = {"foo": "bar"}  # Y052 Need type annotation for "field212"
```

```snapshot
error[PYI052]: Need type annotation for `field212`
  --> src/mdtest_snippet.pyi:50:12
   |
50 | field212 = {"foo": "bar"}  # Y052 Need type annotation for "field212"
   |            ^^^^^^^^^^^^^^
```

```pyi
field213: dict[str, str] = {"foo": "bar"}
field22: Final = {"foo": 5}
```

Annotated complex expressions, inferred type aliases, and compound expressions do not trigger this
rule.

```pyi
field221: list[int] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
field223: list[int] = [*range(10)]
field224: list[int] = list(range(10))
field225: list[object] = [{}, 1, 2]
field226: tuple[str | tuple[str, ...], ...] = ("foo", ("foo", "bar"))
field227: dict[str, object] = {"foo": {"foo": "bar"}}
field228: dict[str, list[object]] = {"foo": []}
field229: dict[int, int] = {1: 2, **{3: 4}}
field23 = "foo" + "bar"
field24 = b"foo" + b"bar"
field25 = 5 * 5
```

Assignments inside a function and the special variables `__slots__`, `__match_args__`, and `__all__`
are accepted.

```pyi
def f():
    field26: list[int] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
```

```pyi
class Class1:
    __slots__ = (
        "_one",
        "_two",
        "_three",
        "_four",
        "_five",
        "_six",
        "_seven",
        "_eight",
        "_nine",
        "_ten",
        "_eleven",
    )

    __match_args__ = (
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
    )
```

```pyi
__all__ = ["Class1"]
```

```pyi
field26 = typing.Sequence[int]
field27 = list[str]
field28 = builtins.str
field29 = str
field30 = str | bytes | None
```

Enum members, including members of a subclass, do not require annotations. Ordinary class variables
still do.

```pyi
from enum import Enum

class Foo(Enum):
    FOO = 0
    BAR = 1

class Bar(Foo):
    BAZ = 2
    BOP = 3

class Bop:
    # snapshot: unannotated-assignment-in-stub
    WIZ = 4
```

```snapshot
error[PYI052]: Need type annotation for `WIZ`
   --> src/mdtest_snippet.pyi:112:11
    |
112 |     WIZ = 4
    |           ^
```
