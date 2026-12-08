# `non-pep604-annotation-union` (`UP007`)

```toml
target-version = "py315"
lint.select = ["UP007"]
```

## Union annotations

A `typing.Union` annotation can use `|` syntax. Nested unions, qualified names, and tuple arguments retain the corresponding grouping.

```py
import typing
from typing import Union


# snapshot: non-pep604-annotation-union
# snapshot: non-pep604-annotation-union
def f(x: Union[str, int, Union[float, bytes]]) -> None: ...


# snapshot: non-pep604-annotation-union
def f(x: typing.Union[str, int]) -> None: ...


# snapshot: non-pep604-annotation-union
def f(x: typing.Union[(str, int)]) -> None: ...


# snapshot: non-pep604-annotation-union
def f(x: typing.Union[(str, int), float]) -> None: ...


# snapshot: non-pep604-annotation-union
def f(x: typing.Union[(int,)]) -> None: ...


# snapshot: non-pep604-annotation-union
def f(x: typing.Union[()]) -> None: ...
```

```snapshot
error[UP007]: Use `X | Y` for type annotations
 --> src/mdtest_snippet.py:7:10
  |
7 | def f(x: Union[str, int, Union[float, bytes]]) -> None: ...
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
  |
6 | # snapshot: non-pep604-annotation-union
  - def f(x: Union[str, int, Union[float, bytes]]) -> None: ...
7 + def f(x: str | int | Union[float, bytes]) -> None: ...
8 |
  |


error[UP007]: Use `X | Y` for type annotations
 --> src/mdtest_snippet.py:7:26
  |
7 | def f(x: Union[str, int, Union[float, bytes]]) -> None: ...
  |                          ^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
  |
6 | # snapshot: non-pep604-annotation-union
  - def f(x: Union[str, int, Union[float, bytes]]) -> None: ...
7 + def f(x: Union[str, int, float | bytes]) -> None: ...
8 |
  |


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:11:10
   |
11 | def f(x: typing.Union[str, int]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
10 | # snapshot: non-pep604-annotation-union
   - def f(x: typing.Union[str, int]) -> None: ...
11 + def f(x: str | int) -> None: ...
12 |
   |


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:15:10
   |
15 | def f(x: typing.Union[(str, int)]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
14 | # snapshot: non-pep604-annotation-union
   - def f(x: typing.Union[(str, int)]) -> None: ...
15 + def f(x: str | int) -> None: ...
16 |
   |


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:19:10
   |
19 | def f(x: typing.Union[(str, int), float]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
18 | # snapshot: non-pep604-annotation-union
   - def f(x: typing.Union[(str, int), float]) -> None: ...
19 + def f(x: str | int | float) -> None: ...
20 |
   |


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:23:10
   |
23 | def f(x: typing.Union[(int,)]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
22 | # snapshot: non-pep604-annotation-union
   - def f(x: typing.Union[(int,)]) -> None: ...
23 + def f(x: int) -> None: ...
24 |
   |


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:27:10
   |
27 | def f(x: typing.Union[()]) -> None: ...
   |          ^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
26 | # snapshot: non-pep604-annotation-union
   - def f(x: typing.Union[()]) -> None: ...
27 + def f(x: ()) -> None: ...
28 | # snapshot: non-pep604-annotation-union
   |
```

Quoted annotations and annotations with quoted members can use `|` syntax. Ruff also reports the runtime expression `Union[str, int]`, but leaves a runtime union with quoted members unchanged.

```py
# snapshot: non-pep604-annotation-union
# snapshot: non-pep604-annotation-union
def f(x: "Union[str, int, Union[float, bytes]]") -> None: ...


# snapshot: non-pep604-annotation-union
def f(x: "typing.Union[str, int]") -> None: ...


# snapshot: non-pep604-annotation-union
def f(x: Union["str", int]) -> None: ...


# snapshot: non-pep604-annotation-union
def f(x: Union[("str", "int"), float]) -> None: ...


def f() -> None:
    # snapshot: non-pep604-annotation-union
    x = Union[str, int]
    x = Union["str", "int"]
    # snapshot: non-pep604-annotation-union
    x: Union[str, int]
    # snapshot: non-pep604-annotation-union
    x: Union["str", "int"]
```

```snapshot
error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:30:11
   |
30 | def f(x: "Union[str, int, Union[float, bytes]]") -> None: ...
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
29 | # snapshot: non-pep604-annotation-union
   - def f(x: "Union[str, int, Union[float, bytes]]") -> None: ...
30 + def f(x: "str | int | Union[float, bytes]") -> None: ...
31 |
   |


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:30:27
   |
30 | def f(x: "Union[str, int, Union[float, bytes]]") -> None: ...
   |                           ^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
29 | # snapshot: non-pep604-annotation-union
   - def f(x: "Union[str, int, Union[float, bytes]]") -> None: ...
30 + def f(x: "Union[str, int, float | bytes]") -> None: ...
31 |
   |


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:34:11
   |
34 | def f(x: "typing.Union[str, int]") -> None: ...
   |           ^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
33 | # snapshot: non-pep604-annotation-union
   - def f(x: "typing.Union[str, int]") -> None: ...
34 + def f(x: "str | int") -> None: ...
35 |
   |


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:38:10
   |
38 | def f(x: Union["str", int]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
37 | # snapshot: non-pep604-annotation-union
   - def f(x: Union["str", int]) -> None: ...
38 + def f(x: "str" | int) -> None: ...
39 |
   |


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:42:10
   |
42 | def f(x: Union[("str", "int"), float]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
41 | # snapshot: non-pep604-annotation-union
   - def f(x: Union[("str", "int"), float]) -> None: ...
42 + def f(x: "str" | "int" | float) -> None: ...
43 |
   |


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:47:9
   |
47 |     x = Union[str, int]
   |         ^^^^^^^^^^^^^^^
help: Convert to `X | Y`


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:50:8
   |
50 |     x: Union[str, int]
   |        ^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
49 |     # snapshot: non-pep604-annotation-union
   -     x: Union[str, int]
50 +     x: str | int
51 |     # snapshot: non-pep604-annotation-union
   |


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:52:8
   |
52 |     x: Union["str", "int"]
   |        ^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
51 |     # snapshot: non-pep604-annotation-union
   -     x: Union["str", "int"]
52 +     x: "str" | "int"
53 | # snapshot: non-pep604-annotation-union
   |
```

Slices, named expressions, and lambdas retain parentheses where the replacement requires them.

```py
# snapshot: non-pep604-annotation-union
def f(x: Union[int:float]) -> None: ...


# snapshot: non-pep604-annotation-union
def f(x: Union[str, int:float]) -> None: ...


# snapshot: non-pep604-annotation-union
def f(x: Union[x := int]) -> None: ...


# snapshot: non-pep604-annotation-union
def f(x: Union[str, x := int]) -> None: ...


# snapshot: non-pep604-annotation-union
def f(x: Union[lambda: int]) -> None: ...


# snapshot: non-pep604-annotation-union
def f(x: Union[str, lambda: int]) -> None: ...
```

```snapshot
error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:54:10
   |
54 | def f(x: Union[int:float]) -> None: ...
   |          ^^^^^^^^^^^^^^^^
help: Convert to `X | Y`


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:58:10
   |
58 | def f(x: Union[str, int:float]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:62:10
   |
62 | def f(x: Union[x := int]) -> None: ...
   |          ^^^^^^^^^^^^^^^
help: Convert to `X | Y`


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:66:10
   |
66 | def f(x: Union[str, x := int]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:70:10
   |
70 | def f(x: Union[lambda: int]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:74:10
   |
74 | def f(x: Union[str, lambda: int]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
```

Unpacked members and unions nested inside larger forward references are handled in context.

```py
class Collection(Protocol[*_B0]):
    def __iter__(self) -> Iterator[Union[*_B0]]: ...


# snapshot: non-pep604-annotation-union
def f(x: Union[int, str, bytes]) -> None: ...


class AClass: ...


# snapshot: non-pep604-annotation-union
def myfunc(param: "tuple[Union[int, 'AClass', None], str]"):
    print(param)
```

```snapshot
error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:80:10
   |
80 | def f(x: Union[int, str, bytes]) -> None: ...
   |          ^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
79 | # snapshot: non-pep604-annotation-union
   - def f(x: Union[int, str, bytes]) -> None: ...
80 + def f(x: int | str | bytes) -> None: ...
81 |
   |


error[UP007]: Use `X | Y` for type annotations
  --> src/mdtest_snippet.py:87:26
   |
87 | def myfunc(param: "tuple[Union[int, 'AClass', None], str]"):
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Convert to `X | Y`
   |
86 | # snapshot: non-pep604-annotation-union
   - def myfunc(param: "tuple[Union[int, 'AClass', None], str]"):
87 + def myfunc(param: "tuple[int | 'AClass' | None, str]"):
88 |     print(param)
   |
```

`NamedTuple` is not an ordinary runtime type and is left unchanged, whether imported from `typing` or `typing_extensions`, qualified, or stringified.

```py
from typing import NamedTuple, Union

import typing_extensions
from typing_extensions import (
    NamedTuple as NamedTupleTE,
    Union as UnionTE,
)

a_plain_1: Union[NamedTuple, int] = None
a_plain_2: Union[int, NamedTuple] = None
a_plain_3: Union[NamedTuple, None] = None
a_plain_4: Union[None, NamedTuple] = None
a_plain_te_1: UnionTE[NamedTupleTE, int] = None
a_plain_te_2: UnionTE[int, NamedTupleTE] = None
a_plain_te_3: UnionTE[NamedTupleTE, None] = None
a_plain_te_4: UnionTE[None, NamedTupleTE] = None
a_plain_typing_1: UnionTE[typing.NamedTuple, int] = None
a_plain_typing_2: UnionTE[int, typing.NamedTuple] = None
a_plain_typing_3: UnionTE[typing.NamedTuple, None] = None
a_plain_typing_4: UnionTE[None, typing.NamedTuple] = None
a_string_1: "Union[NamedTuple, int]" = None
a_string_2: "Union[int, NamedTuple]" = None
a_string_3: "Union[NamedTuple, None]" = None
a_string_4: "Union[None, NamedTuple]" = None
a_string_te_1: "UnionTE[NamedTupleTE, int]" = None
a_string_te_2: "UnionTE[int, NamedTupleTE]" = None
a_string_te_3: "UnionTE[NamedTupleTE, None]" = None
a_string_te_4: "UnionTE[None, NamedTupleTE]" = None
a_string_typing_1: "typing.Union[typing.NamedTuple, int]" = None
a_string_typing_2: "typing.Union[int, typing.NamedTuple]" = None
a_string_typing_3: "typing.Union[typing.NamedTuple, None]" = None
a_string_typing_4: "typing.Union[None, typing.NamedTuple]" = None

b_plain_1: Union[NamedTuple] = None
b_plain_2: Union[NamedTuple, None] = None
b_plain_te_1: UnionTE[NamedTupleTE] = None
b_plain_te_2: UnionTE[NamedTupleTE, None] = None
b_plain_typing_1: UnionTE[typing.NamedTuple] = None
b_plain_typing_2: UnionTE[typing.NamedTuple, None] = None
b_string_1: "Union[NamedTuple]" = None
b_string_2: "Union[NamedTuple, None]" = None
b_string_te_1: "UnionTE[NamedTupleTE]" = None
b_string_te_2: "UnionTE[NamedTupleTE, None]" = None
b_string_typing_1: "typing.Union[typing.NamedTuple]" = None
b_string_typing_2: "typing.Union[typing.NamedTuple, None]" = None
```

For a multiline union with one argument, the fix wraps the replacement in parentheses.

```py
from __future__ import annotations

if TYPE_CHECKING:
    from typing import Literal, TypeAlias

    # snapshot: non-pep604-annotation-union
    LongLiterals: TypeAlias = Union[
        Literal["LongLiteralNumberOne"]
        | Literal["LongLiteralNumberTwo"]
        | Literal["LongLiteralNumberThree"]
    ]
```

```snapshot
error[UP007]: Use `X | Y` for type annotations
   --> src/mdtest_snippet.py:140:31
    |
140 |       LongLiterals: TypeAlias = Union[
    |  _______________________________^
141 | |         Literal["LongLiteralNumberOne"]
142 | |         | Literal["LongLiteralNumberTwo"]
143 | |         | Literal["LongLiteralNumberThree"]
144 | |     ]
    | |_____^
help: Convert to `X | Y`
    |
139 |     # snapshot: non-pep604-annotation-union
    -     LongLiterals: TypeAlias = Union[
    -         Literal["LongLiteralNumberOne"]
140 +     LongLiterals: TypeAlias = (Literal["LongLiteralNumberOne"]
141 |         | Literal["LongLiteralNumberTwo"]
    -         | Literal["LongLiteralNumberThree"]
    -     ]
142 +         | Literal["LongLiteralNumberThree"])
    |
```

## Optional annotations

`UP007` does not report `typing.Optional` annotations. These examples include the redirected
`U007` code and the current `UP007` code in suppression comments, but neither comment suppresses
an emitted `UP007` diagnostic.

```py
from typing import Optional


def f(x: Optional[str]) -> None:  # noqa: U007
    ...


def f(x: Optional[str]) -> None:  # noqa: UP007
    ...
```
