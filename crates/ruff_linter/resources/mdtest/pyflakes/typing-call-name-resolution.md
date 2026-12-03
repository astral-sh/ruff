# Type arguments and typing calls (`F821`)

```toml
target-version = "py315"
lint.select = ["F"]
```

## Literal and Annotated arguments

Strings in `Literal` and `Annotated` metadata are values, while the actual type arguments are
resolved as types.

### Literal string value

```py
from typing import Literal


def f(x: Literal["some string"]) -> None:
    return None
```

### Typing extensions Literal value

```py
from typing_extensions import Literal


def f(x: Literal["some string"]) -> None:
    return None
```

### Multiple Literal string values

```py
from typing import Literal


def f(x: Literal["some string", "foo bar"]) -> None:
    return None
```

### Annotated metadata string

```py
from typing import Annotated


def f(x: Annotated[int, "> 0"]) -> None:
    return None
```

### Undefined Annotated type

```py
from typing import Annotated


# snapshot: undefined-name
def f(x: Annotated["integer", 1]) -> None:
    return None
```

```snapshot
error[F821]: Undefined name `integer`
 --> src/mdtest_snippet.py:5:21
  |
5 | def f(x: Annotated["integer", 1]) -> None:
  |                     ^^^^^^^
```

### Undefined union member

```py
from typing import Annotated, Union


# error: 41 [undefined-name] "Undefined name `integer`"
def f(x: Union[Annotated["int", ">0"], "integer"]) -> None:
    return None
```

### Annotated arguments from a computed tuple

```py
from typing import Annotated


def type_annotations_from_tuple():
    annos = (str, "foo", "bar")
    return Annotated[annos]


def type_annotations_from_filtered_tuple():
    annos = (str, None, "foo", None, "bar")
    return Annotated[tuple([a for a in annos if a is not None])]
```

## Casts, type variables, and named types

Typing calls resolve type arguments and forward references. String names passed to `TypeVar`,
`NamedTuple`, or `NewType`, and runtime string values passed to `cast`, are not types.

### Quoted cast type

```py
from typing import cast, Optional

maybe_int = cast("Optional[int]", 42)
```

### String value passed to cast

```py
from typing import cast

a_string = cast(str, "Optional[int]")
```

### Aliased cast and type

```py
from typing import cast as tsac, Optional as Maybe

maybe_int = tsac("Maybe[int]", 42)
```

### Quoted TypeVar constraints

```py
from typing import TypeVar, Optional

T = TypeVar("T", "str", "Optional[int]", bytes)
```

### Quoted TypeVar bounds and defaults

```py
from typing import TypeVar, Optional, List

T = TypeVar("T", bound="Optional[int]")
S = TypeVar("S", int, bound="List[int]")
```

### Defined TypedDict and NamedTuple types

```py
from typing import TypedDict, List, NamedTuple

List[TypedDict("x", {})]
List[TypedDict("x", x=int)]
List[NamedTuple("a", a=int)]
List[NamedTuple("a", [("a", int)])]

# Keyword arguments no longer define fields on Python 3.13+.
List[TypedDict("x", x="Y")]
```

### Undefined nested forward types

```py
from typing import TypedDict, List, NamedTuple, TypeVar

# snapshot: undefined-name
List[TypedDict("x", {"x": "Y"})]
# snapshot: undefined-name
List[NamedTuple("a", [("a", "Y")])]
# snapshot: undefined-name
List[NamedTuple("a", a="Y")]
# snapshot: undefined-name
List[TypedDict("x", {"x": List["a"]})]
# snapshot: undefined-name
List[TypeVar("A", bound="C")]
# snapshot: undefined-name
List[TypeVar("A", List["C"])]
```

```snapshot
error[F821]: Undefined name `Y`
 --> src/mdtest_snippet.py:4:28
  |
4 | List[TypedDict("x", {"x": "Y"})]
  |                            ^


error[F821]: Undefined name `Y`
 --> src/mdtest_snippet.py:6:30
  |
6 | List[NamedTuple("a", [("a", "Y")])]
  |                              ^


error[F821]: Undefined name `Y`
 --> src/mdtest_snippet.py:8:25
  |
8 | List[NamedTuple("a", a="Y")]
  |                         ^


error[F821]: Undefined name `a`
  --> src/mdtest_snippet.py:10:33
   |
10 | List[TypedDict("x", {"x": List["a"]})]
   |                                 ^


error[F821]: Undefined name `C`
  --> src/mdtest_snippet.py:12:26
   |
12 | List[TypeVar("A", bound="C")]
   |                          ^


error[F821]: Undefined name `C`
  --> src/mdtest_snippet.py:14:25
   |
14 | List[TypeVar("A", List["C"])]
   |                         ^
```

### Defined nested forward types

```py
from typing import NamedTuple, TypeVar, cast
from t import A, B, C, D, E

NamedTuple("A", [("a", A["C"])])
TypeVar("A", bound=A["B"])
TypeVar("A", A["D"])
cast(A["E"], [])
```

### Dynamic NewType name

```py
from typing import NewType


def f():
    name = "x"
    NewType(name, int)
```

### Nested named types in class annotations

```py
from typing import TypedDict, NamedTuple


class X(TypedDict):
    y: TypedDict("z", {"zz": int})


class Y(NamedTuple):
    y: NamedTuple("v", [("vv", int)])
```
