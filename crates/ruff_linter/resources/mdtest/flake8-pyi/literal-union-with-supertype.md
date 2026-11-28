# `literal-union-with-supertype` (`PYI051`)

```toml
target-version = "py315"
lint.select = ["PYI051"]
```

## Literal members and their supertypes

A literal member is redundant when its supertype already appears in the union. This applies to
pipe unions and `typing.Union`, including nested unions.

```pyi
import typing
from typing import Literal, TypeAlias, Union

A: str | Literal["foo"]  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["foo"]` is redundant in a union with `str`
 --> src/mdtest_snippet.pyi:4:18
  |
4 | A: str | Literal["foo"]  # snapshot: literal-union-with-supertype
  |                  ^^^^^
```

```pyi
# snapshot: literal-union-with-supertype
# error: 45 [literal-union-with-supertype] "redundant in a union with `bytes`"
B: TypeAlias = typing.Union[Literal[b"bar", b"foo"], bytes, str]
```

```snapshot
error[PYI051]: `Literal[b"bar"]` is redundant in a union with `bytes`
 --> src/mdtest_snippet.pyi:7:37
  |
7 | B: TypeAlias = typing.Union[Literal[b"bar", b"foo"], bytes, str]
  |                                     ^^^^^^
```

```pyi
# error: 37 [literal-union-with-supertype] "redundant in a union with `int`"
# snapshot: literal-union-with-supertype
C: TypeAlias = typing.Union[Literal[5], int, typing.Union[Literal["foo"], str]]
```

```snapshot
error[PYI051]: `Literal["foo"]` is redundant in a union with `str`
  --> src/mdtest_snippet.pyi:10:67
   |
10 | C: TypeAlias = typing.Union[Literal[5], int, typing.Union[Literal["foo"], str]]
   |                                                                   ^^^^^
```

```pyi
# error: 37 [literal-union-with-supertype] "redundant in a union with `bytes`"
# error: 51 [literal-union-with-supertype] "redundant in a union with `int`"
D: TypeAlias = typing.Union[Literal[b"str_bytes", 42], bytes, int]
```

<!-- fmt:off -->

```pyi
# snapshot: literal-union-with-supertype
E: TypeAlias = typing.Union[typing.Union[typing.Union[typing.Union[Literal["foo"], str]]]]
# error: 81 [literal-union-with-supertype] "redundant in a union with `str`"
F: TypeAlias = typing.Union[str, typing.Union[typing.Union[typing.Union[Literal["foo"], int]]]]
# error: 69 [literal-union-with-supertype] "redundant in a union with `str`"
G: typing.Union[str, typing.Union[typing.Union[typing.Union[Literal["foo"], int]]]]
```

```snapshot
error[PYI051]: `Literal["foo"]` is redundant in a union with `str`
  --> src/mdtest_snippet.pyi:15:76
   |
15 | E: TypeAlias = typing.Union[typing.Union[typing.Union[typing.Union[Literal["foo"], str]]]]
   |                                                                            ^^^^^
```

<!-- fmt:on -->

Complex and floating-point literals are compared with their own supertypes in parameter annotations.

<!-- fmt:off -->

```pyi
# snapshot: literal-union-with-supertype
# error: 53 [literal-union-with-supertype] "redundant in a union with `float`"
def func(x: complex | Literal[1J], y: Union[Literal[3.14], float]): ...
```

<!-- fmt:on -->

```snapshot
error[PYI051]: `Literal[1J]` is redundant in a union with `complex`
  --> src/mdtest_snippet.pyi:22:31
   |
22 | def func(x: complex | Literal[1J], y: Union[Literal[3.14], float]): ...
   |                               ^^
```

Literal unions without a matching supertype are accepted.

```pyi
A: Literal["foo"]
B: TypeAlias = Literal[b"bar", b"foo"]
C: TypeAlias = typing.Union[Literal[5], Literal["foo"]]
D: TypeAlias = Literal[b"str_bytes", 42]

def func(x: Literal[1j], y: Literal[3.14]): ...
```

## Redundant literal members

```py
import typing
from typing import Literal, TypeAlias, Union

A: str | Literal["foo"]  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["foo"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:4:18
  |
4 | A: str | Literal["foo"]  # snapshot: literal-union-with-supertype
  |                  ^^^^^
```

```py
# error: [literal-union-with-supertype]
# error: [literal-union-with-supertype]
B: TypeAlias = typing.Union[Literal[b"bar", b"foo"], bytes, str]
# error: [literal-union-with-supertype]
# error: [literal-union-with-supertype]
C: TypeAlias = typing.Union[Literal[5], int, typing.Union[Literal["foo"], str]]
# error: [literal-union-with-supertype]
# error: [literal-union-with-supertype]
D: TypeAlias = typing.Union[Literal[b"str_bytes", 42], bytes, int]
E: TypeAlias = typing.Union[typing.Union[typing.Union[typing.Union[Literal["foo"], str]]]]  # error: [literal-union-with-supertype]
F: TypeAlias = typing.Union[str, typing.Union[typing.Union[typing.Union[Literal["foo"], int]]]]  # error: [literal-union-with-supertype]
G: typing.Union[str, typing.Union[typing.Union[typing.Union[Literal["foo"], int]]]]  # error: [literal-union-with-supertype]

# error: [literal-union-with-supertype]
# error: [literal-union-with-supertype]
def func(x: complex | Literal[1J], y: Union[Literal[3.14], float]): ...
```

## Non-redundant literal members

```py
import typing
from typing import Literal, TypeAlias

A: Literal["foo"]
B: TypeAlias = Literal[b"bar", b"foo"]
C: TypeAlias = typing.Union[Literal[5], Literal["foo"]]
D: TypeAlias = Literal[b"str_bytes", 42]

def func(x: Literal[1J], y: Literal[3.14]): ...
```
