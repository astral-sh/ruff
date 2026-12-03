# String annotations

## Simple

```py
def f(v: "int"):
    reveal_type(v)  # revealed: int
```

## Nested

```py
def f(v: "'int'"):
    reveal_type(v)  # revealed: int
```

## Type expression

```py
def f1(v: "int | str", w: "tuple[int, str]"):
    reveal_type(v)  # revealed: int | str
    reveal_type(w)  # revealed: tuple[int, str]
```

## Partial

```py
def f(v: tuple[int, "str"]):
    reveal_type(v)  # revealed: tuple[int, str]
```

## Deferred

```py
def f(v: "Foo"):
    reveal_type(v)  # revealed: Foo

def f(x: "int | 'Foo'"): ...

class Foo: ...

f("not an int or a Foo")  # error: [invalid-argument-type]
f(Foo())  # fine
f(42)  # fine
```

## Deferred (undefined)

```py
# error: [unresolved-reference]
def f(v: "Foo"):
    reveal_type(v)  # revealed: Unknown
```

## Partially deferred annotations

### Python less than 3.14

By default, Python versions before 3.14 evaluate parameter annotations when defining the function.
Quoting only the forward reference in `int | "Foo"` raises a `TypeError`, even though ty can infer
the intended union.

```toml
[environment]
python-version = "3.13"
```

```py
# snapshot: unsupported-operator
def f(x: int | "Foo"):
    reveal_type(x)  # revealed: int | Foo

def g(x: "int | Foo"):  # ok
    reveal_type(x)  # revealed: int | Foo

class Foo: ...
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
 --> src/mdtest_snippet.py:2:10
  |
2 | def f(x: int | "Foo"):
  |          ---^^^-----
  |          |     |
  |          |     Has type `Literal["Foo"]`
  |          Has type `<class 'int'>`
info: All parameter annotations are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
  |
1 | # snapshot: unsupported-operator
  - def f(x: int | "Foo"):
2 + def f(x: "int | Foo"):
3 |     reveal_type(x)  # revealed: int | Foo
  |
note: This is an unsafe fix and may change runtime behavior
```

Quoting both operands separately still leaves the `|` operation outside the quotes. When ty infers
the same type for both operands, it labels the whole expression with that type.

```py
# snapshot: unsupported-operator
def f(x: "int" | "int"): ...
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
  --> src/mdtest_snippet.py:10:10
   |
10 | def f(x: "int" | "int"): ...
   |          ^^^^^^^^^^^^^ Both operands have type `Literal["int"]`
info: All parameter annotations are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
   |
9  | # snapshot: unsupported-operator
   - def f(x: "int" | "int"): ...
10 + def f(x: "int | int"): ...
11 | # snapshot: unsupported-operator
   |
note: This is an unsafe fix and may change runtime behavior
```

ty suggests quoting the whole union only if at least one operand is a string literal or a PEP 613
type alias bound to one. For example, `None | None` also raises a `TypeError`, but neither operand
is a string.

```py
# snapshot: unsupported-operator
def f(x: None | None):
    reveal_type(x)  # revealed: None
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
  --> src/mdtest_snippet.py:12:10
   |
12 | def f(x: None | None):
   |          ^^^^^^^^^^^ Both operands have type `None`
info: All parameter annotations are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
```

If `name` holds a string, quoting `int | name` still leaves a variable in the type expression. ty
reports both the unsupported operation and the invalid type form without suggesting that fix.

```py
name = "Foo"

# snapshot: unsupported-operator
# snapshot: invalid-type-form
def f(x: int | name): ...
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
  --> src/mdtest_snippet.py:18:10
   |
18 | def f(x: int | name): ...
   |          ---^^^----
   |          |     |
   |          |     Has type `Literal["Foo"]`
   |          Has type `<class 'int'>`
info: All parameter annotations are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line


error[invalid-type-form]: Variable of type `Literal["Foo"]` is not allowed in a parameter annotation
  --> src/mdtest_snippet.py:18:16
   |
18 | def f(x: int | name): ...
   |                ^^^^
```

A PEP 613 type alias can stand for `Foo` in a type expression even though its runtime value is the
string `"Foo"`. Python raises a `TypeError` when defining `f`. Quoting the whole union in `g` defers
evaluation of `int | Alias`.

```py
from typing import TypeAlias

Alias: TypeAlias = "Foo"

# snapshot: unsupported-operator
def f(x: int | Alias):
    reveal_type(x)  # revealed: int | Foo

def g(x: "int | Alias"):  # ok
    reveal_type(x)  # revealed: int | Foo
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
  --> src/mdtest_snippet.py:24:10
   |
21 | Alias: TypeAlias = "Foo"
   | ----- Definition of `Alias`
22 |
23 | # snapshot: unsupported-operator
24 | def f(x: int | Alias):
   |          ---^^^-----
   |          |     |
   |          |     Has type `str`
   |          Has type `<class 'int'>`
info: All parameter annotations are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
   |
23 | # snapshot: unsupported-operator
   - def f(x: int | Alias):
24 + def f(x: "int | Alias"):
25 |     reveal_type(x)  # revealed: int | Foo
   |
note: This is an unsafe fix and may change runtime behavior
```

The same advice applies when the alias is the left operand.

```py
# snapshot: unsupported-operator
def f(x: Alias | None): ...

# error: [unsupported-operator]
def g(x: Alias | list[int]): ...
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
  --> src/mdtest_snippet.py:30:10
   |
30 | def f(x: Alias | None): ...
   |          -----^^^----
   |          |       |
   |          |       Has type `None`
   |          Has type `str`
   |
  ::: src/mdtest_snippet.py:21:1
   |
21 | Alias: TypeAlias = "Foo"
   | ----- Definition of `Alias`
info: All parameter annotations are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
   |
29 | # snapshot: unsupported-operator
   - def f(x: Alias | None): ...
30 + def f(x: "Alias | None"): ...
31 |
   |
note: This is an unsafe fix and may change runtime behavior
```

ty checks each `|` operation in a chained or nested union.

```py
# error: [unsupported-operator] "Operator `|` is unsupported between objects of type `<class 'int'>` and `Literal["memoryview"]`"
def f(x: int | "memoryview" | bytes):
    reveal_type(x)  # revealed: int | memoryview[int] | bytes

# error: [unsupported-operator] "Operator `|` is unsupported between objects of type `Literal["int"]` and `None`"
# error: [unsupported-operator] "Operator `|` is unsupported between objects of type `<class 'list[int | None]'>` and `Literal["bytes"]`"
def g(x: list["int" | None] | "bytes"): ...
```

A quoted `TypedDict` or protocol name is also a string at runtime.

```py
from typing import Protocol, TypedDict

class TD(TypedDict): ...

class P(Protocol):
    x: int

def f(
    # error: [unsupported-operator]
    x: "TD" | None,
    # error: [unsupported-operator]
    y: "P" | None,
):
    reveal_type(x)  # revealed: TD | None
    reveal_type(y)  # revealed: P | None
```

Some operands accept strings through `__or__` or `__ror__`. For example, `Meta.__or__` accepts both
the literal `"Foo"` and the string bound to `Alias`.

```py
from typing import Any, Callable, TypeVar

class Meta(type):
    def __or__(cls, other: str) -> Any:
        return "wow, so fancy, bet type checkers can't handle this"

class UsesMeta(metaclass=Meta): ...

T = TypeVar("T")

def f(
    x: T | "Foo",  # TypeVar.__or__
    y: "Foo" | Callable[..., None],  # Callable[..., None].__ror__
    z: UsesMeta | "Foo",  # Meta.__or__
):
    reveal_type(x)  # revealed: T@f | Foo
    reveal_type(y)  # revealed: Foo | ((...) -> None)
    reveal_type(z)  # revealed: UsesMeta | Foo

def g(x: UsesMeta | Alias): ...  # ok
```

If both operands are undefined, ty cannot tell whether they support `|` and reports only the
unresolved names.

```py
# error: [unresolved-reference] "SomethingUndefined"
# error: [unresolved-reference] "SomethingAlsoUndefined"
def f(x: SomethingUndefined | SomethingAlsoUndefined):
    reveal_type(x)  # revealed: Unknown
```

Python evaluates the right-hand side of an ordinary assignment immediately, so `"int" | None` raises
a `TypeError` here. This is true even with `from __future__ import annotations`, which stores
annotations as strings, or on Python 3.14 and later, which defer annotation evaluation by default.

TODO: Omit both Python version notes here. This assignment raises a `TypeError` on all Python
versions.

```py
# snapshot: unsupported-operator
X = list["int" | None]
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
  --> src/mdtest_snippet.py:81:10
   |
81 | X = list["int" | None]
   |          -----^^^----
   |          |       |
   |          |       Has type `None`
   |          Has type `Literal["int"]`
info: All type expressions are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
   |
80 | # snapshot: unsupported-operator
   - X = list["int" | None]
81 + X = list["int | None"]
82 | from typing import TYPE_CHECKING
   |
note: This is an unsafe fix and may change runtime behavior
```

An `if TYPE_CHECKING` block is skipped at runtime, including any class body inside it.

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    bar: "int" | "None"
    def foo(x: "int" | "None"): ...

    class Bar:
        def f(x: "int" | "None"): ...
```

### Imported aliases bound to strings

The `unsupported-operator` diagnostic points to the original `TypeAlias` declaration even through a
renamed import or an assignment like `Forwarded = Renamed`. An explicit declaration like
`Second: TypeAlias = First` defines a separate alias. We show each distinct declaration once.

```toml
[environment]
python-version = "3.13"
```

`aliases.py`:

```py
from typing import TypeAlias

First: TypeAlias = "int"
Second: TypeAlias = First
```

`main.py`:

```py
import aliases
from aliases import First as Renamed

Forwarded = Renamed

def f(x: Forwarded | aliases.Second): ...  # snapshot: unsupported-operator
def g(x: Renamed | aliases.First): ...  # snapshot: unsupported-operator
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
 --> src/main.py:6:10
  |
6 | def f(x: Forwarded | aliases.Second): ...  # snapshot: unsupported-operator
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^ Both operands have type `str`
  |
 ::: src/aliases.py:3:1
  |
3 | First: TypeAlias = "int"
  | ----- Definition of `First`
4 | Second: TypeAlias = First
  | ------ Definition of `Second`
info: All parameter annotations are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
  |
5 |
  - def f(x: Forwarded | aliases.Second): ...  # snapshot: unsupported-operator
6 + def f(x: "Forwarded | aliases.Second"): ...  # snapshot: unsupported-operator
7 | def g(x: Renamed | aliases.First): ...  # snapshot: unsupported-operator
  |
note: This is an unsafe fix and may change runtime behavior


error[unsupported-operator]: Unsupported `|` operation
 --> src/main.py:7:10
  |
7 | def g(x: Renamed | aliases.First): ...  # snapshot: unsupported-operator
  |          ^^^^^^^^^^^^^^^^^^^^^^^ Both operands have type `str`
  |
 ::: src/aliases.py:3:1
  |
3 | First: TypeAlias = "int"
  | ----- Definition of `First`
info: All parameter annotations are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
  |
6 | def f(x: Forwarded | aliases.Second): ...  # snapshot: unsupported-operator
  - def g(x: Renamed | aliases.First): ...  # snapshot: unsupported-operator
7 + def g(x: "Renamed | aliases.First"): ...  # snapshot: unsupported-operator
  |
note: This is an unsafe fix and may change runtime behavior
```

### Union operands on Python 3.13

Enum classes, PEP 695 aliases and `types.UnionType` objects such as `int | None` reject string
operands. `Literal[1] | None` produces a `typing.Union` that accepts a string as a forward
reference.

```toml
[environment]
python-version = "3.13"
```

```py
from enum import Enum
from typing import Literal

class Color(Enum):
    RED = 1

type Alias = int

def f(
    a: Color | "str",  # error: [unsupported-operator]
    b: Alias | "str",  # error: [unsupported-operator]
    c: int | None | "str",  # error: [unsupported-operator]
    d: Literal[1] | None | "str",  # ok
): ...
```

When used with `|`, a `types.GenericAlias` rejects string operands, while a `typing._GenericAlias`
accepts them as forward references.

ty generally does not attempt to track whether subscripting a class will create a
`types.GenericAlias` or a `typing._GenericAlias`. However, it *does* know that subscripting a
built-in generic class such as `list` will *always* produce a `types.GenericAlias`. This knowledge
allows it to report `unsupported-operator` for `list[bytes] | "str"` in the below example.

There is no attempt to exhaustively report errors for all `types.GenericAlias`es combined with
strings in `|` expressions. Our first priority is to avoid reporting false-positive diagnostics on
things like `Stream[bytes] | "str"` in the below example, which succeeds at runtime on all Python
versions.

```py
class Stream[T]: ...

# snapshot: unsupported-operator
def f(x: list[bytes] | "str"): ...
def g(x: Stream[bytes] | "str"): ...  # ok
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
  --> src/mdtest_snippet.py:18:10
   |
18 | def f(x: list[bytes] | "str"): ...
   |          -----------^^^-----
   |          |             |
   |          |             Has type `Literal["str"]`
   |          Has type `<class 'list[bytes]'>`
info: All parameter annotations are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
   |
17 | # snapshot: unsupported-operator
   - def f(x: list[bytes] | "str"): ...
18 + def f(x: "list[bytes] | str"): ...
19 | def g(x: Stream[bytes] | "str"): ...  # ok
   |
note: This is an unsafe fix and may change runtime behavior
```

The distinction carries over to chained unions. `bytes | list[bytes]` produces a `types.UnionType`,
while `bytes | Stream[bytes]` produces a `typing.Union`.

```py
# snapshot: unsupported-operator
def f(x: bytes | list[bytes] | "str"): ...
def g(x: bytes | Stream[bytes] | "str"): ...  # ok
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
  --> src/mdtest_snippet.py:21:10
   |
21 | def f(x: bytes | list[bytes] | "str"): ...
   |          -------------------^^^-----
   |          |                     |
   |          |                     Has type `Literal["str"]`
   |          Has type `<types.UnionType special-form 'bytes | list[bytes]'>`
info: All parameter annotations are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
   |
20 | # snapshot: unsupported-operator
   - def f(x: bytes | list[bytes] | "str"): ...
21 + def f(x: "bytes | list[bytes] | str"): ...
22 | def g(x: bytes | Stream[bytes] | "str"): ...  # ok
   |
note: This is an unsafe fix and may change runtime behavior
```

### Quoting a whole union

ty flags the first `|` below, but the `unsupported-operator` fix quotes the whole union. Quoting
only the first two operands together would leave a string on the left of the second `|`, which would
also fail at runtime.

The fix unquotes `'int'` inside the tuple and `"str"` in the last operand. It keeps `'a'` quoted
because it's a literal value. Although ty recognizes `"bytes"` in `list["bytes"]` as a forward
reference, expanding it would change the `Annotated` metadata from `list["bytes"]` to `list[bytes]`.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import Annotated, Literal

# snapshot: unsupported-operator
x: int | "tuple['int', Literal['a']]" | list[Annotated["str", list["bytes"]]]
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
 --> src/mdtest_snippet.py:4:4
  |
4 | x: int | "tuple['int', Literal['a']]" | list[Annotated["str", list["bytes"]]]
  |    ---^^^----------------------------
  |    |     |
  |    |     Has type `Literal["tuple['int', Literal['a']]"]`
  |    Has type `<class 'int'>`
info: All type expressions are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
  |
3 | # snapshot: unsupported-operator
  - x: int | "tuple['int', Literal['a']]" | list[Annotated["str", list["bytes"]]]
4 + x: "int | tuple[int, Literal['a']] | list[Annotated[str, list['bytes']]]"
5 | y: (
  |
note: This is an unsafe fix and may change runtime behavior
```

ty omits the fix if there are comments between operands or if the outer string would require escape
sequences. For example, preserving `\n` in the `Literal` argument below would require escaping the
backslash, which ty rejects in a string annotation.

```py
y: (
    # snapshot: unsupported-operator
    int  # Keep this comment.
    | "str"
)

# snapshot: unsupported-operator
z: list[Literal["\n"]] | "str"
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
 --> src/mdtest_snippet.py:7:5
  |
7 |       int  # Keep this comment.
  |       ^--
  |       |
  |  _____Has type `<class 'int'>`
  | |
8 | |     | "str"
  | |_______----^
  |         |
  |         Has type `Literal["str"]`
info: All type expressions are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements


error[unsupported-operator]: Unsupported `|` operation
  --> src/mdtest_snippet.py:12:4
   |
12 | z: list[Literal["\n"]] | "str"
   |    -------------------^^^-----
   |    |                     |
   |    |                     Has type `Literal["str"]`
   |    Has type `<class 'list[Literal["\n"]]'>`
info: All type expressions are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
```

When wrapping a union in double quotes, ty normally uses single quotes for inner strings to avoid
escapes. Here that would turn `Literal[r"a', 'b"]` into `Literal[r'a', 'b']`, which allows two
different strings. Keeping the original quotes would require an escape in the outer string, so ty
omits the fix.

```py
# snapshot: unsupported-operator
raw: list[Literal[r"a', 'b"]] | "str"
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
  --> src/mdtest_snippet.py:14:6
   |
14 | raw: list[Literal[r"a', 'b"]] | "str"
   |      ------------------------^^^-----
   |      |                          |
   |      |                          Has type `Literal["str"]`
   |      Has type `<class 'list[Literal["a', 'b"]]'>`
info: All type expressions are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
```

### Multiple unsupported operations in one union

Both diagnostics offer the same fix for the whole union.

```toml
[environment]
python-version = "3.13"
```

```py
# snapshot: unsupported-operator
# snapshot: unsupported-operator
x: (bytes | "str") | (int | "float")
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
 --> src/mdtest_snippet.py:3:5
  |
3 | x: (bytes | "str") | (int | "float")
  |     -----^^^-----
  |     |       |
  |     |       Has type `Literal["str"]`
  |     Has type `<class 'bytes'>`
info: All type expressions are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
  |
2 | # snapshot: unsupported-operator
  - x: (bytes | "str") | (int | "float")
3 + x: "bytes | str | (int | float)"
  |
note: This is an unsafe fix and may change runtime behavior


error[unsupported-operator]: Unsupported `|` operation
 --> src/mdtest_snippet.py:3:23
  |
3 | x: (bytes | "str") | (int | "float")
  |                       ---^^^-------
  |                       |     |
  |                       |     Has type `Literal["float"]`
  |                       Has type `<class 'int'>`
info: All type expressions are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
  |
2 | # snapshot: unsupported-operator
  - x: (bytes | "str") | (int | "float")
3 + x: "bytes | str | (int | float)"
  |
note: This is an unsafe fix and may change runtime behavior
```

### No fix for unions inside or containing f-strings

ty omits the fix inside f-strings. On Python 3.11, using double quotes around the union below would
terminate the enclosing f-string.

```toml
[environment]
python-version = "3.11"
```

```py
from typing import cast

text = "foo"
# snapshot: unsupported-operator
result = f"{cast(int | 'str', text)}"
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
 --> src/mdtest_snippet.py:5:18
  |
5 | result = f"{cast(int | 'str', text)}"
  |                  ---^^^-----
  |                  |     |
  |                  |     Has type `Literal["str"]`
  |                  Has type `<class 'int'>`
info: All type expressions are evaluated at runtime by default on Python <3.14
info: Python 3.11 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
```

ty also omits the fix when the union contains an f-string. If ty wrapped the union in double quotes
and changed `"key"` to `'key'` to avoid escapes, the quotes around `key` would terminate the
single-quoted f-string on Python 3.11.

```py
from typing import Annotated

labels = {"key": "value"}
# fmt: off
# snapshot: unsupported-operator
x: "str" | list[Annotated[int, f'{labels["key"]}']]
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
  --> src/mdtest_snippet.py:11:4
   |
11 | x: "str" | list[Annotated[int, f'{labels["key"]}']]
   |    -----^^^----------------------------------------
   |    |       |
   |    |       Has type `<class 'list[int]'>`
   |    Has type `Literal["str"]`
info: All type expressions are evaluated at runtime by default on Python <3.14
info: Python 3.11 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
```

### No fix for a union with an ambiguous subscript

Depending on which import runs, `"int"` in `Form["int"]` is either a forward reference or a string
value. ty suggests quoting the union but offers no fix.

```toml
[environment]
python-version = "3.13"
```

```py
if input():
    from builtins import list as Form
else:
    from typing import Literal as Form

# snapshot: unsupported-operator
x: list[Form["int"]] | "str"
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
 --> src/mdtest_snippet.py:7:4
  |
7 | x: list[Form["int"]] | "str"
  |    -----------------^^^-----
  |    |                   |
  |    |                   Has type `Literal["str"]`
  |    Has type `<class 'list[list[int] | Literal["int"]]'>`
info: All type expressions are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
```

### No fix for a union with an unresolved import

An unknown binding also makes the subscript ambiguous, even inside a quoted operand.

```toml
[environment]
python-version = "3.13"
```

```py
from missing_module import UnknownForm  # error: [import-not-found]

# snapshot: unsupported-operator
y: int | "UnknownForm['int']"
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
 --> src/mdtest_snippet.py:4:4
  |
4 | y: int | "UnknownForm['int']"
  |    ---^^^--------------------
  |    |     |
  |    |     Has type `Literal["UnknownForm['int']"]`
  |    Has type `<class 'int'>`
info: All type expressions are evaluated at runtime by default on Python <3.14
info: Python 3.13 was assumed when inferring types because it was specified on the command line
help: Put quotes around the whole union rather than just certain elements
```

### Generic function annotations before Python 3.14

On Python 3.13, these unions raise a `TypeError` when the generic function is defined.

TODO: Use the same note about eager evaluation of parameter annotations as for non-generic
functions. The note about lazy evaluation of type parameters is misleading here.

```toml
[environment]
python-version = "3.13"
```

```py
# snapshot: unsupported-operator
def f[T](x: T, y: int | "str"): ...

# snapshot: unsupported-operator
def g[T](x: T, y: "int" | "int"): ...
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
 --> src/mdtest_snippet.py:2:19
  |
2 | def f[T](x: T, y: int | "str"): ...
  |                   ---^^^-----
  |                   |     |
  |                   |     Has type `Literal["str"]`
  |                   Has type `<class 'int'>`
info: Type parameter scopes are lazy but may be executed at runtime if the `__bound__`, `__value__`
                    or `__constraints__` property of a type parameter is accessed


error[unsupported-operator]: Unsupported `|` operation
 --> src/mdtest_snippet.py:5:19
  |
5 | def g[T](x: T, y: "int" | "int"): ...
  |                   ^^^^^^^^^^^^^ Both operands have type `Literal["int"]`
info: Type parameter scopes are lazy but may be executed at runtime if the `__bound__`, `__value__`
                    or `__constraints__` property of a type parameter is accessed
```

### Lazy type alias values

Accessing the alias's `__value__` evaluates the union. See also
[unions with one quoted operand](../pep695_type_aliases.md#stringified-values).

```toml
[environment]
python-version = "3.13"
```

```py
# snapshot: unsupported-operator
type Alias = "int" | "int"
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
 --> src/mdtest_snippet.py:2:14
  |
2 | type Alias = "int" | "int"
  |              ^^^^^^^^^^^^^ Both operands have type `Literal["int"]`
info: A type alias scope is lazy but will be executed at runtime if the `__value__` property is accessed
```

### Protocol metaclasses

A source protocol's default `_ProtocolMeta` does not supply a string-accepting `__or__` method.
Partially stringified unions with protocol classes and their subclasses fail at runtime before
Python 3.14.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import Protocol

class P(Protocol): ...
class Child(P): ...

def f(
    # error: [unsupported-operator]
    x: P | "P",
    # error: [unsupported-operator]
    y: "Child" | Child,
): ...
```

A custom metaclass can accept strings in `__or__`. Deriving it from `type(Protocol)` also makes it
compatible with the protocol's runtime metaclass.

```py
from typing import Any

class Meta(type(Protocol)):
    def __or__(cls, other: str) -> Any:
        return other

class Custom(P, metaclass=Meta): ...

def g(x: Custom | "Custom"): ...
```

### Python less than 3.14 in a stub file

This error is never emitted on stub files, because they are never executed at runtime:

```toml
[environment]
python-version = "3.13"
```

```pyi
# fine
def f(x: "int" | None): ...
```

### Python less than 3.14 with `__future__` annotations

The errors can be avoided in type-annotation contexts by using `__future__` annotations on Python
\<3.14:

```toml
[environment]
python-version = "3.13"
```

```py
from __future__ import annotations

def f(v: int | "Foo"):  # fine
    reveal_type(v)  # revealed: int | Foo

class Foo:
    def __init__(self):
        self.x: "int" | "str" = 42

d = {}
# error: [invalid-type-form]
d[0]: "int" | "str" = 42

# error: [unsupported-operator]
X = list["int" | None]
```

### Python >=3.14

Runtime errors are also less common for partially stringified annotations if the Python version
being used is >=3.14:

```toml
[environment]
python-version = "3.14"
```

```py
def f(v: int | "Foo"):  # fine
    reveal_type(v)  # revealed: int | Foo

class Foo: ...
```

Python still evaluates the right-hand side of an ordinary assignment immediately. The unions below
raise a `TypeError` on all Python versions, so ty correctly omits the version notes.

```py
# snapshot: unsupported-operator
X = list["int" | None]

# snapshot: unsupported-operator
Y = list["int" | "int"]
```

```snapshot
error[unsupported-operator]: Unsupported `|` operation
 --> src/mdtest_snippet.py:6:10
  |
6 | X = list["int" | None]
  |          -----^^^----
  |          |       |
  |          |       Has type `None`
  |          Has type `Literal["int"]`
help: Put quotes around the whole union rather than just certain elements
  |
5 | # snapshot: unsupported-operator
  - X = list["int" | None]
6 + X = list["int | None"]
7 |
  |
note: This is an unsafe fix and may change runtime behavior


error[unsupported-operator]: Unsupported `|` operation
 --> src/mdtest_snippet.py:9:10
  |
9 | Y = list["int" | "int"]
  |          ^^^^^^^^^^^^^ Both operands have type `Literal["int"]`
help: Put quotes around the whole union rather than just certain elements
   |
8  | # snapshot: unsupported-operator
   - Y = list["int" | "int"]
9  + Y = list["int | int"]
10 | from typing import TypeAlias
   |
note: This is an unsafe fix and may change runtime behavior
```

PEP 613 alias assignments also evaluate their right-hand sides eagerly. On Python 3.13, `int | None`
produces a `types.UnionType` that rejects string operands. Starting in Python 3.14, it produces a
`typing.Union` that accepts `"str"` as a forward reference. `type[int]` rejects string operands on
both versions.

```py
from typing import TypeAlias

A: TypeAlias = int | None | "str"  # ok
# error: [unsupported-operator] "Operator `|` is unsupported between objects of type `<special-form 'type[int]'>` and `Literal["str"]`"
B: TypeAlias = type[int] | "str"
```

## `typing.Literal`

```py
from typing import Literal

def f1(v: Literal["Foo", "Bar"], w: 'Literal["Foo", "Bar"]'):
    reveal_type(v)  # revealed: Literal["Foo", "Bar"]
    reveal_type(w)  # revealed: Literal["Foo", "Bar"]

class Foo: ...
```

## Various string kinds

```py
def f1(
    # error: [raw-string-type-annotation] "Raw string literals are not allowed in parameter annotations"
    a: r"int",
    # error: [raw-string-type-annotation] "Raw string literals are not allowed in parameter annotations"
    b: list[r"int"],
    # error: [invalid-type-form] "F-strings are not allowed in parameter annotations"
    c: f"int",
    # error: [invalid-type-form] "F-strings are not allowed in parameter annotations"
    d: list[f"int"],
    # error: [invalid-type-form] "Bytes literals are not allowed in this context in a parameter annotation"
    e: b"int",
    f: "int",
    # error: [implicit-string-concatenation-in-annotation] "Type expressions cannot span multiple string literals"
    g: "in" "t",
    # error: [implicit-string-concatenation-in-annotation] "Type expressions cannot span multiple string literals"
    h: list["in" "t"],
    # error: [escape-character-in-forward-annotation] "Escape characters are not allowed in parameter annotations"
    i: "\N{LATIN SMALL LETTER I}nt",
    # error: [escape-character-in-forward-annotation] "Escape characters are not allowed in parameter annotations"
    j: "\x69nt",
    k: """int""",
    # error: [invalid-type-form] "Bytes literals are not allowed in this context in a parameter annotation"
    l: "b'int'",
    # error: [invalid-type-form] "Bytes literals are not allowed in this context in a parameter annotation"
    m: list[b"int"],
):  # fmt:skip
    reveal_type(a)  # revealed: Unknown
    reveal_type(b)  # revealed: list[Unknown]
    reveal_type(c)  # revealed: Unknown
    reveal_type(d)  # revealed: list[Unknown]
    reveal_type(e)  # revealed: Unknown
    reveal_type(f)  # revealed: int
    reveal_type(g)  # revealed: Unknown
    reveal_type(h)  # revealed: list[Unknown]
    reveal_type(i)  # revealed: Unknown
    reveal_type(j)  # revealed: Unknown
    reveal_type(k)  # revealed: int
    reveal_type(l)  # revealed: Unknown
    reveal_type(m)  # revealed: list[Unknown]
```

## Various string kinds in `typing.Literal`

```py
from typing import Literal

def f(v: Literal["a", r"b", b"c", "d" "e", "\N{LATIN SMALL LETTER F}", "\x67", """h"""]):  # fmt:skip
    reveal_type(v)  # revealed: Literal["a", "b", "de", "f", "g", "h", b"c"]
```

## Class variables

```py
MyType = int

class Aliases:
    MyType = str

    forward: "MyType" = "value"
    not_forward: MyType = "value"

reveal_type(Aliases.forward)  # revealed: str
reveal_type(Aliases.not_forward)  # revealed: str
```

## Annotated assignment

```py
a: "int" = 1
b: "'int'" = 1
d: "Foo"
# error: [invalid-assignment] "Object of type `Literal[1]` is not assignable to `Foo`"
e: "Foo" = 1

class Foo: ...

d = Foo()

reveal_type(a)  # revealed: Literal[1]
reveal_type(b)  # revealed: Literal[1]
reveal_type(d)  # revealed: Foo
reveal_type(e)  # revealed: Foo
```

An extra layer of quotes can exceed ty's limits on the depth or size of nested string annotations.

```py
# snapshot: invalid-syntax-in-forward-annotation
c: """'"int"'""" = 1
reveal_type(c)  # revealed: Literal[1]

# snapshot: invalid-syntax-in-forward-annotation
f: "'str | int | bool | Foo | bytes'" = 1
reveal_type(f)  # revealed: Literal[1]
```

```snapshot
error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
  --> src/mdtest_snippet.py:16:8
   |
16 | c: """'"int"'""" = 1
   |        ^^^^^ Too many levels of nested string annotations; remove the redundant nested quotes


error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
  --> src/mdtest_snippet.py:20:5
   |
20 | f: "'str | int | bool | Foo | bytes'" = 1
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Nested string annotation is too long; remove the redundant nested quotes
```

## Parameter

TODO: Add tests once parameter inference is supported

## Invalid expressions

These strings parse as Python expressions but cannot be used as types. ty reports
`invalid-type-form` without panicking.

```py
# Regression test for https://github.com/astral-sh/ty/issues/1865
#
# error: [invalid-type-form]
stringified_fstring_with_conditional: "f'{1 if 1 else 1}'"
# error: [invalid-type-form]
stringified_fstring_with_boolean_expression: "f'{1 or 2}'"
# error: [invalid-type-form]
stringified_fstring_with_generator_expression: "f'{(i for i in range(5))}'"
# error: [invalid-type-form]
stringified_fstring_with_list_comprehension: "f'{[i for i in range(5)]}'"
# error: [invalid-type-form]
stringified_fstring_with_dict_comprehension: "f'{ {i: i for i in range(5)} }'"
# error: [invalid-type-form]
stringified_fstring_with_set_comprehension: "f'{ {i for i in range(5)} }'"

# error: [invalid-type-form]
a: "1 or 2"
# error: [invalid-type-form]
b: "(x := 1)"
# error: [invalid-type-form]
c: "1 + 2"
# Regression test for https://github.com/astral-sh/ty/issues/1847
#
# error: [invalid-type-form]
c2: "a*(i for i in [])"
# error: [invalid-type-form]
d: "lambda x: x"
# error: [invalid-type-form]
e: "x if True else y"
# error: [invalid-type-form]
f: "{'a': 1, 'b': 2}"
# error: [invalid-type-form]
g: "{1, 2}"
# error: [invalid-type-form]
h: "[i for i in range(5)]"
# error: [invalid-type-form]
i: "{i for i in range(5)}"
# error: [invalid-type-form]
j: "{i: i for i in range(5)}"
# error: [invalid-type-form]
k: "(i for i in range(5))"
# error: [invalid-type-form]
l: "await 1"
# error: [invalid-type-form]
o: "1 < 2"
# error: [invalid-type-form]
p: "call()"
# error: [invalid-type-form] "List literals are not allowed"
r: "[1, 2]"
# error: [invalid-type-form] "Tuple literals are not allowed"
s: "(1, 2)"
```

## Syntax errors in single-line annotations

If the string cannot be parsed as an expression, ty suggests wrapping it in `Literal`. This fix is
only appropriate if the annotation is meant to accept that exact string value.

Here, the unparenthesized `yield` expression spans the entire string.

`yield_expression.py`:

```py
# snapshot: invalid-syntax-in-forward-annotation
m: "yield 1"
```

```snapshot
error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
 --> src/yield_expression.py:2:5
  |
2 | m: "yield 1"
  |     ^^^^^^^ Unparenthesized yield expression cannot be used here
help: Did you mean `typing.Literal["yield 1"]`?
help: Wrap in `Literal[...]`
  |
1 | # snapshot: invalid-syntax-in-forward-annotation
  - m: "yield 1"
2 + from typing import Literal
3 + m: Literal["yield 1"]
  |
note: This is an unsafe fix and may change runtime behavior
```

Inside `list[...]`, ty highlights just the `yield from` expression but suggests wrapping the whole
string in `Literal`.

`subscript.py`:

```py
# snapshot: invalid-syntax-in-forward-annotation
t: "list[yield from 1]"
```

```snapshot
error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
 --> src/subscript.py:2:10
  |
2 | t: "list[yield from 1]"
  |     -----^^^^^^^^^^^^-
  |          |
  |          Unparenthesized yield expression cannot be used here
help: Did you mean `typing.Literal["list[yield from 1]"]`?
help: Wrap in `Literal[...]`
  |
1 | # snapshot: invalid-syntax-in-forward-annotation
  - t: "list[yield from 1]"
2 + from typing import Literal
3 + t: Literal["list[yield from 1]"]
  |
note: This is an unsafe fix and may change runtime behavior
```

If both `Literal` and `typing` are shadowed, ty still suggests `Literal` but cannot offer an
automatic fix.

`shadowed.py`:

```py
def f(Literal: int, typing: int):
    # snapshot: invalid-syntax-in-forward-annotation
    n: "yield from 1"
    # snapshot: invalid-syntax-in-forward-annotation
    u: "type]"
```

```snapshot
error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
 --> src/shadowed.py:3:9
  |
3 |     n: "yield from 1"
  |         ^^^^^^^^^^^^ Unparenthesized yield expression cannot be used here
help: Did you mean `typing.Literal["yield from 1"]`?


error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
 --> src/shadowed.py:5:13
  |
5 |     u: "type]"
  |         ----^
  |             |
  |             Unexpected token at the end of an expression
help: Did you mean `typing.Literal["type]"]`?
```

## Multiline annotations

Quoted type annotations should be parsed as if surrounded by parentheses.

```py
def valid(
    a1: """(
      int |
      str
  )
  """,
    a2: """
     int |
       str
  """,
):
    reveal_type(a1)  # revealed: int | str
    reveal_type(a2)  # revealed: int | str
```

For a syntax error in a multiline annotation, ty highlights the offending token within the string
without suggesting `Literal`.

```py
def invalid(
    # snapshot: invalid-syntax-in-forward-annotation
    a1: """
  int |
str)
""",
    # snapshot: invalid-syntax-in-forward-annotation
    a2: """
  int) |
str
""",
    # error: [invalid-syntax-in-forward-annotation]
    a3: """
      (int)) """,
): ...
```

```snapshot
error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
  --> src/mdtest_snippet.py:18:4
   |
16 |       a1: """
   |  ____________-
17 | |   int |
18 | | str)
   | |____^-
   |      |
   |      Unexpected token at the end of an expression


error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
  --> src/mdtest_snippet.py:22:6
   |
21 |       a2: """
   |  ____________-
22 | |   int) |
   | |      ^ Unexpected token at the end of an expression
23 | | str
   | |____-
```
