# `literal-union-with-supertype` (`PYI051`)

```toml
target-version = "py315"
lint.select = ["PYI051"]
lint.preview = false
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
help: Remove redundant literal member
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
help: Remove redundant literal member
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
help: Remove redundant literal member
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
help: Remove redundant literal member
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
help: Remove redundant literal member
```

Literal unions without a matching supertype are accepted.

```pyi
A: Literal["foo"]
B: TypeAlias = Literal[b"bar", b"foo"]
C: TypeAlias = typing.Union[Literal[5], Literal["foo"]]
D: TypeAlias = Literal[b"str_bytes", 42]

def func(x: Literal[1j], y: Literal[3.14]): ...
```

## Preview fixes

```toml
target-version = "py310"

[lint]
preview = true
select = ["PYI051"]
```

### Literal members with a builtin supertype in the union

A `Literal` member is redundant when the union also contains the builtin type that the member is an instance of. `str` already admits every string, so `Literal["A"]` contributes nothing to `Literal["A", b"B"] | str`. The fix deletes only the redundant member and leaves the rest of the `Literal` alone.

```py
from typing import Literal

x: Literal["A", b"B"] | str  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:3:12
  |
3 | x: Literal["A", b"B"] | str  # snapshot: literal-union-with-supertype
  |            ^^^
help: Remove redundant literal member
  |
2 |
  - x: Literal["A", b"B"] | str  # snapshot: literal-union-with-supertype
3 + x: Literal[b"B"] | str  # snapshot: literal-union-with-supertype
4 | a: Literal[1, "A"] | int  # error: [literal-union-with-supertype]
  |
```

Each of the six builtin types a `Literal` member can have is recognized.

```py
a: Literal[1, "A"] | int  # error: [literal-union-with-supertype]
b: Literal["A", 1] | str  # error: [literal-union-with-supertype]
c: Literal[True, 1] | bool  # error: [literal-union-with-supertype]
d: Literal[3.14, 1] | float  # error: [literal-union-with-supertype]
e: Literal[b"A", 1] | bytes  # error: [literal-union-with-supertype]
f: Literal[1j, 1] | complex  # error: [literal-union-with-supertype]
```

### Literal members without a matching builtin

A member is only redundant with the builtin type it is an instance of. `bool` is a subclass of `int` at runtime, but `Literal[1]` is not a `bool`, and the typing spec's promotions from `int` to `float` to `complex` do not make `Literal[1]` redundant with `float` either.

```py
from typing import Literal

a: Literal[1] | bool
b: Literal[1] | float
c: Literal[1] | complex
d: Literal[3.14] | complex
e: Literal["A"] | bytes
```

`None` and `...` are not instances of any of those builtins.

```py
f: Literal[None, ...] | str
```

A `Literal` outside a union has nothing to be redundant with.

```py
from typing import TypeAlias

g: Literal["A"]
H: TypeAlias = Literal[b"A", 42]
```

A union of `Literal`s alone contains no builtin type.

```py
import typing

I: TypeAlias = typing.Union[Literal[5], Literal["foo"]]
```

### Unions where every literal member is redundant

`Literal[]` is a syntax error, so when the union makes every member of a `Literal` redundant, the whole `Literal` is deleted along with the `|` that joined it to the rest of the union. Each redundant member is still reported separately, and every one of those diagnostics carries that same deletion.

```py
from typing import Literal

# snapshot: literal-union-with-supertype
# snapshot: literal-union-with-supertype
x: str | Literal["A", "B"]
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:5:18
  |
5 | x: str | Literal["A", "B"]
  |                  ^^^
help: Remove redundant literal member
  |
4 | # snapshot: literal-union-with-supertype
  - x: str | Literal["A", "B"]
5 + x: str
  |


error[PYI051]: `Literal["B"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:5:23
  |
5 | x: str | Literal["A", "B"]
  |                       ^^^
help: Remove redundant literal member
  |
4 | # snapshot: literal-union-with-supertype
  - x: str | Literal["A", "B"]
5 + x: str
  |
```

### `typing.Union`

Inside `typing.Union[...]` the member is deleted along with one of the commas around it. The fix never rewrites the union itself, so a `typing.Union[...]` stays a `typing.Union[...]` rather than becoming `X | Y`. Deleting all but one member therefore leaves a single-element `typing.Union[X]` behind, which `non-pep604-annotation-union` can go on to simplify.

```py
import typing
from typing import Literal

x: typing.Union[Literal["A"], str]  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:4:25
  |
4 | x: typing.Union[Literal["A"], str]  # snapshot: literal-union-with-supertype
  |                         ^^^
help: Remove redundant literal member
  |
3 |
  - x: typing.Union[Literal["A"], str]  # snapshot: literal-union-with-supertype
4 + x: typing.Union[str]  # snapshot: literal-union-with-supertype
5 | from typing import TypeAlias, Union
  |
```

`Union` imported directly behaves identically.

```py
from typing import TypeAlias, Union

# error: [literal-union-with-supertype]
# error: [literal-union-with-supertype]
A: TypeAlias = Union[Literal[b"str_bytes", 42], bytes, int]
```

### Nested unions

A member is redundant with a builtin found anywhere in the union, however deeply the union is nested, and it is deleted from the union that directly contains it.

```py
import typing
from typing import Literal, TypeAlias

# error: [literal-union-with-supertype]
# error: [literal-union-with-supertype]
A: TypeAlias = typing.Union[Literal[5], int, typing.Union[Literal["foo"], str]]

C: str | (Literal["foo"] | int)  # error: [literal-union-with-supertype]
```

The builtin can sit in an outer union while the `Literal` is deleted from an inner one.

```py
B: TypeAlias = typing.Union[str, typing.Union[typing.Union[Literal["foo"], int]]]  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["foo"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:9:68
  |
9 | B: TypeAlias = typing.Union[str, typing.Union[typing.Union[Literal["foo"], int]]]  # snapshot: literal-union-with-supertype
  |                                                                    ^^^^^
help: Remove redundant literal member
  |
8 | C: str | (Literal["foo"] | int)  # error: [literal-union-with-supertype]
  - B: TypeAlias = typing.Union[str, typing.Union[typing.Union[Literal["foo"], int]]]  # snapshot: literal-union-with-supertype
9 + B: TypeAlias = typing.Union[str, typing.Union[typing.Union[int]]]  # snapshot: literal-union-with-supertype
  |
```

### Several `Literal` members in one union

Every redundant member across every `Literal` in the union gets its own diagnostic.

```py
from typing import Literal

# error: [literal-union-with-supertype]
# error: [literal-union-with-supertype]
# error: [literal-union-with-supertype]
# error: [literal-union-with-supertype]
x: Literal["A", "B", b"c"] | Literal["D", b"f"] | Literal["G"] | str
```

### Comments

A comment inside the deleted range is deleted with it, so the fix is marked unsafe whenever the deletion reaches a comment.

```py
from typing import Literal

x: (
    str
    # this member says nothing that `str` does not
    | Literal["A"]  # snapshot: literal-union-with-supertype
)
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:6:15
  |
6 |     | Literal["A"]  # snapshot: literal-union-with-supertype
  |               ^^^
help: Remove redundant literal member
  |
3 | x: (
  -     str
  -     # this member says nothing that `str` does not
  -     | Literal["A"]  # snapshot: literal-union-with-supertype
4 +     str  # snapshot: literal-union-with-supertype
5 | )
  |
note: This is an unsafe fix and may change runtime behavior
```

A comment outside the deleted range keeps its meaning, so the fix stays safe.

```py
y: Literal[  # one of
    # snapshot: literal-union-with-supertype
    "A",
    b"B",
] | str
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
  --> src/mdtest_snippet.py:10:5
   |
10 |     "A",
   |     ^^^
help: Remove redundant literal member
   |
9  |     # snapshot: literal-union-with-supertype
   -     "A",
10 |     b"B",
   |
```

### Parenthesized union members

Parentheses around either operand of a `|` are preserved rather than half-deleted.

```py
from typing import Literal

a: (str) | (Literal["A"])  # snapshot: literal-union-with-supertype
b: (Literal["A"]) | (str)  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:3:21
  |
3 | a: (str) | (Literal["A"])  # snapshot: literal-union-with-supertype
  |                     ^^^
help: Remove redundant literal member
  |
2 |
  - a: (str) | (Literal["A"])  # snapshot: literal-union-with-supertype
3 + a: (str)  # snapshot: literal-union-with-supertype
4 | b: (Literal["A"]) | (str)  # snapshot: literal-union-with-supertype
  |


error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:4:13
  |
4 | b: (Literal["A"]) | (str)  # snapshot: literal-union-with-supertype
  |             ^^^
help: Remove redundant literal member
  |
3 | a: (str) | (Literal["A"])  # snapshot: literal-union-with-supertype
  - b: (Literal["A"]) | (str)  # snapshot: literal-union-with-supertype
4 + b: (str)  # snapshot: literal-union-with-supertype
5 | from typing import Literal, Union
  |
```

A parenthesized `Literal` inside a `typing.Union[...]` is deleted together with its parentheses.

```py
from typing import Literal, Union

c: Union[(Literal["A"]), str]  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:7:19
  |
7 | c: Union[(Literal["A"]), str]  # snapshot: literal-union-with-supertype
  |                   ^^^
help: Remove redundant literal member
  |
6 |
  - c: Union[(Literal["A"]), str]  # snapshot: literal-union-with-supertype
7 + c: Union[str]  # snapshot: literal-union-with-supertype
  |
```

### Parenthesized literal members

A parenthesized member of a `Literal` is deleted together with its parentheses.

```py
from typing import Literal

x: Literal[("A"), b"B"] | str  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:3:13
  |
3 | x: Literal[("A"), b"B"] | str  # snapshot: literal-union-with-supertype
  |             ^^^
help: Remove redundant literal member
  |
2 |
  - x: Literal[("A"), b"B"] | str  # snapshot: literal-union-with-supertype
3 + x: Literal[b"B"] | str  # snapshot: literal-union-with-supertype
  |
```

### Unions the fix leaves alone

No fix is offered where deleting the `Literal` would leave an empty `typing.Union[]`, which is a syntax error. The diagnostic is still reported.

```py
from typing import Literal, Union

a: Union[Literal["A"]] | str  # snapshot: literal-union-with-supertype
b: Union[Literal["A"],] | str  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:3:18
  |
3 | a: Union[Literal["A"]] | str  # snapshot: literal-union-with-supertype
  |                  ^^^
help: Remove redundant literal member


error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:4:18
  |
4 | b: Union[Literal["A"],] | str  # snapshot: literal-union-with-supertype
  |                  ^^^
help: Remove redundant literal member
```

### Stringized annotations

A quoted annotation is fixed in place, inside the quotes.

```py
from typing import Literal

a: "Literal['A'] | str"  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal['A']` is redundant in a union with `str`
 --> src/mdtest_snippet.py:3:13
  |
3 | a: "Literal['A'] | str"  # snapshot: literal-union-with-supertype
  |             ^^^
help: Remove redundant literal member
  |
2 |
  - a: "Literal['A'] | str"  # snapshot: literal-union-with-supertype
3 + a: "str"  # snapshot: literal-union-with-supertype
4 | b: "LongAliasNameForTesting | str | Literal['A']" ""  # snapshot: literal-union-with-supertype
  |
```

An implicitly concatenated annotation is reparsed from a buffer of its own, so its expression ranges do not point back into the source and cannot be turned into edits. The redundancy is reported without a fix. Whether a name inside such an annotation resolves at all depends on where the buffer's offsets happen to fall relative to the import that binds it, which is why the first union member here is long.

```py
b: "LongAliasNameForTesting | str | Literal['A']" ""  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["LongAliasNameForTesting | str | Literal['A']" ""]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:4:4
  |
4 | b: "LongAliasNameForTesting | str | Literal['A']" ""  # snapshot: literal-union-with-supertype
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove redundant literal member
```

### Quoted members of an `X | Y` union

At runtime, `|` between a class and a string raises a `TypeError`. A `Literal` is a `typing` object whose `|` accepts a string, so `str | Literal["A"]` evaluates to a union that `| "Foo"` can extend, but `str | "Foo"` cannot be evaluated. Deleting the whole `Literal` can therefore break the annotation wherever it is evaluated, including through `typing.get_type_hints` under `from __future__ import annotations`, so that fix is marked unsafe.

```py
from typing import Literal

class Foo: ...

x: str | Literal["A"] | "Foo"  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:5:18
  |
5 | x: str | Literal["A"] | "Foo"  # snapshot: literal-union-with-supertype
  |                  ^^^
help: Remove redundant literal member
  |
4 |
  - x: str | Literal["A"] | "Foo"  # snapshot: literal-union-with-supertype
5 + x: str | "Foo"  # snapshot: literal-union-with-supertype
6 | y: Literal["A", b"B"] | str | "Foo"  # snapshot: literal-union-with-supertype
  |
note: This is an unsafe fix and may change runtime behavior
```

Deleting a single member leaves a `Literal` in the union, so that fix stays safe.

```py
y: Literal["A", b"B"] | str | "Foo"  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:6:12
  |
6 | y: Literal["A", b"B"] | str | "Foo"  # snapshot: literal-union-with-supertype
  |            ^^^
help: Remove redundant literal member
  |
5 | x: str | Literal["A"] | "Foo"  # snapshot: literal-union-with-supertype
  - y: Literal["A", b"B"] | str | "Foo"  # snapshot: literal-union-with-supertype
6 + y: Literal[b"B"] | str | "Foo"  # snapshot: literal-union-with-supertype
7 | from typing import Union
  |
```

`typing.Union[...]` accepts strings without the `Literal`'s help.

```py
from typing import Union

z: Union[Literal["A"], str, "Foo"]  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:9:18
  |
9 | z: Union[Literal["A"], str, "Foo"]  # snapshot: literal-union-with-supertype
  |                  ^^^
help: Remove redundant literal member
  |
8 |
  - z: Union[Literal["A"], str, "Foo"]  # snapshot: literal-union-with-supertype
9 + z: Union[str, "Foo"]  # snapshot: literal-union-with-supertype
  |
```

### Stub files

Stub files are checked the same way.

```pyi
from typing import Literal, Union

# error: [literal-union-with-supertype]
# error: [literal-union-with-supertype]
def func(x: complex | Literal[1j], y: Union[Literal[3.14], float]) -> None: ...
```

Stub files are never evaluated, so deleting a whole `Literal` next to a quoted member stays safe.

```pyi
class Foo: ...

def g(x: str | Literal["A"] | "Foo") -> None: ...  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.pyi:8:24
  |
8 | def g(x: str | Literal["A"] | "Foo") -> None: ...  # snapshot: literal-union-with-supertype
  |                        ^^^
help: Remove redundant literal member
  |
7 |
  - def g(x: str | Literal["A"] | "Foo") -> None: ...  # snapshot: literal-union-with-supertype
8 + def g(x: str | "Foo") -> None: ...  # snapshot: literal-union-with-supertype
  |
```

## Without preview

Outside preview the rule reports the same diagnostics but offers no fix.

```toml
[lint]
preview = false
select = ["PYI051"]
```

```py
from typing import Literal

x: Literal["A", b"B"] | str  # snapshot: literal-union-with-supertype
```

```snapshot
error[PYI051]: `Literal["A"]` is redundant in a union with `str`
 --> src/mdtest_snippet.py:3:12
  |
3 | x: Literal["A", b"B"] | str  # snapshot: literal-union-with-supertype
  |            ^^^
help: Remove redundant literal member
```
