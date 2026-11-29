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

"Partially stringified" PEP-604 unions can raise `TypeError` on Python \<3.14; we try to detect this
common runtime error:

<!-- snapshot-diagnostics -->

```toml
[environment]
python-version = "3.13"
```

```py
from typing import Any, TypeVar, Callable, Protocol, TypedDict, TYPE_CHECKING

class TD(TypedDict): ...

class P(Protocol):
    x: int

class Meta(type):
    def __or__(cls, other: str) -> Any:
        return "wow, so fancy, bet type checkers can't handle this"

class UsesMeta(metaclass=Meta): ...

T = TypeVar("T")

# fmt: off
def f(
    # error: [unsupported-operator]
    a: int | "Foo",
    # error: [unsupported-operator]
    b: int | "memoryview" | bytes,
    # error: [unsupported-operator]
    c: "TD" | None,
    # error: [unsupported-operator]
    d: "P" | None,
    # fine: `TypeVar.__or__` accepts strings at runtime
    e: T | "Foo",
    # fine: _SpecialForm.__ror__` accepts strings at runtime
    f: "Foo" | Callable[..., None],
    # also fine due to the custom metaclass
    g: UsesMeta | "Foo",
    # error: [unsupported-operator]
    h: None | None,
    # error: [unresolved-reference] "SomethingUndefined"
    # error: [unresolved-reference] "SomethingAlsoUndefined"
    i: SomethingUndefined | SomethingAlsoUndefined,
    # error: [unsupported-operator]
    # error: [unsupported-operator]
    j: list["int" | None] | "bytes",
):
    reveal_type(a)  # revealed: int | Foo
    reveal_type(b)  # revealed: int | memoryview[int] | bytes
    reveal_type(c)  # revealed: TD | None
    reveal_type(d)  # revealed: P | None
    reveal_type(e)  # revealed: T@f | Foo
    reveal_type(f)  # revealed: Foo | ((...) -> None)
    reveal_type(g)  # revealed: UsesMeta | Foo
    reveal_type(h)  # revealed: None
    reveal_type(i)  # revealed: Unknown

# fmt: on

class Foo: ...

# error: [unsupported-operator]
X = list["int" | None]

if TYPE_CHECKING:
    bar: "int" | "None"
    def foo(x: "int" | "None"): ...

    class Bar:
        # no error because this annotation is resolved inside a scope
        # fully defined inside an `if TYPE_CHECKING` block
        def f(x: "int" | "None"): ...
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

# error: [unsupported-operator]
X = list["int" | None]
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
# snapshot
c: """'"int"'""" = 1
d: "Foo"
# error: [invalid-assignment] "Object of type `Literal[1]` is not assignable to `Foo`"
e: "Foo" = 1
# snapshot
f: "'str | int | bool | Foo | Bar'" = 1

class Foo: ...

d = Foo()

reveal_type(a)  # revealed: Literal[1]
reveal_type(b)  # revealed: Literal[1]
reveal_type(c)  # revealed: Literal[1]
reveal_type(d)  # revealed: Foo
reveal_type(e)  # revealed: Foo
reveal_type(f)  # revealed: Literal[1]
```

```snapshot
error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
 --> src/mdtest_snippet.py:4:8
  |
4 | c: """'"int"'""" = 1
  |        ^^^^^ Too many levels of nested string annotations; remove the redundant nested quotes


error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
 --> src/mdtest_snippet.py:9:5
  |
9 | f: "'str | int | bool | Foo | Bar'" = 1
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Nested string annotation is too long; remove the redundant nested quotes
```

## Parameter

TODO: Add tests once parameter inference is supported

## Invalid expressions

The expressions in these string annotations aren't valid expressions in this context but we
shouldn't panic.

```py
# Regression test for https://github.com/astral-sh/ty/issues/1865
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
# snapshot
m: "yield 1"
# snapshot
n: "yield from 1"
# error: [invalid-type-form]
o: "1 < 2"
# error: [invalid-type-form]
p: "call()"
# error: [invalid-type-form] "List literals are not allowed"
r: "[1, 2]"
# error: [invalid-type-form] "Tuple literals are not allowed"
s: "(1, 2)"
# snapshot
t: "list[yield from 1]"
# snapshot
u: "type]"
```

```snapshot
error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
  --> src/mdtest_snippet.py:43:5
   |
43 | m: "yield 1"
   |     ^^^^^^^ Yield expression cannot be used here
help: Did you mean `typing.Literal["yield 1"]`?
help: Wrap in `Literal[...]`
   |
2  | # error: [invalid-type-form]
3  + from typing import Literal
4  | stringified_fstring_with_conditional: "f'{1 if 1 else 1}'"
--------------------------------------------------------------------------------
43 | # snapshot
   - m: "yield 1"
44 + m: Literal["yield 1"]
45 | # snapshot
   |
note: This is an unsafe fix and may change runtime behavior


error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
  --> src/mdtest_snippet.py:45:5
   |
45 | n: "yield from 1"
   |     ^^^^^^^^^^^^ Yield expression cannot be used here
help: Did you mean `typing.Literal["yield from 1"]`?
help: Wrap in `Literal[...]`
   |
2  | # error: [invalid-type-form]
3  + from typing import Literal
4  | stringified_fstring_with_conditional: "f'{1 if 1 else 1}'"
--------------------------------------------------------------------------------
45 | # snapshot
   - n: "yield from 1"
46 + n: Literal["yield from 1"]
47 | # error: [invalid-type-form]
   |
note: This is an unsafe fix and may change runtime behavior


error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
  --> src/mdtest_snippet.py:55:10
   |
55 | t: "list[yield from 1]"
   |     -----^^^^^^^^^^^^-
   |          |
   |          Yield expression cannot be used here
help: Did you mean `typing.Literal["list[yield from 1]"]`?
help: Wrap in `Literal[...]`
   |
2  | # error: [invalid-type-form]
3  + from typing import Literal
4  | stringified_fstring_with_conditional: "f'{1 if 1 else 1}'"
--------------------------------------------------------------------------------
55 | # snapshot
   - t: "list[yield from 1]"
56 + t: Literal["list[yield from 1]"]
57 | # snapshot
   |
note: This is an unsafe fix and may change runtime behavior


error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
  --> src/mdtest_snippet.py:57:9
   |
57 | u: "type]"
   |     ----^
   |         |
   |         Unexpected token at the end of an expression
help: Did you mean `typing.Literal["type]"]`?
help: Wrap in `Literal[...]`
   |
2  | # error: [invalid-type-form]
3  + from typing import Literal
4  | stringified_fstring_with_conditional: "f'{1 if 1 else 1}'"
--------------------------------------------------------------------------------
57 | # snapshot
   - u: "type]"
58 + u: Literal["type]"]
   |
note: This is an unsafe fix and may change runtime behavior
```

## Multi line annotation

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

def invalid(
    # snapshot
    a1: """
  int |
str)
""",
    # snapshot
    a2: """
  int) |
str
""",
    # snapshot
    a3: """
      (int)) """,
):
    pass
```

```snapshot
error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
  --> src/mdtest_snippet.py:19:4
   |
17 |       a1: """
   |  ____________-
18 | |   int |
19 | | str)
   | |____^-
   |      |
   |      Unexpected token at the end of an expression


error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
  --> src/mdtest_snippet.py:23:6
   |
22 |       a2: """
   |  ____________-
23 | |   int) |
   | |      ^ Unexpected token at the end of an expression
24 | | str
   | |____-


error[invalid-syntax-in-forward-annotation]: Syntax error in forward annotation
  --> src/mdtest_snippet.py:28:12
   |
27 |       a3: """
   |  ____________-
28 | |       (int)) """,
   | |____________^-
   |              |
   |              Unexpected token at the end of an expression
```

## Repeated unions and generic annotations at different sites

Each operand and type argument is resolved in its own scope, including inside quotes. Two classes
can use the same annotation spelling for different types.

```py
from __future__ import annotations

class First:
    class Item: ...

    def method(self, plain: Item | None, quoted: "Item | None", items: dict[str, list[Item]]):
        reveal_type(plain)  # revealed: Item | None
        reveal_type(quoted)  # revealed: Item | None
        reveal_type(items)  # revealed: dict[str, list[Item]]

class Second:
    class Item: ...

    def method(self, plain: Item | None, quoted: "Item | None", items: "dict[str, list[Item]]"):
        reveal_type(plain)  # revealed: Item | None
        reveal_type(quoted)  # revealed: Item | None
        reveal_type(items)  # revealed: dict[str, list[Item]]
        wrong: First.Item | None = quoted  # error: [invalid-assignment]
```

## Repeated invalid type arguments and missing names

Validation and suppression apply separately to each use, including after a valid specialization.

```py
from typing import Generic, TypeVar

T = TypeVar("T", bound=int)

class Box(Generic[T]): ...

def f(
    valid: "Box[int] | None",
    first: "Box[str] | None",  # error: [invalid-type-arguments]
    second: "Box[str] | None",  # error: [invalid-type-arguments]
    wrong_arity: "dict[str]",  # error: [invalid-type-arguments]
    suppressed: "Missing | None",  # ty: ignore[unresolved-reference]
    reported: "Missing | None",  # error: [unresolved-reference]
): ...
```
