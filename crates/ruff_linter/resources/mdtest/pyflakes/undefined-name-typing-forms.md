# Undefined names in typing forms (`F821`)

```toml
target-version = "py315"
lint.select = ["F821"]
```

## Recognized typing imports

An unrelated `cast` does not interpret its string argument as a type. Both imported and qualified
`typing.cast` resolve their type argument.

```py
from foo import cast

x = cast("Model")

from typing import cast


# snapshot: undefined-name
x = cast("Model", x)


import typing


# error: 18 [undefined-name] "Undefined name `Model`"
x = typing.cast("Model", x)
```

```snapshot
error[F821]: Undefined name `Model`
 --> src/mdtest_snippet.py:9:11
  |
9 | x = cast("Model", x)
  |           ^^^^^
```

Typing aliases also resolve their quoted type arguments.

```py
from typing import Pattern

# snapshot: undefined-name
x = Pattern["Model"]


from typing.re import Match

# error: 12 [undefined-name] "Undefined name `Model`"
x = Match["Model"]
```

```snapshot
error[F821]: Undefined name `Model`
  --> src/mdtest_snippet.py:20:14
   |
20 | x = Pattern["Model"]
   |              ^^^^^
```

## Literal imports

The string arguments here are accepted both for an unrelated `Literal` and for recognized
`typing_extensions.Literal` imports.

```py
from foo import Literal

x: Literal["Model"]

from typing_extensions import Literal


x: Literal["Model"]


import typing_extensions


x: typing_extensions.Literal["Model"]
```

## Typing aliases and qualified imports

Quoted type arguments are resolved through imported aliases and qualified collection types.

```py
from typing import List

# snapshot: undefined-name
_ = List["Model"]


from typing import List as IList

# error: 12 [undefined-name] "Undefined name `Model`"
_ = IList["Model"]


from collections.abc import ItemsView

# error: 16 [undefined-name] "Undefined name `Model`"
_ = ItemsView["Model"]


import collections.abc

# snapshot: undefined-name
_ = collections.abc.ItemsView["Model"]


from collections import abc

# error: 20 [undefined-name] "Undefined name `Model`"
_ = abc.ItemsView["Model"]
```

```snapshot
error[F821]: Undefined name `Model`
 --> src/mdtest_snippet.py:4:11
  |
4 | _ = List["Model"]
  |           ^^^^^


error[F821]: Undefined name `Model`
  --> src/mdtest_snippet.py:22:32
   |
22 | _ = collections.abc.ItemsView["Model"]
   |                                ^^^^^
```

## Quoted nested class name

A quoted nested class name is reported when it has no binding in the enclosing class or module. The
inner class defined in `OuterClass` resolves in that class’s method annotation.

```py
class RandomClass:
    # snapshot: undefined-name
    def random_func(self) -> "InnerClass":
        pass


class OuterClass:
    class InnerClass:
        pass

    def failing_func(self) -> "InnerClass":
        return self.InnerClass()
```

```snapshot
error[F821]: Undefined name `InnerClass`
 --> src/mdtest_snippet.py:3:31
  |
3 |     def random_func(self) -> "InnerClass":
  |                               ^^^^^^^^^^
```

## Nested class names in a stub

The stub reports an unbound bare nested class name while accepting qualified and class-local
references.

```pyi
class RandomClass:
    # snapshot: undefined-name
    def bad_func(self) -> InnerClass: ...
    def good_func(self) -> OuterClass.InnerClass: ...  # Okay

class OuterClass:
    class InnerClass: ...

    def good_func(self) -> InnerClass: ...  # Okay
```

```snapshot
error[F821]: Undefined name `InnerClass`
 --> src/mdtest_snippet.pyi:3:27
  |
3 |     def bad_func(self) -> InnerClass: ...
  |                           ^^^^^^^^^^
```

## Mypy extension argument types

`DefaultNamedArg` treats its type argument as a type whether it is positional or supplied as
`type=`. The separate name argument remains an ordinary string.

```py
from mypy_extensions import DefaultNamedArg

_ = DefaultNamedArg(bool | None, name="some_prop_name")
_ = DefaultNamedArg(type=bool | None, name="some_prop_name")
_ = DefaultNamedArg(bool | None, "some_prop_name")

# snapshot: undefined-name
_ = DefaultNamedArg("Undefined", name="some_prop_name")
# snapshot: undefined-name
_ = DefaultNamedArg(type="Undefined", name="some_prop_name")
# error: 22 [undefined-name] "Undefined name `Undefined`"
_ = DefaultNamedArg("Undefined", "some_prop_name")
```

```snapshot
error[F821]: Undefined name `Undefined`
 --> src/mdtest_snippet.py:8:22
  |
8 | _ = DefaultNamedArg("Undefined", name="some_prop_name")
  |                      ^^^^^^^^^


error[F821]: Undefined name `Undefined`
  --> src/mdtest_snippet.py:10:27
   |
10 | _ = DefaultNamedArg(type="Undefined", name="some_prop_name")
   |                           ^^^^^^^^^
```

## Class name in a stub return annotation

A class method’s return annotation can refer to its enclosing class.

```pyi
class Pool:
    @classmethod
    def create(cls) -> Pool: ...
```

## ForwardRef and TypeVar arguments

These `ForwardRef` calls are accepted, while a quoted `TypeVar` constraint with an unresolved type
name is reported.

```py
from typing import ForwardRef, TypeVar

X = ForwardRef("List[int]")
Y: ForwardRef("List[int]")

# snapshot: undefined-name
Z = TypeVar("X", "List[int]", "int")
```

```snapshot
error[F821]: Undefined name `List`
 --> src/mdtest_snippet.py:7:19
  |
7 | Z = TypeVar("X", "List[int]", "int")
  |                   ^^^^
```

## Formatted annotation argument

An f-string used as a type argument is not treated as a quoted forward-reference expression.

```py
from typing import List

x = 1

x: List[f"i{x}nt"] = []
```

## Formatted annotation with postponed evaluation

The same f-string argument is accepted with postponed annotations.

```py
from __future__ import annotations

from typing import List

x = 1

x: List[f"i{x}nt"] = []
```

## Literal value with postponed annotations

A string in `Literal` remains a value under postponed annotations.

```py
from __future__ import annotations

from typing import Literal, Final

from typing_extensions import assert_type

CONSTANT: Final = "ns"

assert_type(CONSTANT, Literal["ns"])
```

## Lazy type alias bound

A type alias can resolve an import declared later, but its type-parameter bound is reported when the
bound name is missing.

```py
# snapshot: undefined-name
type RecordCallback[R: Record] = Callable[[R], None]

from collections.abc import Callable
```

```snapshot
error[F821]: Undefined name `Record`
 --> src/mdtest_snippet.py:2:24
  |
2 | type RecordCallback[R: Record] = Callable[[R], None]
  |                        ^^^^^^
```

## NamedTuple field forms

`NamedTuple` accepts keyword, dictionary-unpacking, and pair-list forms without interpreting field
names as type references.

```py
import typing

User = typing.NamedTuple("User", **{"name": str, "password": bytes})
User = typing.NamedTuple("User", name=str, password=bytes)
User = typing.NamedTuple("User", [("name", str), ("password", bytes)])
```

## Forward references on a runtime-evaluated base

```toml
target-version = "py315"
lint.select = ["F821"]
lint.flake8-type-checking.runtime-evaluated-base-classes = { "pydantic.BaseModel" = "required", "sqlalchemy.orm.DeclarativeBase" = "required" }
```

With postponed annotations, a configured runtime-evaluated class can refer to another class defined
later in the module.

```py
from __future__ import annotations

from sqlalchemy.orm import DeclarativeBase, Mapped


class Base(DeclarativeBase):
    some_mapping: Mapped[list[Bar]] | None = (
        None  # Should not trigger F821 (resolveable forward reference)
    )
    simplified: list[Bar] | None = (
        None  # Should not trigger F821 (resolveable forward reference)
    )


class Bar:
    pass
```

## Nested TypedDict annotations

Regression for <https://github.com/astral-sh/ruff/issues/10812>. Dictionary keys are field names,
while the values contain type expressions.

```py
from typing import Annotated, Literal, TypedDict


single: TypedDict[{"foo": int}]
```

Quoted names are resolved even inside nested lists and `TypedDict` values.

```py
multiple: TypedDict[
    {
        "bar": str,
        # snapshot: undefined-name
        "baz": list["qux"],
    }
]

nested: TypedDict[
    "lorem" : TypedDict[
        {
            # snapshot: undefined-name
            "ipsum": "dolor"
        }
    ],
    "sit" : Literal["amet"],
]
```

```snapshot
error[F821]: Undefined name `qux`
 --> src/mdtest_snippet.py:9:22
  |
9 |         "baz": list["qux"],
  |                      ^^^


error[F821]: Undefined name `dolor`
  --> src/mdtest_snippet.py:17:23
   |
17 |             "ipsum": "dolor"
   |                       ^^^^^
```

`Annotated` resolves its type argument rather than its metadata. Unpacked nested dictionaries also
resolve their type expressions and names.

```py
unpack: TypedDict[
    {
        # snapshot: undefined-name
        "consectetur": Annotated["adipiscing", "elit"]
        # snapshot: undefined-name
        # snapshot: undefined-name
        ** {"sed do": str, int: "eiusmod", **tempor}
    }
]
```

```snapshot
error[F821]: Undefined name `adipiscing`
  --> src/mdtest_snippet.py:25:35
   |
25 |         "consectetur": Annotated["adipiscing", "elit"]
   |                                   ^^^^^^^^^^


error[F821]: Undefined name `eiusmod`
  --> src/mdtest_snippet.py:28:34
   |
28 |         ** {"sed do": str, int: "eiusmod", **tempor}
   |                                  ^^^^^^^


error[F821]: Undefined name `tempor`
  --> src/mdtest_snippet.py:28:46
   |
28 |         ** {"sed do": str, int: "eiusmod", **tempor}
   |                                              ^^^^^^
```

## Forward TypeVar bounds and defaults in a stub

A stub can refer to a later class in a `TypeVar` bound and default.

```pyi
from typing import TypeVar

# Forward references are okay for both `bound` and `default` in a stub file
_P = TypeVar("_P", bound=X, default=X)

class X: ...
```

## Strings inside typing calls

Inside a type expression, Ruff interprets strings passed to recognized typing calls as forward references. String-valued arguments to unrelated calls remain ordinary values.

```py
from typing import Callable

import bpy
from mypy_extensions import VarArg

from foo import Bar


class LightShow(bpy.types.Operator):
    label = "Create Character"
    name = "lightshow.letter_creation"

    filepath: bpy.props.StringProperty(subtype="FILE_PATH")  # OK


# snapshot: undefined-name
def f(x: Callable[[VarArg("os")], None]):  # F821
    pass


f(Callable[["Bar"], None])
# error: 14 [undefined-name] "Undefined name `Baz`"
f(Callable[["Baz"], None])
```

```snapshot
error[F821]: Undefined name `os`
  --> src/mdtest_snippet.py:17:28
   |
17 | def f(x: Callable[[VarArg("os")], None]):  # F821
   |                            ^^
```

## Bindings inside annotations

A comprehension target is bound within the annotation. An assignment expression in an annotation does not bind the name in the enclosing module on Python 3.14 and later.

```py
from typing import Annotated

foo = [1, 2, 3, 4, 5]


class Bar:
    baz: Annotated[
        str,
        [qux for qux in foo],
    ]


x: (y := 1)
# error: 7 [undefined-name] "Undefined name `y`"
print(y)
```

## Runtime type aliases and forward references

A runtime type alias evaluates its right-hand side immediately. Quoting a forward reference delays the name lookup.

```py
from typing import Optional, TypeAlias, Union

__version__: str
__author__: str

# snapshot: undefined-name
MaybeCStr: TypeAlias = Optional[CStr]
MaybeCStr2: TypeAlias = Optional["CStr"]  # ok
# error: 25 [undefined-name] "Undefined name `C`"
CStr: TypeAlias = Union[C, str]
CStr2: TypeAlias = Union["C", str]  # ok
```

```snapshot
error[F821]: Undefined name `CStr`
 --> src/mdtest_snippet.py:7:33
  |
7 | MaybeCStr: TypeAlias = Optional[CStr]
  |                                 ^^^^
```

Class annotations and return annotations can refer to their own class or a class defined later.

```py
class C:
    other: C = ...
    other2: "C" = ...

    def from_str(self, s: str) -> C: ...
    def from_str2(self, s: str) -> "C": ...


class A:
    foo: B
    foo2: "B"
    bar: dict[str, B]
    bar2: dict[str, "A"]


class B:
    foo: A
    bar: dict[str, A]
```

A base-class expression is evaluated while the class is being defined, so an unquoted reference to that class is still undefined.

```py
class Leaf: ...


# snapshot: undefined-name
class Tree(list[Tree | Leaf]): ...


class Tree2(list["Tree | Leaf"]): ...  # ok
```

```snapshot
error[F821]: Undefined name `Tree`
  --> src/mdtest_snippet.py:34:17
   |
34 | class Tree(list[Tree | Leaf]): ...
   |                 ^^^^
```

An annotation without a value does not create a binding that subsequent expressions can read.

```py
class MyClass:
    foo: int
    # error: 11 [undefined-name] "Undefined name `foo`"
    bar = foo
    bar = "foo"  # ok


baz: MyClass
# error: 8 [undefined-name] "Undefined name `baz`"
eggs = baz
eggs = "baz"  # ok
```

## Augmented assignment after deletion

```toml
target-version = "py315"
lint.select = ["F"]
```

After a local binding is deleted, augmented assignment reads an unbound name. Ruff reports `F821` rather than `F823`, and also reports the unused assignment without offering a fix.

```py
x = 1


def foo():
    x = 2
    del x
    # error: 5 [undefined-name] "Undefined name `x`"
    # snapshot: unused-variable
    x += 1
```

```snapshot
error[F841]: Local variable `x` is assigned to but never used
 --> src/mdtest_snippet.py:9:5
  |
9 |     x += 1
  |     ^
help: Remove assignment to unused variable `x`
```
