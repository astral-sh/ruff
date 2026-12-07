# Undefined names in ordinary scopes (`F821`)

```toml
target-version = "py315"
lint.select = ["F821"]
```

## Unbound names in expressions

An attribute receiver must be bound, whether the attribute is returned or deleted. A parameter named
`self` is a valid receiver.

```py
def get_name():
    # snapshot: undefined-name
    return self.name


def get_name():
    # error: 13 [undefined-name] "Undefined name `self`"
    return (self.name,)


def get_name():
    # error: 9 [undefined-name] "Undefined name `self`"
    del self.name


def get_name(self):
    return self.name
```

```snapshot
error[F821]: Undefined name `self`
 --> src/mdtest_snippet.py:3:12
  |
3 |     return self.name
  |            ^^^^
```

Calls resolve their callees and arguments. The generator can call the locally defined `randdec`, but
`numeric_string` has no binding.

```py
x = list()


def randdec(maxprec, maxexp):
    # snapshot: undefined-name
    return numeric_string(maxprec, maxexp)


def ternary_optarg(prec, exp_range, itr):
    for _ in range(100):
        a = randdec(prec, 2 * exp_range)
        b = randdec(prec, 2 * exp_range)
        c = randdec(prec, 2 * exp_range)
        yield a, b, c, None
        yield a, b, c, None, None
```

```snapshot
error[F821]: Undefined name `numeric_string`
  --> src/mdtest_snippet.py:23:12
   |
23 |     return numeric_string(maxprec, maxexp)
   |            ^^^^^^^^^^^^^^
```

Class attributes, string values in `Literal`, the class name inside a method, and exception-handler
bindings are accepted.

```py
class Foo:
    CLASS_VAR = 1
    REFERENCES_CLASS_VAR = {"CLASS_VAR": CLASS_VAR}
    ANNOTATED_CLASS_VAR: int = 2


from typing import Literal


class Class:
    copy_on_model_validation: Literal["none", "deep", "shallow"]
    post_init_call: Literal["before_validation", "after_validation"]

    def __init__(self):
        Class


try:
    x = 1 / 0
except Exception as e:
    print(e)
```

A quoted type annotation still resolves its type name; assignment targets and defined built-in types
are accepted.

```py
y: int = 1

# snapshot: undefined-name
x: "Bar" = 1

[first] = ["yup"]
```

```snapshot
error[F821]: Undefined name `Bar`
  --> src/mdtest_snippet.py:57:5
   |
57 | x: "Bar" = 1
   |     ^^^
```

Names used in `TypedDict` fields and nested enum annotations resolve in their respective scopes.

```py
from typing import List, TypedDict


class Item(TypedDict):
    nodes: List[TypedDict("Node", {"name": str})]


from enum import Enum


class Ticket:
    class Status(Enum):
        OPEN = "OPEN"
        CLOSED = "CLOSED"

    def set_status(self, status: Status):
        self.status = status
```

Reading a local name before its assignment is reported.

```py
def update_tomato():
    # snapshot: undefined-name
    print(TOMATO)
    TOMATO = "cherry tomato"
```

```snapshot
error[F821]: Undefined name `TOMATO`
  --> src/mdtest_snippet.py:79:11
   |
79 |     print(TOMATO)
   |           ^^^^^^
```

Names inside f-string expressions and nested format specifications are resolved too.

<!-- fmt:off -->

```py
# snapshot: undefined-name
A = f'{B}'
A = (
    f'B'
    # error: 8 [undefined-name] "Undefined name `B`"
    f'{B}'
)
# snapshot: undefined-name
C = f'{A:{B}}'
# snapshot: undefined-name
C = f'{A:{f"{B}"}}'

```

```snapshot
error[F821]: Undefined name `B`
  --> src/mdtest_snippet.py:82:8
   |
82 | A = f'{B}'
   |        ^


error[F821]: Undefined name `B`
  --> src/mdtest_snippet.py:89:11
   |
89 | C = f'{A:{B}}'
   |           ^


error[F821]: Undefined name `B`
  --> src/mdtest_snippet.py:91:14
   |
91 | C = f'{A:{f"{B}"}}'
   |              ^
```

<!-- fmt:on -->

`Annotated` resolves its first type argument, including nested type expressions. Its metadata values
are not treated as forward references.

```py
from typing import Annotated, Literal


def arbitrary_callable() -> None: ...


class PEP593Test:
    field: Annotated[
        int,
        "base64",
        arbitrary_callable(),
        123,
        (1, 2, 3),
    ]
    field_with_stringified_type: Annotated[
        "PEP593Test",
        123,
    ]
    field_with_undefined_stringified_type: Annotated[
        # snapshot: undefined-name
        "PEP593Test123",
        123,
    ]
    field_with_nested_subscript: Annotated[
        dict[Literal["foo"], str],
        123,
    ]
    field_with_undefined_nested_subscript: Annotated[
        # snapshot: undefined-name
        # snapshot: undefined-name
        dict["foo", "bar"],  # Expected to fail as undefined.
        123,
    ]
```

```snapshot
error[F821]: Undefined name `PEP593Test123`
   --> src/mdtest_snippet.py:113:10
    |
113 |         "PEP593Test123",
    |          ^^^^^^^^^^^^^


error[F821]: Undefined name `foo`
   --> src/mdtest_snippet.py:123:15
    |
123 |         dict["foo", "bar"],  # Expected to fail as undefined.
    |               ^^^


error[F821]: Undefined name `bar`
   --> src/mdtest_snippet.py:123:22
    |
123 |         dict["foo", "bar"],  # Expected to fail as undefined.
    |                      ^^^
```

A call protected by an explicit `NameError` handler is accepted, as are bindings introduced by
assignment expressions.

```py
def in_ipython_notebook() -> bool:
    try:
        # autoimported by notebooks
        get_ipython()  # type: ignore[name-defined]
    except NameError:
        return False  # not in notebook
    return True


def named_expr():
    if any((key := (value := x)) for x in ["ok"]):
        print(key)
```

## Shadowed built-in collection names

Shadowing `dict` does not prevent Ruff from resolving the two quoted names in an annotation.
Dictionary operations and ordinary parameter indexing are accepted.

```py
dict = {"parameters": {}}
dict["parameters"]["userId"] = "userId"
dict["parameters"]["itemId"] = "itemId"
del dict["parameters"]["itemId"]

# snapshot: undefined-name
# snapshot: undefined-name
x: dict["key", "value"]

x: dict[str, str]


def unimportant(name):
    pass


def dang(dict, set, list):
    unimportant(name=dict["name"])
    unimportant(name=set["name"])
    unimportant(name=list["name"])
```

```snapshot
error[F821]: Undefined name `key`
 --> src/mdtest_snippet.py:8:10
  |
8 | x: dict["key", "value"]
  |          ^^^


error[F821]: Undefined name `value`
 --> src/mdtest_snippet.py:8:17
  |
8 | x: dict["key", "value"]
  |                 ^^^^^
```

## Annotated global with a later assignment

A global assignment performed by another function supplies the annotated module name.

```py
n: int


def f():
    print(n)


def g():
    global n
    n = 1


g()
f()
```

## Pattern-matching captures

Pattern captures bind the names used in their case bodies.

```py
from dataclasses import dataclass


@dataclass
class Car:
    make: str
    model: str


def f():
    match Car("Toyota", "Corolla"):
        case Car("Toyota", model):
            print(model)
        case Car(make, "Corolla"):
            print(make)
```

A literal pattern does not bind `captured`, while capture, sequence, starred, and mapping patterns
do.

```py
def f(provided: int) -> int:
    match provided:
        case True:
            # snapshot: undefined-name
            return captured


def f(provided: int) -> int:
    match provided:
        case captured:
            return captured


def f(provided: int) -> int:
    match provided:
        case [captured, *_]:
            return captured


def f(provided: int) -> int:
    match provided:
        case [*captured]:
            return captured


def f(provided: int) -> int:
    match provided:
        case {**captured}:
            return captured
```

```snapshot
error[F821]: Undefined name `captured`
  --> src/mdtest_snippet.py:20:20
   |
20 |             return captured
   |                    ^^^^^^^^
```

## ExceptionGroup builtin

`ExceptionGroup` is a defined built-in exception.

```py
try:
    pass
except ExceptionGroup:
    pass
```

## Class-level comprehension iterator

A class comprehension can resolve the class attribute used in its first iterator.

```py
class Class:
    items = []

    if len(replacements := {item[1] for item in items}) > 1:
        pass
```

## Attributes of builtins

Accessing `__dict__` and its keys on built-in types does not introduce unresolved names.

```py
a = type({}).__dict__["fromkeys"]
b = dict.__dict__["fromkeys"]
assert a is b
```

## Normalized Unicode identifiers

Unicode identifiers are normalized with NFKC when bindings are resolved. An identifier with no
corresponding binding is still reported.

```py
𝒞 = 500
print(𝒞)
print(C + 𝒞)  # 2 references to the same variable due to NFKC normalization
print(C / 𝒞)
print(C == 𝑪 == 𝒞 == 𝓒 == 𝕮)

# snapshot: undefined-name
print(𝒟)
```

```snapshot
error[F821]: Undefined name `𝒟`
 --> src/mdtest_snippet.py:8:7
  |
8 | print(𝒟)
  |       ^
```

## __class__ in lambdas

A lambda defined inside a class can refer to `__class__`, including through a nested lambda.

```py
class C:
    f = lambda self: __class__


print(C().f().__name__)


class D:
    g = lambda self: lambda: __class__


print(D().g()().__name__)
```

A lambda outside a class has no implicit `__class__` binding. A class-local lambda can still refer
to an imported module.

```py
# snapshot: undefined-name
h = lambda: __class__

import uuid


class E:
    uuid = lambda: str(uuid.uuid4())
```

```snapshot
error[F821]: Undefined name `__class__`
  --> src/mdtest_snippet.py:14:13
   |
14 | h = lambda: __class__
   |             ^^^^^^^^^
```

## Bare annotations and closures

A bare local annotation does not assign a value, either in the local scope or for a closure reading
it.

```py
from __future__ import annotations

from typing import Callable


def demonstrate_bare_local_annotation():
    x: int
    # snapshot: undefined-name
    print(x)


def demonstrate_closure_without_nonlocal() -> Callable[[], int]:
    x: int

    def get_value() -> int:
        # snapshot: undefined-name
        return x

    return get_value
```

```snapshot
error[F821]: Undefined name `x`
 --> src/mdtest_snippet.py:9:11
  |
9 |     print(x)
  |           ^


error[F821]: Undefined name `x`
  --> src/mdtest_snippet.py:17:16
   |
17 |         return x
   |                ^
```

A `nonlocal` assignment can initialize the annotated name for the closure and its enclosing scope.

```py
def make_closure_pair() -> tuple[Callable[[], int], Callable[[int], None]]:
    x: int

    def get_value() -> int:
        return x

    def set_value(new_value: int) -> None:
        nonlocal x
        x = new_value

    return get_value, set_value


def demonstrate_nonlocal_rebinding_then_outer_read() -> int:
    x: int

    def set_value(new_value: int) -> None:
        nonlocal x
        x = new_value

    set_value(1)
    return x
```

## Deletion order in a stub

A stub can refer to a class or type alias before deleting that binding. Deleting it before use, or
referring to a name never defined, is reported.

```pyi
class MyClass: ...

def f(cls: MyClass) -> None: ...

del MyClass

_T = int
x: _T
del _T

class Base: ...
class Child(Base): ...

del Base

class EarlyDel: ...

del EarlyDel

# snapshot: undefined-name
def f2(cls: EarlyDel) -> None: ...

# snapshot: undefined-name
def g(x: Undefined) -> None: ...
```

```snapshot
error[F821]: Undefined name `EarlyDel`
  --> src/mdtest_snippet.pyi:21:13
   |
21 | def f2(cls: EarlyDel) -> None: ...
   |             ^^^^^^^^


error[F821]: Undefined name `Undefined`
  --> src/mdtest_snippet.pyi:24:10
   |
24 | def g(x: Undefined) -> None: ...
   |          ^^^^^^^^^
```
