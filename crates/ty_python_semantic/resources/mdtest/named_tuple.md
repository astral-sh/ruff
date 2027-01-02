# `NamedTuple`

`NamedTuple` is a type-safe way to define named tuples — a tuple where each field can be accessed by
name, and not just by its numeric position within the tuple:

## `typing.NamedTuple`

### Basics

```py
from typing import NamedTuple, Sequence
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of, is_assignable_to, reveal_mro

class Person(NamedTuple):
    id: int
    name: str
    age: int | None = None

alice = Person(1, "Alice", 42)
alice = Person(id=1, name="Alice", age=42)
bob = Person(2, "Bob")
bob = Person(id=2, name="Bob")

reveal_type(alice.id)  # revealed: int
reveal_type(alice.name)  # revealed: str
reveal_type(alice.age)  # revealed: int | None

# revealed: (<class 'Person'>, <class 'tuple[int, str, int | None]'>, <class 'Sequence[int | str | None]'>, <class 'Reversible[int | str | None]'>, <class 'Collection[int | str | None]'>, <class 'Iterable[int | str | None]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Person)

static_assert(is_subtype_of(Person, tuple[int, str, int | None]))
static_assert(is_subtype_of(Person, tuple[object, ...]))
static_assert(is_subtype_of(Person, Sequence[int | str | None]))
static_assert(is_subtype_of(Person, Sequence[object]))
static_assert(not is_assignable_to(Person, tuple[int, str, int]))
static_assert(not is_assignable_to(Person, tuple[int, str]))

reveal_type(len(alice))  # revealed: Literal[3]
reveal_type(bool(alice))  # revealed: Literal[True]

reveal_type(alice[0])  # revealed: int
reveal_type(alice[1])  # revealed: str
reveal_type(alice[2])  # revealed: int | None

# error: [index-out-of-bounds] "Index 3 is out of bounds for tuple `Person` with length 3"
reveal_type(alice[3])  # revealed: Unknown

reveal_type(alice[-1])  # revealed: int | None
reveal_type(alice[-2])  # revealed: str
reveal_type(alice[-3])  # revealed: int

# error: [index-out-of-bounds] "Index -4 is out of bounds for tuple `Person` with length 3"
reveal_type(alice[-4])  # revealed: Unknown

reveal_type(alice[1:])  # revealed: tuple[str, int | None]
reveal_type(alice[::-1])  # revealed: tuple[int | None, str, int]

alice_id, alice_name, alice_age = alice
reveal_type(alice_id)  # revealed: int
reveal_type(alice_name)  # revealed: str
reveal_type(alice_age)  # revealed: int | None

# error: [invalid-assignment] "Not enough values to unpack: Expected 4"
a, b, c, d = alice
# error: [invalid-assignment] "Too many values to unpack: Expected 2"
a, b = alice
*_, age = alice
reveal_type(age)  # revealed: int | None

# error: [missing-argument]
Person(3)

# error: [too-many-positional-arguments]
Person(3, "Eve", 99, "extra")

# error: [invalid-argument-type]
Person(id="3", name="Eve")

reveal_type(Person.id)  # revealed: property
reveal_type(Person.name)  # revealed: property
reveal_type(Person.age)  # revealed: property

# error: [invalid-assignment] "Cannot assign to read-only property `id` on object of type `Person`"
alice.id = 42
# error: [invalid-assignment]
bob.age = None
# error: [invalid-assignment]
del alice.id
```

Alternative functional syntax with a list of tuples:

```py
Person2 = NamedTuple("Person2", [("id", int), ("name", str)])
alice2 = Person2(1, "Alice")

# error: [missing-argument]
Person2(1)

reveal_type(alice2.id)  # revealed: int
reveal_type(alice2.name)  # revealed: str
```

Functional syntax with a tuple of tuples:

```py
Person3 = NamedTuple("Person3", (("id", int), ("name", str)))
alice3 = Person3(1, "Alice")

reveal_type(alice3.id)  # revealed: int
reveal_type(alice3.name)  # revealed: str
```

Functional syntax with a tuple of lists:

```py
Person4 = NamedTuple("Person4", (["id", int], ["name", str]))
alice4 = Person4(1, "Alice")

reveal_type(alice4.id)  # revealed: int
reveal_type(alice4.name)  # revealed: str
```

Functional syntax with a list of lists:

```py
Person5 = NamedTuple("Person5", [["id", int], ["name", str]])
alice5 = Person5(1, "Alice")

reveal_type(alice5.id)  # revealed: int
reveal_type(alice5.name)  # revealed: str
```

### Union of recursive named tuples

```py
from __future__ import annotations

from typing import NamedTuple, TypeAlias

class Negation(NamedTuple):
    child: Expression

class Group(NamedTuple):
    children: tuple[Expression, ...]

Expression: TypeAlias = Negation | Group | str

def _(group: Group):
    reveal_type(group[0])  # revealed: tuple[Negation | Group | str, ...]
```

### Union containing a subclass of a recursive named tuple

```py
from __future__ import annotations

from typing import NamedTuple, TypeAlias

class Negation(NamedTuple):
    child: Expression

class Group(NamedTuple):
    children: tuple[Expression, ...]

class Subgroup(Group): ...

Expression: TypeAlias = Negation | Subgroup | str

def _(group: Subgroup):
    reveal_type(group[0])  # revealed: tuple[Negation | Subgroup | str, ...]
```

### Recursive fields with a wide union

Two named tuples can share a field type that refers back to both of them. The repeated `int` members
exercise normalization of a wide union. Both fields must retain `Leaf`.

```py
from typing import NamedTuple, Union
from typing_extensions import assert_type

class Leaf(NamedTuple):
    value: "Metadata"

class Closure(NamedTuple):
    entries: Union[int, Leaf, int, int, int, int, int, int]

class Partial(NamedTuple):
    entries: Union[int, Leaf, int, int, int, int, int, int]

Metadata = Closure | Partial

def check(closure: Closure, partial: Partial) -> None:
    assert_type(closure.entries, int | Leaf)
    assert_type(partial.entries, int | Leaf)
```

### Recursive fields with a shared union prefix

Resolving the first eight members leads back to both fields through `Leaf`. Each field retains
`Leaf` and its own final member.

```py
from typing import NamedTuple, Union

class Leaf(NamedTuple):
    value: "Metadata"

class Closure(NamedTuple):
    entries: Union[int, Leaf, str, bytes, range, bytearray, Exception, memoryview, list[int]]

class Partial(NamedTuple):
    entries: Union[int, Leaf, str, bytes, range, bytearray, Exception, memoryview, set[int]]

Metadata = Closure | Partial

def check(closure: Closure, partial: Partial) -> None:
    # revealed: int | Leaf | str | bytes | range | bytearray | Exception | memoryview[Any] | list[int]
    reveal_type(closure.entries)
    # revealed: int | Leaf | str | bytes | range | bytearray | Exception | memoryview[Any] | set[int]
    reveal_type(partial.entries)
```

### Explicit dataclass-transform metaclass

`models.pyi`:

```pyi
from typing import dataclass_transform

@dataclass_transform()
class RecordMeta(type): ...
```

```py
from dataclasses import fields
from typing import NamedTuple
from models import RecordMeta

# TODO: Report the metaclass conflict that makes this class definition raise TypeError.
class Point(NamedTuple, metaclass=RecordMeta):
    x: int

fields(Point)
```

### Fields declared in stubs

An annotation-only field in a stub remains a required constructor argument. An explicit ellipsis
assignment represents a default and makes its field optional.

`records.pyi`:

```pyi
from typing import NamedTuple

class Record(NamedTuple):
    required: int
    optional: str = ...
```

The generated constructor requires the first field but permits omitting the second:

```py
from records import Record

reveal_type(Record.__new__)  # revealed: [Self](_cls: type[Self], required: int, optional: str = ...) -> Self

Record(1)
Record(1, "value")
Record()  # error: [missing-argument]
```

### Name mismatch diagnostics

The assigned variable name should match the `typename` argument:

```py
from typing import NamedTuple
from ty_extensions._internal import is_subtype_of

# snapshot: mismatched-namedtuple-name
Mismatch = NamedTuple("WrongName", [("x", int)])
reveal_type(Mismatch)  # revealed: <class 'WrongName'>
reveal_type(is_subtype_of(Mismatch, tuple[int]))  # revealed: ConstraintSet[Literal[True]]
```

```snapshot
info[mismatched-namedtuple-name]: The name passed to `NamedTuple` must match the variable it is assigned to
 --> src/mdtest_snippet.py:5:23
  |
5 | Mismatch = NamedTuple("WrongName", [("x", int)])
  |                       ^^^^^^^^^^^ Expected "Mismatch", got "WrongName"
help: Use `"Mismatch"` as the name
  |
4 | # snapshot: mismatched-namedtuple-name
  - Mismatch = NamedTuple("WrongName", [("x", int)])
5 + Mismatch = NamedTuple("Mismatch", [("x", int)])
6 | reveal_type(Mismatch)  # revealed: <class 'WrongName'>
  |
note: This is an unsafe fix and may change runtime behavior
```

### Name comparison through type aliases

The name comparison follows a type alias to a single string literal. The rule is meant to spot
simple, obvious typos. It allows names of type `str` so callers can still construct named tuples
dynamically when that's desirable. If the name argument has a union of string literals as its type,
the caller is likely doing the same thing.

```toml
[environment]
python-version = "3.12"
```

```py
from collections import namedtuple
from typing import Literal, NamedTuple

type VectorName = Literal["Vector"]
type PointNames = Literal["Vector", "Coordinate"]

def fixed_name(name: VectorName) -> None:
    # error: [mismatched-namedtuple-name] "Expected "Point", got "Vector""
    Point = NamedTuple(name, [("x", int)])
    # error: [mismatched-namedtuple-name] "Expected "Point", got "Vector""
    Point = namedtuple(typename=name, field_names="x")

def choose_name(name: Literal["Vector", "Coordinate"], aliased_name: PointNames) -> None:
    Point = NamedTuple(name, [("x", int)])  # ok
    Point = NamedTuple(aliased_name, [("x", int)])  # ok
    Point = namedtuple(typename=name, field_names="x")  # ok
    Point = namedtuple(typename=aliased_name, field_names="x")  # ok
```

### Invalid literal names

Both factories reject names that are keywords or invalid identifiers. An invalid name is reported by
`invalid-named-tuple` even when the name mismatch rule is enabled.

```py
from collections import namedtuple
from typing import NamedTuple

# error: [invalid-named-tuple] "Type name "not valid" in `NamedTuple()` is not a valid Python identifier"
Spaced = NamedTuple("not valid", [("x", int)])

# error: [invalid-named-tuple] "Type name "class" in `namedtuple()` cannot be a Python keyword"
Keyword = namedtuple(typename="class", field_names="x", rename=True)

# Soft keywords are valid type names.
match = namedtuple("match", "x")  # ok
```

Python normalizes the fullwidth identifier `ｃｌａｓｓ` to `class`. Since `namedtuple` rejects `"class"`
as a type name, ty reports the mismatch without suggesting a replacement.

```py
ｃｌａｓｓ = namedtuple("Record", [])  # snapshot: mismatched-namedtuple-name
```

```snapshot
info[mismatched-namedtuple-name]: The name passed to `namedtuple` must match the variable it is assigned to
  --> src/mdtest_snippet.py:12:20
   |
12 | ｃｌａｓｓ = namedtuple("Record", [])  # snapshot: mismatched-namedtuple-name
   |                         ^^^^^^^^ Expected "class", got "Record"
```

### Functional syntax with string annotations

String annotations (forward references) are properly evaluated to types:

```py
from typing import NamedTuple

Point = NamedTuple("Point", [("x", "int"), ("y", "int")])
p = Point(1, 2)

reveal_type(p.x)  # revealed: int
reveal_type(p.y)  # revealed: int
```

Recursive references in functional syntax are supported:

```py
from typing import NamedTuple

Node = NamedTuple("Node", [("value", int), ("next", "Node | None")])
n = Node(1, None)

reveal_type(n.value)  # revealed: int
reveal_type(n.next)  # revealed: Node | None

A = NamedTuple("A", [("x", "B | None")])
B = NamedTuple("B", [("x", "C")])
C = NamedTuple("C", [("x", A)])

a = A(x=B(x=C(x=A(x=None))))

reveal_type(a.x)  # revealed: B | None

if a.x:
    reveal_type(a.x.x)  # revealed: C
    reveal_type(a.x.x.x)  # revealed: A
    reveal_type(a.x.x.x.x)  # revealed: B | None

A(x=42)  # error: [invalid-argument-type]

# error: [invalid-argument-type]
# error: [missing-argument]
A(x=C())

# error: [invalid-argument-type]
A(x=C(x=A(x=None)))
```

### Functional syntax as base class (dangling call)

When `NamedTuple` is used directly as a base class without being assigned to a variable first, it's
a "dangling call". The types are still properly inferred:

```py
from typing import NamedTuple

class Point(NamedTuple("Point", [("x", int), ("y", int)])):
    def magnitude(self) -> float:
        return (self.x**2 + self.y**2) ** 0.5

p = Point(3, 4)
reveal_type(p.x)  # revealed: int
reveal_type(p.y)  # revealed: int
reveal_type(p.magnitude())  # revealed: float
```

String annotations in dangling calls work correctly for forward references to classes defined in the
same scope. This allows recursive types:

```py
from typing import NamedTuple

class Node(NamedTuple("Node", [("value", int), ("next", "Node | None")])):
    pass

n = Node(1, None)
reveal_type(n.value)  # revealed: int
reveal_type(n.next)  # revealed: Node | None

class A(NamedTuple("A", [("x", "B | None")])): ...
class B(NamedTuple("B", [("x", "C")])): ...
class C(NamedTuple("C", [("x", "A")])): ...

reveal_type(A(x=B(x=C(x=A(x=None)))))  # revealed: A

# error: [invalid-argument-type] "Argument is incorrect: Expected `B | None`, found `C`"
# error: [missing-argument] "No argument provided for required parameter `x`"
A(x=C())

# error: [invalid-argument-type] "Argument is incorrect: Expected `B | None`, found `C`"
A(x=C(x=A(x=None)))
```

Note that the string annotation must reference a name that exists in scope. References to the
internal NamedTuple name (if different from the class name) won't work:

```py
from typing import NamedTuple

# The string "X" in "next"'s type refers to the internal name, not "BadNode", so it won't resolve:
#
# error: [unresolved-reference] "Name `X` used when not defined"
class BadNode(NamedTuple("X", [("value", int), ("next", "X | None")])):
    pass

n = BadNode(1, None)
reveal_type(n.value)  # revealed: int
# X is not in scope, so it resolves to Unknown; None is correctly resolved
reveal_type(n.next)  # revealed: Unknown | None
```

Dangling calls cannot contain other dangling calls; that's an invalid type form:

```py
from ty_extensions._internal import reveal_mro

# error: [invalid-type-form]
class A(NamedTuple("B", [("x", NamedTuple("C", [("x", "A | None")]))])):
    pass

# revealed: (<class 'A'>, <class 'B'>, <class 'tuple[Unknown]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(A)
```

### Functional syntax with variable name

When the typename is passed via a variable, we can extract it from the inferred literal string type:

```py
from typing import NamedTuple

name = "Person"
Person = NamedTuple(name, [("id", int), ("name", str)])

p = Person(1, "Alice")
reveal_type(p.id)  # revealed: int
reveal_type(p.name)  # revealed: str
```

### Class names of type `str`

ty skips the name comparison for both `NamedTuple` and `namedtuple` when the `typename` argument has
type `str`.

```py
from collections import namedtuple
from typing import NamedTuple

def f(name: str) -> None:
    Record = NamedTuple(name, [("value", int)])  # ok
    Row = namedtuple(name, ["value"])  # ok
```

### Functional syntax with tuple variable fields

When fields are passed via a tuple variable, we can extract the literal field names and types from
the inferred tuple type:

```py
from typing import NamedTuple
from ty_extensions._internal import reveal_mro

fields = (("host", str), ("port", int))
Url = NamedTuple("Url", fields)

url = Url("localhost", 8080)
reveal_type(url.host)  # revealed: str
reveal_type(url.port)  # revealed: int
Url("localhost", "8080")  # error: [invalid-argument-type]

# revealed: (<class 'Url'>, <class 'tuple[str, int]'>, <class 'Sequence[str | int]'>, <class 'Reversible[str | int]'>, <class 'Collection[str | int]'>, <class 'Iterable[str | int]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Url)

host, port = url
reveal_type(host)  # revealed: str
reveal_type(port)  # revealed: int

(only_one,) = url  # error: [invalid-assignment]
a, b, c = url  # error: [invalid-assignment]

reveal_type(url[0])  # revealed: str
reveal_type(url[1])  # revealed: int

# error: [index-out-of-bounds]
reveal_type(url[2])  # revealed: Unknown
```

The same tuple variable can hold a different set of fields at a later call:

```py
fields = (("items", list[int]), ("mapping", dict[str, bool]))
Container = NamedTuple("Container", fields)
container = Container([1, 2, 3], {"a": True})
reveal_type(container.items)  # revealed: list[int]
reveal_type(container.mapping)  # revealed: dict[str, bool]
```

### Functional syntax with type aliases describing the fields

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Literal, NamedTuple
from ty_extensions._internal import TypeOf

type FieldName = Literal["count"]
type Field = tuple[FieldName, TypeOf[int]]
type Fields = tuple[Field]

def f(fields: Fields):
    Record = NamedTuple("Record", fields)
    reveal_type(Record(count=1).count)  # revealed: int
```

An alias for a literal field name also works in an inline field list:

```py
def g(name: FieldName):
    Record = NamedTuple("Record", [(name, int)])
    reveal_type(Record(count=1).count)  # revealed: int
```

### Functional syntax with invalid fields in a tuple variable

```py
from typing import NamedTuple

invalid_fields = (("x", 42),)  # 42 is not a valid type
# error: [invalid-named-tuple] "Cannot determine the type of field `x` from `Literal[42]`"
InvalidNT = NamedTuple("InvalidNT", invalid_fields)
reveal_type(InvalidNT)  # revealed: <class 'InvalidNT'>

duplicate_fields = (("x", int), ("x", str))
# error: [invalid-named-tuple] "Duplicate field name `x` in `NamedTuple()`"
Duplicate = NamedTuple("Duplicate", duplicate_fields)

def mixed(name: str):
    # The malformed pair takes precedence over the earlier unknown field name.
    fields = ((name, int), ("missing_type",))
    # error: [invalid-named-tuple] "Expected a `(name, type)` pair for each field"
    Indirect = NamedTuple("Indirect", fields)
```

### Functional syntax with indeterminate fields in a tuple variable

The name of the only field is unknown, but its annotation is `int`. ty infers `tuple[int]` as the
base class, so it can check indexing. ty infers `Unknown` for `record.x` because it cannot tell
whether `x` names the field.

```py
from typing import NamedTuple
from ty_extensions._internal import reveal_mro

def make_record(name: str):
    fields = ((name, int),)
    Record = NamedTuple("Record", fields)  # error: [non-literal-named-tuple-fields]
    # revealed: (<class 'Record'>, <class 'tuple[int]'>, <class 'Sequence[int]'>, <class 'Reversible[int]'>, <class 'Collection[int]'>, <class 'Iterable[int]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(Record)
    record = Record(1)
    reveal_type(record.x)  # revealed: Unknown
    reveal_type(record[0])  # revealed: int
    record[1]  # error: [index-out-of-bounds]
```

A string in an indirect field definition could be a forward reference. ty warns and uses `Unknown`
for the field type without interpreting the string as an annotation. Since `x` is the only field, ty
can diagnose access to `y`.

```py
NAME = "int"
fields = (("x", NAME),)
# error: [non-literal-named-tuple-fields] "Cannot determine the type of field `x` from `Literal["int"]`"
Indirect = NamedTuple("Indirect", fields)
# revealed: (<class 'Indirect'>, <class 'tuple[Unknown]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Indirect)
reveal_type(Indirect(1).x)  # revealed: Unknown
reveal_type(Indirect(1)[0])  # revealed: Unknown
Indirect(1).y  # error: [missing-attribute]
```

### Computed field pairs and names

ty can infer a field from a tuple variable inside a literal field list if the tuple's type
identifies both the name and the annotation.

```py
from typing import NamedTuple
from ty_extensions._internal import reveal_mro

pair = ("x", int)
Point = NamedTuple("Point", [pair])
reveal_type(Point(1).x)  # revealed: int
```

If the field name has type `str` with no known literal value, ty warns. When ty can determine the
field count, it keeps one position per field in the tuple base, even if a pair is invalid. Each
position has the declared field type if ty can determine it, or `Unknown` otherwise.

```py
def make_record(field: tuple[str, type], name: str):
    Record = NamedTuple("Record", [field])  # error: [non-literal-named-tuple-fields]
    # revealed: (<class 'Record'>, <class 'tuple[Unknown]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(Record)
    reveal_type(Record(1).x)  # revealed: Unknown

    Named = NamedTuple("Named", [(name, int)])  # error: [non-literal-named-tuple-fields]
    # revealed: (<class 'Named'>, <class 'tuple[int]'>, <class 'Sequence[int]'>, <class 'Reversible[int]'>, <class 'Collection[int]'>, <class 'Iterable[int]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(Named)
    reveal_type(Named(1).x)  # revealed: Unknown
```

Unpacking a list variable leaves the field count unknown. An attribute such as `x` could name one of
the unpacked fields. An explicit field after the unpacking has a known name, type, and position from
the end of the tuple. ty checks its type in constructor calls whether the caller passes it
positionally or by keyword.

```py
def unpack_fields(fields: list[tuple[str, type]], field: tuple[str, type]):
    Many = NamedTuple("Many", [*fields])  # error: [non-literal-named-tuple-fields]
    # revealed: (<class 'Many'>, <class 'tuple[Unknown, ...]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(Many)
    reveal_type(Many(1).x)  # revealed: Unknown

    WithLast = NamedTuple("WithLast", [*fields, ("last", bytes)])  # error: [non-literal-named-tuple-fields]
    # revealed: (<class 'WithLast'>, <class 'tuple[*tuple[Unknown, ...], bytes]'>, <class 'Sequence[Unknown | bytes]'>, <class 'Reversible[Unknown | bytes]'>, <class 'Collection[Unknown | bytes]'>, <class 'Iterable[Unknown | bytes]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(WithLast)

    # revealed: Overload[[Self](_cls: type[Self], *args: Unknown, bytes, /) -> Self, [Self](_cls: type[Self], *args: Unknown, last: bytes, **kwargs: Unknown) -> Self]
    reveal_type(WithLast.__new__)
    WithLast(1, "wrong")  # error: [invalid-argument-type] "Expected `bytes`"
    WithLast(1, last="wrong")  # error: [invalid-argument-type] "Expected `bytes`"
    WithLast(last=b"")  # ok
    WithLast(1, other=2, last=b"")  # ok

    record = WithLast(1, b"")
    reveal_type(record.x)  # revealed: Unknown
    reveal_type(record.last)  # revealed: bytes
    reveal_type(record[-1])  # revealed: bytes

    # The caller can pass the first explicit field positionally and the second by keyword.
    Packet = NamedTuple("Packet", [*fields, ("count", int), ("last", bytes)])  # error: [non-literal-named-tuple-fields]
    Packet("header", 2, last=b"")  # ok
    Packet("header", "wrong", last=b"")  # error: [invalid-argument-type] "Expected `int`"

    # Unpacking within a single pair still gives one field.
    One = NamedTuple("One", [(*field,)])  # error: [non-literal-named-tuple-fields]
    # revealed: (<class 'One'>, <class 'tuple[Unknown]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(One)
    reveal_type(One(1).x)  # revealed: Unknown

    # Unpacking `field` and appending `int` gives three items.
    Triple = NamedTuple("Triple", [[*field, int]])  # error: [invalid-named-tuple]
    # revealed: (<class 'Triple'>, <class 'tuple[Unknown]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(Triple)
    reveal_type(Triple(1).x)  # revealed: Unknown

    # When unpacking a list literal, ty can still tell that the nested list has only one item.
    #
    # error: [invalid-named-tuple] "Expected a `(name, type)` pair for each field"
    Unpacked = NamedTuple("Unpacked", [*[field, ["missing_type"]], ("last", bytes)])
    reveal_type(Unpacked(1, 2, b"").last)  # revealed: bytes
```

A fixed-length tuple of pairs contributes one position per pair when unpacked into a field list. ty
can look up `middle` and `last` by name even though the first name is unknown. The indirect string
annotation gives `middle` the type `Unknown`. Since `other` could name the first field, ty accepts
`record.other` and infers `Unknown` for it.

```py
def fixed_unpack(name: str):
    fields = ((name, int), ("middle", "str"))
    Record = NamedTuple("Record", [*fields, ("last", bytes)])  # error: [non-literal-named-tuple-fields]
    # revealed: (<class 'Record'>, <class 'tuple[int, Unknown, bytes]'>, <class 'Sequence[int | Unknown | bytes]'>, <class 'Reversible[int | Unknown | bytes]'>, <class 'Collection[int | Unknown | bytes]'>, <class 'Iterable[int | Unknown | bytes]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(Record)

    # revealed: Overload[[Self](_cls: type[Self], int, /, middle: Unknown, last: bytes) -> Self, [Self](_cls: type[Self], *, middle: Unknown, last: bytes, **kwargs: int) -> Self]
    reveal_type(Record.__new__)
    Record(1, "text", "wrong")  # error: [invalid-argument-type] "Expected `bytes`"
    Record(1, "text", last="wrong")  # error: [invalid-argument-type] "Expected `bytes`"
    Record(1, last=b"", middle="text")  # ok

    # `first` could name the first field, whose annotation is `int`.
    Record(first=1, middle="text", last=b"")  # ok
    Record(first="wrong", middle="text", last=b"")  # error: [invalid-argument-type] "Expected `int`"

    record = Record(1, "text", b"")
    reveal_type(record.last)  # revealed: bytes
    reveal_type(record.middle)  # revealed: Unknown
    reveal_type(record.other)  # revealed: Unknown

    first, middle, last = record
    reveal_type(first)  # revealed: int
    reveal_type(middle)  # revealed: Unknown
    reveal_type(last)  # revealed: bytes
```

A pair with the wrong number of items or a non-string name is invalid.

```py
def invalid(field: tuple[str, type, type], name: int):
    Triple = NamedTuple("Triple", [field])  # error: [invalid-named-tuple]
    # revealed: (<class 'Triple'>, <class 'tuple[Unknown]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(Triple)
    reveal_type(Triple(1).x)  # revealed: Unknown

    Numbered = NamedTuple("Numbered", [(name, int)])  # error: [invalid-named-tuple]
    # revealed: (<class 'Numbered'>, <class 'tuple[int]'>, <class 'Sequence[int]'>, <class 'Reversible[int]'>, <class 'Collection[int]'>, <class 'Iterable[int]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(Numbered)
    reveal_type(Numbered(1).x)  # revealed: Unknown
```

An invalid pair still triggers an error when an earlier field name is unknown, or when only one
member of a union has the wrong length.

```py
def mixed(name: str, field: tuple[str, type] | tuple[str]):
    Invalid = NamedTuple("Invalid", [(name, int), ("missing_type",)])  # error: [invalid-named-tuple]
    # revealed: (<class 'Invalid'>, <class 'tuple[int, Unknown]'>, <class 'Sequence[int | Unknown]'>, <class 'Reversible[int | Unknown]'>, <class 'Collection[int | Unknown]'>, <class 'Iterable[int | Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(Invalid)
    reveal_type(Invalid(1, 2).missing_type)  # revealed: Unknown

    MaybeShort = NamedTuple("MaybeShort", [field])  # error: [invalid-named-tuple]
    # revealed: (<class 'MaybeShort'>, <class 'tuple[Unknown]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(MaybeShort)
    reveal_type(MaybeShort(1).x)  # revealed: Unknown
```

A `list[str | type]` could contain `["host", str]`. A `list[int]` cannot supply a field name or an
annotation, regardless of its length.

```py
def list_pair(field: list[str | type], numbers: list[int]):
    Record = NamedTuple("Record", [field])  # error: [non-literal-named-tuple-fields]
    # revealed: (<class 'Record'>, <class 'tuple[Unknown]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(Record)
    reveal_type(Record("localhost").host)  # revealed: Unknown

    Invalid = NamedTuple("Invalid", [numbers])  # error: [invalid-named-tuple]
    # revealed: (<class 'Invalid'>, <class 'tuple[Unknown]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
    reveal_mro(Invalid)
    reveal_type(Invalid(1).host)  # revealed: Unknown
```

Python can unpack `"id"` into the field name `"i"` and the string annotation `"d"`. Here `d` names
`int`, so the string can serve as a forward reference. ty warns because it expects an explicit pair.

```py
d = int
Record = NamedTuple("Record", ["id"])  # error: [non-literal-named-tuple-fields]
```

### Functional syntax with Final variable field names

When field names are `Final` variables, they resolve to their literal string values:

```py
from typing import Final, NamedTuple

X: Final = "x"
Y: Final = "y"
N = NamedTuple("N", [(X, int), (Y, int)])

reveal_type(N(x=3, y=4).x)  # revealed: int
reveal_type(N(x=3, y=4).y)  # revealed: int

# error: [invalid-argument-type]
# error: [invalid-argument-type]
N(x="", y="")
```

### Functional syntax with variadic tuple fields

A tuple passed through a variable can have a known first field and a variable number of additional
fields.

```toml
[environment]
python-version = "3.11"
```

```py
from typing import NamedTuple
from ty_extensions._internal import reveal_mro

def more_fields() -> tuple[tuple[str, type], ...]:
    return (("y", str),)

fields = (("x", int), *more_fields())
# snapshot
NT = NamedTuple("NT", fields)
```

```snapshot
warning[non-literal-named-tuple-fields]: Cannot determine the fields of `NamedTuple()` statically
 --> src/mdtest_snippet.py:9:23
  |
9 | NT = NamedTuple("NT", fields)
  |                       ^^^^^^ Cannot determine the number of fields
```

ty infers `int` for the first field and for `record.x`. The return type of `more_fields` leaves the
remaining names and annotations unknown.

```py
reveal_type(NT)  # revealed: <class 'NT'>
# revealed: (<class 'NT'>, <class 'tuple[int, *tuple[Unknown, ...]]'>, <class 'Sequence[int | Unknown]'>, <class 'Reversible[int | Unknown]'>, <class 'Collection[int | Unknown]'>, <class 'Iterable[int | Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(NT)
record = NT(1, "a")
reveal_type(record.x)  # revealed: int
reveal_type(record.y)  # revealed: Unknown
x, y = record
reveal_type(x)  # revealed: int
reveal_type(y)  # revealed: Unknown
```

`collections.namedtuple` takes field names without annotations. Field access yields `Any` when the
names come from a variadic tuple.

```py
import collections
from ty_extensions._internal import reveal_mro

def get_field_names() -> tuple[str, *tuple[str, ...]]:
    return ("x", "y")

field_names = get_field_names()
NT = collections.namedtuple("NT", field_names)

# Fields are unknown, so attribute access returns Any and MRO has Unknown tuple.
reveal_type(NT)  # revealed: <class 'NT'>
# revealed: (<class 'NT'>, <class 'tuple[Unknown, ...]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(NT)
reveal_type(NT(1, 2).x)  # revealed: Any
```

### Class inheriting from functional NamedTuple

Classes can inherit from functional namedtuples. The constructor parameters and field types are
properly inherited:

```py
from typing import NamedTuple
from ty_extensions._internal import reveal_mro

class Url(NamedTuple("Url", [("host", str), ("path", str)])):
    pass

reveal_type(Url)  # revealed: <class 'Url'>
# revealed: (<class 'mdtest_snippet.Url @ src/mdtest_snippet.py:4:7'>, <class 'mdtest_snippet.Url @ src/mdtest_snippet.py:4:11'>, <class 'tuple[str, str]'>, <class 'Sequence[str]'>, <class 'Reversible[str]'>, <class 'Collection[str]'>, <class 'Iterable[str]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Url)
reveal_type(Url.__new__)  # revealed: [Self](_cls: type[Self], host: str, path: str) -> Self

# Constructor works with the inherited fields.
url = Url("example.com", "/path")
reveal_type(url)  # revealed: Url
reveal_type(url.host)  # revealed: str
reveal_type(url.path)  # revealed: str

# Error handling works correctly.
# error: [missing-argument]
Url("example.com")

# error: [too-many-positional-arguments]
Url("example.com", "/path", "extra")
```

Subclasses can add methods that use inherited fields:

```py
from typing import NamedTuple
from typing_extensions import Self

class Url(NamedTuple("Url", [("host", str), ("port", int)])):
    def with_port(self, port: int) -> Self:
        reveal_type(self.host)  # revealed: str
        reveal_type(self.port)  # revealed: int
        return self._replace(port=port)

url = Url("localhost", 8080)
reveal_type(url.with_port(9000))  # revealed: Url
```

For `class Foo(namedtuple("Foo", ...)): ...`, the inner call creates a namedtuple class, but the
outer class is just a regular class inheriting from it. This is equivalent to:

```py
class _Foo(NamedTuple): ...
class Foo(_Foo):  # Regular class, not a namedtuple
    ...
```

Because the outer class is not itself a namedtuple, it can use `super()` and override `__new__`:

```py
from collections import namedtuple
from typing import NamedTuple

class ExtType(namedtuple("ExtType", "code data")):
    """Override __new__ to add validation."""

    def __new__(cls, code, data):
        if not isinstance(code, int):
            raise TypeError("code must be int")
        return super().__new__(cls, code, data)

class Url(NamedTuple("Url", [("host", str), ("path", str)])):
    """Override __new__ to normalize the path."""

    def __new__(cls, host, path):
        if path and not path.startswith("/"):
            path = "/" + path
        return super().__new__(cls, host, path)

# Both work correctly.
ext = ExtType(42, b"hello")
reveal_type(ext)  # revealed: ExtType

url = Url("example.com", "path")
reveal_type(url)  # revealed: Url
```

### Functional syntax with list variable fields

The inferred type of the list below tells ty that each field annotation is `str` or `int`, so the
constructor checks each argument against `str | int`. The list's type loses the individual field
names, so field access returns `Unknown`.

```py
from typing import NamedTuple
from typing_extensions import Self

fields = [("host", str), ("port", int)]

# error: [non-literal-named-tuple-fields]
class Url(NamedTuple("Url", fields)):
    def with_port(self, port: int) -> Self:
        reveal_type(self.host)  # revealed: Unknown
        reveal_type(self.port)  # revealed: Unknown
        reveal_type(self.unknown)  # revealed: Unknown
        return self._replace(port=port)

Url(host="localhost", port=80)  # ok
Url(host=b"localhost", port=80)  # error: [invalid-argument-type] "Expected `str | int`"
```

When `collections.namedtuple` receives a dynamically computed string of field names, the constructor
uses a gradual signature that accepts arbitrary keyword arguments.

```py
import collections
from ty_extensions._internal import reveal_mro

CheckerConfig = ["duration", "video_fps", "audio_sample_rate"]
GroundTruth = collections.namedtuple("GroundTruth", " ".join(CheckerConfig))

# No error - fields are unknown, so any keyword arguments are accepted
config = GroundTruth(duration=0, video_fps=30, audio_sample_rate=44100)
reveal_type(config)  # revealed: GroundTruth
reveal_type(config.duration)  # revealed: Any

# Namedtuples with unknown fields inherit from tuple[Unknown, ...] to avoid false positives.
# revealed: (<class 'GroundTruth'>, <class 'tuple[Unknown, ...]'>, <class 'Sequence[Unknown]'>, <class 'Reversible[Unknown]'>, <class 'Collection[Unknown]'>, <class 'Iterable[Unknown]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(GroundTruth)

# No index-out-of-bounds error since the tuple length is unknown.
reveal_type(config[0])  # revealed: Unknown
reveal_type(config[100])  # revealed: Unknown
```

### Functional syntax signature validation

The `collections.namedtuple` function accepts `str | Iterable[str]` for `field_names`:

```py
import collections
from ty_extensions._internal import reveal_mro

# String field names (space-separated)
Point1 = collections.namedtuple("Point1", "x y")
reveal_type(Point1)  # revealed: <class 'Point1'>
# revealed: (<class 'Point1'>, <class 'tuple[Any, Any]'>, <class 'Sequence[Any]'>, <class 'Reversible[Any]'>, <class 'Collection[Any]'>, <class 'Iterable[Any]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Point1)

# String field names with multiple spaces
Point1a = collections.namedtuple("Point1a", "x       y")
reveal_type(Point1a)  # revealed: <class 'Point1a'>
# revealed: (<class 'Point1a'>, <class 'tuple[Any, Any]'>, <class 'Sequence[Any]'>, <class 'Reversible[Any]'>, <class 'Collection[Any]'>, <class 'Iterable[Any]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Point1a)

# String field names (comma-separated also works at runtime)
Point2 = collections.namedtuple("Point2", "x, y")
reveal_type(Point2)  # revealed: <class 'Point2'>
# revealed: (<class 'Point2'>, <class 'tuple[Any, Any]'>, <class 'Sequence[Any]'>, <class 'Reversible[Any]'>, <class 'Collection[Any]'>, <class 'Iterable[Any]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Point2)

# List of strings
Point3 = collections.namedtuple("Point3", ["x", "y"])
reveal_type(Point3)  # revealed: <class 'Point3'>
# revealed: (<class 'Point3'>, <class 'tuple[Any, Any]'>, <class 'Sequence[Any]'>, <class 'Reversible[Any]'>, <class 'Collection[Any]'>, <class 'Iterable[Any]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Point3)

# Tuple of strings
Point4 = collections.namedtuple("Point4", ("x", "y"))
reveal_type(Point4)  # revealed: <class 'Point4'>
# revealed: (<class 'Point4'>, <class 'tuple[Any, Any]'>, <class 'Sequence[Any]'>, <class 'Reversible[Any]'>, <class 'Collection[Any]'>, <class 'Iterable[Any]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Point4)
# Invalid: integer is not a valid typename
# error: [invalid-argument-type]
Invalid = collections.namedtuple(123, ["x", "y"])
reveal_type(Invalid)  # revealed: <class '<unknown>'>
# revealed: (<class '<unknown>'>, <class 'tuple[Any, Any]'>, <class 'Sequence[Any]'>, <class 'Reversible[Any]'>, <class 'Collection[Any]'>, <class 'Iterable[Any]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Invalid)

# Invalid: too many positional arguments
# error: [too-many-positional-arguments] "Too many positional arguments to function `namedtuple`: expected 2, got 4"
TooMany = collections.namedtuple("TooMany", "x", "y", "z")
reveal_type(TooMany)  # revealed: <class 'TooMany'>
```

The `typing.NamedTuple` function accepts `Iterable[tuple[str, Any]]` for `fields`:

```py
from typing import NamedTuple

# List of tuples
Person1 = NamedTuple("Person1", [("name", str), ("age", int)])
reveal_type(Person1)  # revealed: <class 'Person1'>

# Tuple of tuples
Person2 = NamedTuple("Person2", (("name", str), ("age", int)))
reveal_type(Person2)  # revealed: <class 'Person2'>

# Invalid: integer is not a valid typename
# error: [invalid-argument-type]
NamedTuple(123, [("name", str)])

# Invalid: too many positional arguments
# error: [too-many-positional-arguments] "Too many positional arguments to function `NamedTuple`: expected 2, got 4"
TooMany = NamedTuple("TooMany", [("x", int)], "extra", "args")
reveal_type(TooMany)  # revealed: <class 'TooMany'>
```

### Keyword arguments for `collections.namedtuple`

The `collections.namedtuple` function accepts `typename` and `field_names` as keyword arguments, as
well as `rename`, `defaults`, and `module`:

```py
import collections
from ty_extensions._internal import reveal_mro

# Both `typename` and `field_names` can be passed as keyword arguments
NT1 = collections.namedtuple(typename="NT1", field_names="x y")
reveal_type(NT1)  # revealed: <class 'NT1'>
# revealed: (<class 'NT1'>, <class 'tuple[Any, Any]'>, <class 'Sequence[Any]'>, <class 'Reversible[Any]'>, <class 'Collection[Any]'>, <class 'Iterable[Any]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(NT1)

nt1 = NT1(1, 2)
reveal_type(nt1.x)  # revealed: Any
reveal_type(nt1.y)  # revealed: Any

# Only `field_names` as keyword argument
NT2 = collections.namedtuple("NT2", field_names=["a", "b", "c"])
reveal_type(NT2)  # revealed: <class 'NT2'>
# revealed: (<class 'NT2'>, <class 'tuple[Any, Any, Any]'>, <class 'Sequence[Any]'>, <class 'Reversible[Any]'>, <class 'Collection[Any]'>, <class 'Iterable[Any]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(NT2)

nt2 = NT2(1, 2, 3)
reveal_type(nt2.a)  # revealed: Any
reveal_type(nt2.b)  # revealed: Any
reveal_type(nt2.c)  # revealed: Any

field_names = ("left", "right")
NT2Starred = collections.namedtuple("NT2Starred", field_names=[*field_names])
reveal_type(NT2Starred)  # revealed: <class 'NT2Starred'>
nt2_starred = NT2Starred(1, 2)
reveal_type(nt2_starred.left)  # revealed: Any
reveal_type(nt2_starred.right)  # revealed: Any

# Keyword arguments can be combined with other kwargs like `defaults`
NT3 = collections.namedtuple(typename="NT3", field_names="x y z", defaults=[None])
reveal_type(NT3)  # revealed: <class 'NT3'>
reveal_type(NT3.__new__)  # revealed: [Self](_cls: type[Self], x: Any, y: Any, z: Any = None) -> Self

nt3 = NT3(1, 2)
reveal_type(nt3.z)  # revealed: Any

# Passing the same argument positionally and as a keyword is an error
# error: [parameter-already-assigned] "Multiple values provided for parameter `typename` of `namedtuple`"
Bad1 = collections.namedtuple("Bad1", "x y", typename="Bad1")

# error: [parameter-already-assigned] "Multiple values provided for parameter `field_names` of `namedtuple`"
Bad2 = collections.namedtuple("Bad2", "x y", field_names="a b")

# This is valid at runtime and should not panic.
collections.namedtuple(typename="NT4", field_names="x", **{})
```

The `rename`, `defaults`, and `module` keyword arguments:

```py
import collections
from ty_extensions._internal import reveal_mro

# `rename=True` replaces invalid identifiers with positional names
Point = collections.namedtuple("Point", ["x", "class", "_y", "z", "z"], rename=True)
reveal_type(Point)  # revealed: <class 'Point'>
reveal_type(Point.__new__)  # revealed: [Self](_cls: type[Self], x: Any, _1: Any, _2: Any, z: Any, _4: Any) -> Self
# revealed: (<class 'Point'>, <class 'tuple[Any, Any, Any, Any, Any]'>, <class 'Sequence[Any]'>, <class 'Reversible[Any]'>, <class 'Collection[Any]'>, <class 'Iterable[Any]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Point)
p = Point(1, 2, 3, 4, 5)
reveal_type(p.x)  # revealed: Any
reveal_type(p._1)  # revealed: Any
reveal_type(p._2)  # revealed: Any
reveal_type(p.z)  # revealed: Any
reveal_type(p._4)  # revealed: Any

# Truthy non-bool values for `rename` are also handled, but emit a diagnostic
# error: [invalid-argument-type] "Invalid argument to parameter `rename` of `namedtuple()`"
Point2 = collections.namedtuple("Point2", ["_x", "class"], rename=1)
reveal_type(Point2)  # revealed: <class 'Point2'>
reveal_type(Point2.__new__)  # revealed: [Self](_cls: type[Self], _0: Any, _1: Any) -> Self

# Without `rename=True`, invalid field names emit diagnostics:
# - Field names starting with underscore
# error: [invalid-named-tuple] "Field name `_x` in `namedtuple()` cannot start with an underscore"
Underscore = collections.namedtuple("Underscore", ["_x", "y"])
reveal_type(Underscore)  # revealed: <class 'Underscore'>

# - Python keywords
# error: [invalid-named-tuple] "Field name `class` in `namedtuple()` cannot be a Python keyword"
Keyword = collections.namedtuple("Keyword", ["x", "class"])
reveal_type(Keyword)  # revealed: <class 'Keyword'>

# - Duplicate field names
# error: [invalid-named-tuple] "Duplicate field name `x` in `namedtuple()`"
Duplicate = collections.namedtuple("Duplicate", ["x", "y", "x"])
reveal_type(Duplicate)  # revealed: <class 'Duplicate'>

# - Invalid identifiers (e.g., containing spaces)
# error: [invalid-named-tuple] "Field name `not valid` in `namedtuple()` is not a valid identifier"
Invalid = collections.namedtuple("Invalid", ["not valid", "ok"])
reveal_type(Invalid)  # revealed: <class 'Invalid'>

# `defaults` provides default values for the rightmost fields
Person = collections.namedtuple("Person", ["name", "age", "city"], defaults=["Unknown"])
reveal_type(Person)  # revealed: <class 'Person'>
reveal_type(Person.__new__)  # revealed: [Self](_cls: type[Self], name: Any, age: Any, city: Any = "Unknown") -> Self

defaults = (0, "Unknown")
PersonStarred = collections.namedtuple(
    "PersonStarred",
    ["name", "age", "city"],
    defaults=[*defaults],
)
reveal_type(PersonStarred.__new__)  # revealed: [Self](_cls: type[Self], name: Any, age: Any = 0, city: Any = "Unknown") -> Self

# revealed: (<class 'Person'>, <class 'tuple[Any, Any, Any]'>, <class 'Sequence[Any]'>, <class 'Reversible[Any]'>, <class 'Collection[Any]'>, <class 'Iterable[Any]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Person)
# Can create with all fields
person1 = Person("Alice", 30, "NYC")
# Can omit the field with default
person2 = Person("Bob", 25)
reveal_type(person1.city)  # revealed: Any
reveal_type(person2.city)  # revealed: Any

# `module` is valid but doesn't affect type checking
Config = collections.namedtuple("Config", ["host", "port"], module="myapp")
reveal_type(Config)  # revealed: <class 'Config'>

# When more defaults are provided than fields, an error is emitted.
# error: [invalid-named-tuple] "Too many defaults for `namedtuple()`"
TooManyDefaults = collections.namedtuple("TooManyDefaults", ["x", "y"], defaults=("a", "b", "c"))
reveal_type(TooManyDefaults)  # revealed: <class 'TooManyDefaults'>
reveal_type(TooManyDefaults.__new__)  # revealed: [Self](_cls: type[Self], x: Any = "a", y: Any = "b") -> Self

# Unknown keyword arguments produce an error
# error: [unknown-argument]
Bad1 = collections.namedtuple("Bad1", ["x", "y"], foobarbaz=42)
reveal_type(Bad1)  # revealed: <class 'Bad1'>
# revealed: (<class 'Bad1'>, <class 'tuple[Any, Any]'>, <class 'Sequence[Any]'>, <class 'Reversible[Any]'>, <class 'Collection[Any]'>, <class 'Iterable[Any]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Bad1)

# Multiple unknown keyword arguments
# error: [unknown-argument]
# error: [unknown-argument]
Bad2 = collections.namedtuple("Bad2", ["x"], invalid1=True, invalid2=False)
reveal_type(Bad2)  # revealed: <class 'Bad2'>
# revealed: (<class 'Bad2'>, <class 'tuple[Any]'>, <class 'Sequence[Any]'>, <class 'Reversible[Any]'>, <class 'Collection[Any]'>, <class 'Iterable[Any]'>, <class 'Container[Any]'>, typing.Protocol, typing.Generic, <class 'object'>)
reveal_mro(Bad2)

# Invalid type for `defaults` (not Iterable[Any] | None)
# error: [invalid-argument-type] "Invalid argument to parameter `defaults` of `namedtuple()`"
Bad3 = collections.namedtuple("Bad3", ["x"], defaults=123)
reveal_type(Bad3)  # revealed: <class 'Bad3'>

# Invalid type for `module` (not str | None)
# error: [invalid-argument-type] "Invalid argument to parameter `module` of `namedtuple()`"
Bad4 = collections.namedtuple("Bad4", ["x"], module=456)
reveal_type(Bad4)  # revealed: <class 'Bad4'>

# Invalid type for `field_names` (not str | Iterable[str])
# error: [invalid-argument-type] "Invalid argument to parameter `field_names` of `namedtuple()`"
Bad5 = collections.namedtuple("Bad5", 12345)
reveal_type(Bad5)  # revealed: <class 'Bad5'>
```

### Keyword arguments for `typing.NamedTuple`

Unlike `collections.namedtuple`, the `typing.NamedTuple` function does not accept `typename` or
`fields` as keyword arguments. It also does not accept `rename`, `defaults`, or `module`:

```py
from typing import NamedTuple

# `typename` and `fields` are not valid as keyword arguments for typing.NamedTuple
# (We only report the missing-argument error in this case since we return early)
# error: [missing-argument]
Bad1 = NamedTuple(typename="Bad1", fields=[("x", int)])

# error: [unknown-argument]
Bad2 = NamedTuple("Bad2", [("x", int)], typename="Bad2")

# error: [unknown-argument]
Bad3 = NamedTuple("Bad3", [("x", int)], fields=[("y", str)])

# `rename`, `defaults`, and `module` are also not valid for typing.NamedTuple
# error: [unknown-argument]
Bad4 = NamedTuple("Bad4", [("x", int)], rename=True)

# error: [unknown-argument]
Bad4 = NamedTuple("Bad4", [("x", int)], defaults=[0])

# error: [unknown-argument]
Bad5 = NamedTuple("Bad5", [("x", int)], foobarbaz=42)

# Invalid type for `fields` (not an iterable)
# error: [invalid-named-tuple] "Invalid argument to parameter `fields` of `NamedTuple()`: `fields` must be a list literal or a fixed-length tuple"
Bad6 = NamedTuple("Bad6", 12345)
reveal_type(Bad6)  # revealed: <class 'Bad6'>

# One-character strings cannot supply both a field name and a type.
#
# error: [invalid-named-tuple] "Expected a `(name, type)` pair for each field"
Bad7 = NamedTuple("Bad7", ["a", "b"])
reveal_type(Bad7)  # revealed: <class 'Bad7'>

# Invalid field definitions: type is not a valid type expression (e.g., int literals)
# error: [invalid-type-form] "Int literals are not allowed in this context in a type expression"
# error: [invalid-type-form] "Int literals are not allowed in this context in a type expression"
Bad8 = NamedTuple("Bad8", [("a", 123), ("b", 456)])
reveal_type(Bad8)  # revealed: <class 'Bad8'>
```

### Missing required arguments

`NamedTuple` and `namedtuple` require `typename` and `fields`/`field_names` arguments. For
`collections.namedtuple`, these can be positional or keyword; for `typing.NamedTuple`, they must be
positional.

```py
import collections
from typing import NamedTuple

# Missing both typename and fields
# error: [missing-argument] "Missing required arguments `typename` and `fields` to `NamedTuple()`"
Bad1 = NamedTuple()
reveal_type(Bad1)  # revealed: type[tuple[Unknown, ...]] & type[NamedTupleLike] & Unknown
Bad1()  # no error

# Missing fields argument
# error: [missing-argument] "Missing required argument `fields` to `NamedTuple()`"
Bad2 = NamedTuple("Bad2")
reveal_type(Bad2)  # revealed: type[tuple[Unknown, ...]] & type[NamedTupleLike] & Unknown
Bad2(Bad2, foo=56)  # no error

# Missing both typename and field_names for collections.namedtuple
# error: [missing-argument] "Missing required arguments `typename` and `field_names` to `namedtuple()`"
Bad3 = collections.namedtuple()
reveal_type(Bad3)  # revealed: type[tuple[Unknown, ...]] & type[NamedTupleLike] & Unknown
Bad3(56, foo="foo")  # no error

# Missing field_names argument
# error: [missing-argument] "Missing required argument `field_names` to `namedtuple()`"
Bad4 = collections.namedtuple("Bad4")
reveal_type(Bad4)  # revealed: type[tuple[Unknown, ...]] & type[NamedTupleLike] & Unknown
Bad4(42, 56, 79)  # no error
```

### Starred and double-starred arguments

For `collections.namedtuple`, starred (`*args`) or double-starred (`**kwargs`) arguments cause us to
fall back to `NamedTupleFallback` since we can't statically determine the arguments:

```py
import collections

args = ("Point", ["x", "y"])
kwargs = {"rename": True}

# Starred positional arguments - falls back to NamedTupleFallback
Point1 = collections.namedtuple(*args)
reveal_type(Point1)  # revealed: type[tuple[Unknown, ...]] & type[NamedTupleLike] & Unknown

# Double-starred keyword arguments - falls back to NamedTupleFallback
Point2 = collections.namedtuple("Point", ["x", "y"], **kwargs)
reveal_type(Point2)  # revealed: type[tuple[Unknown, ...]] & type[NamedTupleLike] & Unknown

# Both starred and double-starred
Point3 = collections.namedtuple(*args, **kwargs)
reveal_type(Point3)  # revealed: type[tuple[Unknown, ...]] & type[NamedTupleLike] & Unknown
```

For `typing.NamedTuple`, variadic arguments are not supported and result in an error:

```py
from typing import NamedTuple

args = ("Point", [("x", int), ("y", int)])
kwargs = {"extra": True}

# error: [invalid-argument-type] "Variadic positional arguments are not supported in `NamedTuple()` calls"
Point1 = NamedTuple(*args)
reveal_type(Point1)  # revealed: type[tuple[Unknown, ...]] & type[NamedTupleLike] & Unknown

# error: [invalid-argument-type] "Variadic positional arguments are not supported in `NamedTuple()` calls"
Point2 = NamedTuple("Point", *args)
reveal_type(Point2)  # revealed: type[tuple[Unknown, ...]] & type[NamedTupleLike] & Unknown

# error: [invalid-argument-type] "Variadic keyword arguments are not supported in `NamedTuple()` calls"
Point3 = NamedTuple("Point", [("x", int), ("y", int)], **kwargs)
reveal_type(Point3)  # revealed: type[tuple[Unknown, ...]] & type[NamedTupleLike] & Unknown

# error: [invalid-argument-type] "Variadic positional and keyword arguments are not supported in `NamedTuple()` calls"
Point4 = NamedTuple(*args, **kwargs)
reveal_type(Point4)  # revealed: type[tuple[Unknown, ...]] & type[NamedTupleLike] & Unknown
Point4(x=46, y=72)  # no error
```

### Definition

Fields without default values must come before fields with.

```py
from typing import NamedTuple

class Location(NamedTuple):
    altitude: float = 0.0
    # snapshot: invalid-named-tuple
    latitude: float
    # snapshot: invalid-named-tuple
    longitude: float
```

```snapshot
error[invalid-named-tuple]: NamedTuple field without default value cannot follow field(s) with default value(s)
 --> src/mdtest_snippet.py:6:5
  |
4 |     altitude: float = 0.0
  |     --------------------- Earlier field `altitude` defined here with a default value
5 |     # snapshot: invalid-named-tuple
6 |     latitude: float
  |     ^^^^^^^^^^^^^^^ Field `latitude` defined here without a default value

error[invalid-named-tuple]: NamedTuple field without default value cannot follow field(s) with default value(s)
 --> src/mdtest_snippet.py:8:5
  |
4 |     altitude: float = 0.0
  |     --------------------- Earlier field `altitude` defined here with a default value
5 |     # snapshot: invalid-named-tuple
6 |     latitude: float
7 |     # snapshot: invalid-named-tuple
8 |     longitude: float
  |     ^^^^^^^^^^^^^^^^ Field `longitude` defined here without a default value
```

```py
class StrangeLocation(NamedTuple):
    altitude: float
    altitude: float = 0.0
    altitude: float
    altitude: float = 0.0
    latitude: float  # snapshot: invalid-named-tuple
    longitude: float  # snapshot: invalid-named-tuple
```

```snapshot
error[invalid-named-tuple]: NamedTuple field without default value cannot follow field(s) with default value(s)
  --> src/mdtest_snippet.py:14:5
   |
13 |     altitude: float = 0.0
   |     --------------------- Earlier field `altitude` defined here with a default value
14 |     latitude: float  # snapshot: invalid-named-tuple
   |     ^^^^^^^^^^^^^^^ Field `latitude` defined here without a default value

error[invalid-named-tuple]: NamedTuple field without default value cannot follow field(s) with default value(s)
  --> src/mdtest_snippet.py:15:5
   |
13 |     altitude: float = 0.0
   |     --------------------- Earlier field `altitude` defined here with a default value
14 |     latitude: float  # snapshot: invalid-named-tuple
15 |     longitude: float  # snapshot: invalid-named-tuple
   |     ^^^^^^^^^^^^^^^^ Field `longitude` defined here without a default value
```

```py
class VeryStrangeLocation(NamedTuple):
    altitude: float = 0.0
    latitude: float  # snapshot: invalid-named-tuple
    longitude: float  # snapshot: invalid-named-tuple
    altitude: float = 0.0
```

```snapshot
error[invalid-named-tuple]: NamedTuple field without default value cannot follow field(s) with default value(s)
  --> src/mdtest_snippet.py:18:5
   |
18 |     latitude: float  # snapshot: invalid-named-tuple
   |     ^^^^^^^^^^^^^^^ Field `latitude` defined here without a default value
info: Earlier field `altitude` was defined with a default value

error[invalid-named-tuple]: NamedTuple field without default value cannot follow field(s) with default value(s)
  --> src/mdtest_snippet.py:19:5
   |
19 |     longitude: float  # snapshot: invalid-named-tuple
   |     ^^^^^^^^^^^^^^^^ Field `longitude` defined here without a default value
info: Earlier field `altitude` was defined with a default value
```

### Multiple Inheritance

Multiple inheritance is not supported for `NamedTuple` classes except with `Generic`:

```py
from typing import NamedTuple, Protocol

# snapshot: invalid-named-tuple
class C(NamedTuple, object):
    id: int

# fmt: off

class D(
    int,  # snapshot: invalid-named-tuple
    NamedTuple
): ...

# fmt: on

# snapshot: invalid-named-tuple
class E(NamedTuple, Protocol): ...
```

```snapshot
error[invalid-named-tuple]: NamedTuple class `C` cannot use multiple inheritance except with `Generic[]`
 --> src/mdtest_snippet.py:4:21
  |
4 | class C(NamedTuple, object):
  |                     ^^^^^^

error[invalid-named-tuple]: NamedTuple class `D` cannot use multiple inheritance except with `Generic[]`
  --> src/mdtest_snippet.py:10:5
   |
10 |     int,  # snapshot: invalid-named-tuple
   |     ^^^

error[invalid-named-tuple]: NamedTuple class `E` cannot use multiple inheritance except with `Generic[]`
  --> src/mdtest_snippet.py:17:21
   |
17 | class E(NamedTuple, Protocol): ...
   |                     ^^^^^^^^
```

However, as explained above, for `class Foo(namedtuple("Foo", ...)): ...` the outer class is not
itself a namedtuple—it just inherits from one. So it can use multiple inheritance freely:

```py
from abc import ABC
from collections import namedtuple
from typing import NamedTuple

class Point(namedtuple("Point", ["x", "y"]), ABC):
    """No error - functional namedtuple inheritance allows multiple inheritance."""

class Url(NamedTuple("Url", [("host", str), ("port", int)]), ABC):
    """No error - typing.NamedTuple functional syntax also allows multiple inheritance."""

p = Point(1, 2)
reveal_type(p.x)  # revealed: Any
reveal_type(p.y)  # revealed: Any

u = Url("localhost", 8080)
reveal_type(u.host)  # revealed: str
reveal_type(u.port)  # revealed: int
```

### Inherited tuple methods

Namedtuples inherit methods from their tuple base class, including `count`, `index`, and comparison
methods (`__lt__`, `__le__`, `__gt__`, `__ge__`).

```py
from collections import namedtuple
from typing import NamedTuple

# typing.NamedTuple inherits tuple methods
class Point(NamedTuple):
    x: int
    y: int

p = Point(1, 2)
reveal_type(p.count(1))  # revealed: int
reveal_type(p.index(2))  # revealed: int

# collections.namedtuple also inherits tuple methods
Person = namedtuple("Person", ["name", "age"])
alice = Person("Alice", 30)
reveal_type(alice.count("Alice"))  # revealed: int
reveal_type(alice.index(30))  # revealed: int
```

The `@total_ordering` decorator should not emit a diagnostic, since the required `__lt__` method is
already present:

```py
from collections import namedtuple
from functools import total_ordering
from typing import NamedTuple

# No error - __lt__ is inherited from the tuple base class
@total_ordering
class Point(namedtuple("Point", "x y")): ...

p1 = Point(1, 2)
p2 = Point(3, 4)
# TODO: should be `bool`, not `Any | Literal[False]`
reveal_type(p1 < p2)  # revealed: Any | Literal[False]
reveal_type(p1 <= p2)  # revealed: Any | Literal[True]

# Same for typing.NamedTuple - no error
@total_ordering
class Person(NamedTuple):
    name: str
    age: int

alice = Person("Alice", 30)
bob = Person("Bob", 25)
reveal_type(alice < bob)  # revealed: bool
reveal_type(alice >= bob)  # revealed: bool
```

### Inheriting from a `NamedTuple`

Inheriting from a `NamedTuple` is supported, but new fields on the subclass will not be part of the
synthesized `__new__` signature:

```py
from typing import NamedTuple

class User(NamedTuple):
    id: int
    name: str

class SuperUser(User):
    level: int

# This is fine:
alice = SuperUser(1, "Alice")
reveal_type(alice.level)  # revealed: int

# This is an error because `level` is not part of the signature:
# error: [too-many-positional-arguments]
alice = SuperUser(1, "Alice", 3)
```

Any subclass member that reuses an inherited `NamedTuple` field name is rejected. This is a
special-cased `NamedTuple` diagnostic rather than a Liskov-substitution check: at runtime, these
overrides can make attribute access disagree with tuple indexing and `repr`, and this pattern is
usually a mistake.

```py
from typing import NamedTuple

class User(NamedTuple):
    id: int
    name: str
    age: int | None
    nickname: str

class AnnotatedAttributeChild(User):
    # error: [invalid-named-tuple-override] "Cannot override NamedTuple field `id` inherited from `User`"
    id: int

class AnnotatedDefaultChild(User):
    # error: [invalid-named-tuple-override] "Cannot override NamedTuple field `name` inherited from `User`"
    name: str = "foo"

class PropertyChild(User):
    @property
    # error: [invalid-named-tuple-override] "Cannot override NamedTuple field `age` inherited from `User`"
    def age(self) -> int:
        return super().age or 42

class MethodChild(User):
    # error: [invalid-named-tuple-override] "Cannot override NamedTuple field `nickname` inherited from `User`"
    def nickname(self) -> str:
        return "Bob"

class PlainAssignmentChild(User):
    # error: [invalid-named-tuple-override] "Cannot override NamedTuple field `name` inherited from `User`"
    name = "shadowed"

class DistinctFieldChild(User):
    title: str = "staff"

james = DistinctFieldChild(0, "James", 42, "Jimmy")
james.title = "Boss"

# error: [invalid-assignment] "Cannot assign to read-only property `nickname` on object of type `DistinctFieldChild`"
james.nickname = "Bob"
```

Even though we reject the override, normal attribute lookup still follows the subclass member while
tuple indexing preserves the inherited field view:

```py
from typing import NamedTuple

class Parent(NamedTuple):
    age: int | None

class Child(Parent):
    # error: [invalid-named-tuple-override] "Cannot override NamedTuple field `age` inherited from `Parent`"
    age: int = 42

reveal_type(Child(age=None)[0])  # revealed: int | None
reveal_type(Child(age=None).age)  # revealed: int
```

The same conflict check applies when the inherited `NamedTuple` comes from the functional forms:

```py
from typing import NamedTuple

TypingBase = NamedTuple("TypingBase", [("age", int | None)])

class TypingChild(TypingBase):
    # error: [invalid-named-tuple-override] "Cannot override NamedTuple field `age` inherited from `TypingBase`"
    age: int = 42

reveal_type(TypingChild(age=None)[0])  # revealed: int | None
reveal_type(TypingChild(age=None).age)  # revealed: int
```

The same check applies through deeper inheritance chains:

```py
from typing import NamedTuple

class Base(NamedTuple):
    name: str

class Intermediate(Base):
    unrelated: bytes

class Sub(Intermediate):
    # error: [invalid-named-tuple-override] "Cannot override NamedTuple field `name` inherited from `Base`"
    name: int
```

Later subclasses still get their own conflict if an earlier base has already overridden the name:

```py
from typing import NamedTuple

ShadowTupleBase = NamedTuple("ShadowTupleBase", [("name", str)])

class ShadowingMid(ShadowTupleBase):
    # error: [invalid-named-tuple-override] "Cannot override NamedTuple field `name` inherited from `ShadowTupleBase`"
    name = "shadowed"

class ShadowedChild(ShadowingMid):
    # error: [invalid-named-tuple-override] "Cannot override NamedTuple field `name` inherited from `ShadowTupleBase`"
    name: int
```

### Generic named tuples

```toml
[environment]
python-version = "3.12"
```

```py
from typing import NamedTuple, Generic, TypeVar

class Property[T](NamedTuple):
    name: str
    value: T

reveal_type(Property("height", 3.4))  # revealed: Property[float*]
reveal_type(Property.value)  # revealed: property
reveal_type(Property.value.fget)  # revealed: (self, /) -> Unknown
reveal_type(Property[str].value.fget)  # revealed: (self, /) -> str
reveal_type(Property("height", 3.4).value)  # revealed: float*

T = TypeVar("T")

class LegacyProperty(NamedTuple, Generic[T]):
    name: str
    value: T

reveal_type(LegacyProperty("height", 42))  # revealed: LegacyProperty[int]
reveal_type(LegacyProperty.value)  # revealed: property
reveal_type(LegacyProperty.value.fget)  # revealed: (self, /) -> Unknown
reveal_type(LegacyProperty[str].value.fget)  # revealed: (self, /) -> str
reveal_type(LegacyProperty("height", 3.4).value)  # revealed: float
```

### Methods with default type parameters

Methods on generic named tuples honor explicit type arguments that override their defaults,
including when accessed through a subclass. The `_make` class method returns the specialized
receiver type.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import NamedTuple

class Box[T = int](NamedTuple):
    value: T

class Child[T = int](Box[T]):
    pass

def methods(box: Box[str], child: Child[str]) -> None:
    reveal_type(box._asdict())  # revealed: dict[str, Any]
    reveal_type(child._asdict())  # revealed: dict[str, Any]
    reveal_type(Box[str]._make(("value",)))  # revealed: Box[str]
    reveal_type(Child[str]._make(("value",)))  # revealed: Child[str]

reveal_type(Box._make((1,)))  # revealed: Box[int]
reveal_type(Child._make((1,)))  # revealed: Child[int]
```

### Functional syntax with generics

Generic namedtuples can also be defined using the functional syntax with type variables in the field
types. We don't currently support this, but mypy does:

```py
from typing import NamedTuple, TypeVar

T = TypeVar("T")

# TODO: ideally this would create a generic namedtuple class
Pair = NamedTuple("Pair", [("first", T), ("second", T)])

reveal_type(Pair)  # revealed: <class 'Pair'>

# For now, ty treats both fields as holding the `TypeVar` object `T` itself, so it rejects both
# integers passed to `Pair`.
#
# error: [invalid-argument-type]
# error: [invalid-argument-type]
reveal_type(Pair(1, 2))  # revealed: Pair

# error: [invalid-argument-type]
# error: [invalid-argument-type]
reveal_type(Pair(1, 2).first)  # revealed: <TypeVar instance 'T'>

# error: [invalid-argument-type]
# error: [invalid-argument-type]
reveal_type(Pair(1, 2).second)  # revealed: <TypeVar instance 'T'>
```

## Attributes on `NamedTuple`

The following attributes are available on `NamedTuple` classes / instances:

### `__match_args__` before Python 3.10

```toml
[environment]
python-version = "3.9"
```

```py
from typing import NamedTuple

class Point(NamedTuple):
    x: int

# error: [missing-attribute]
reveal_type(Point.__match_args__)  # revealed: Unknown
```

### Other attributes

```py
from typing import NamedTuple

class Person(NamedTuple):
    name: str
    age: int | None = None

reveal_type(Person._field_defaults)  # revealed: dict[str, Any]
reveal_type(Person._fields)  # revealed: tuple[Literal["name"], Literal["age"]]
reveal_type(Person.__match_args__)  # revealed: tuple[Literal["name"], Literal["age"]]
reveal_type(Person.__slots__)  # revealed: tuple[()]
reveal_type(Person._make)  # revealed: bound method <class 'Person'>._make(iterable: Iterable[Any]) -> Person
reveal_type(Person._asdict)  # revealed: def _asdict(self) -> dict[str, Any]
reveal_type(Person._replace)  # revealed: [Self](self: Self, /, *, name: str = ..., age: int | None = ...) -> Self

reveal_type(Person._make(("Alice", 42)))  # revealed: Person

person = Person("Alice", 42)

reveal_type(person._asdict())  # revealed: dict[str, Any]
reveal_type(person._replace(name="Bob"))  # revealed: Person

# Invalid keyword arguments are detected:
# error: [unknown-argument] "Argument `invalid` does not match any known parameter"
person._replace(invalid=42)
```

When accessing them on child classes of generic `NamedTuple`s, the return type is specialized
accordingly:

```py
from typing import NamedTuple, Generic, TypeVar

T = TypeVar("T")

class Box(NamedTuple, Generic[T]):
    content: T

class IntBox(Box[int]):
    pass

reveal_type(IntBox(1)._replace(content=42))  # revealed: IntBox
```

### `_replace` methods from different classes

The `_replace` methods of different named tuples have distinct `Self` bounds even when their fields
match. A union of these methods should not promise to return only one of the classes, regardless of
branch order:

```py
from typing import Callable, NamedTuple

class A(NamedTuple):
    x: int

class B(NamedTuple):
    x: int

def choose(flag: bool) -> Callable[..., A]:
    # TODO: Report [invalid-explicit-return] (https://github.com/astral-sh/ty/issues/3114).
    return A._replace if flag else B._replace  # ok

def reversed_order(flag: bool) -> Callable[..., A]:
    # TODO: Report [invalid-explicit-return] (https://github.com/astral-sh/ty/issues/3114).
    return B._replace if flag else A._replace  # ok

def either_class(flag: bool) -> Callable[..., A | B]:
    return A._replace if flag else B._replace  # ok
```

The same distinction applies to named tuples created with the functional syntax:

```py
DynamicA = NamedTuple("DynamicA", [("x", int)])
DynamicB = NamedTuple("DynamicB", [("x", int)])

def choose_dynamic(flag: bool) -> Callable[..., DynamicA]:
    # TODO: Report [invalid-explicit-return] (https://github.com/astral-sh/ty/issues/3114).
    return DynamicA._replace if flag else DynamicB._replace  # ok
```

### Fields named `self`

Replacement methods take their receiver positionally, so `self` can be used as a keyword argument to
replace a field.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import NamedTuple

class Record(NamedTuple):
    self: int

record = Record(self=1)
reveal_type(record._replace(self=2))  # revealed: Record
reveal_type(record.__replace__(self=2))  # revealed: Record
reveal_type(Record._replace(record, self=2))  # revealed: Record
record._replace(self="wrong")  # error: [invalid-argument-type]

DynamicRecord = NamedTuple("DynamicRecord", [("self", int)])
dynamic_record = DynamicRecord(self=1)
reveal_type(dynamic_record._replace(self=2))  # revealed: DynamicRecord
reveal_type(dynamic_record.__replace__(self=2))  # revealed: DynamicRecord
```

### Fields annotated with `Self`

The generated constructor and replacement methods use the same inferable `Self` for their receiver
and field annotations.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import NamedTuple, Self

class Node(NamedTuple):
    parent: Self | None = None

class Child(Node): ...

reveal_type(Node(Node()))  # revealed: Node
reveal_type(Child(Child()))  # revealed: Child
reveal_type(Child()._replace(parent=Child()))  # revealed: Child
reveal_type(Child().__replace__(parent=Child()))  # revealed: Child
Child()._replace(parent=1)  # error: [invalid-argument-type]
```

## `collections.namedtuple`

```py
from collections import namedtuple

Person = namedtuple("Person", ["id", "name", "age"], defaults=[None])

alice = Person(1, "Alice", 42)
bob = Person(2, "Bob")

reveal_type(Person.__slots__)  # revealed: tuple[()]
```

Regression test for <https://github.com/astral-sh/ty/issues/3184>: the first parameter of `__new__`
at runtime for a namedtuple class is `_cls`, meaning that `cls` can be used as a field name:

```py
from collections import namedtuple
from typing import NamedTuple

PInfo = namedtuple("PInfo", "inst cls")
reveal_type(PInfo(inst=None, cls=str))  # revealed: PInfo

class StaticInfo(NamedTuple):
    inst: object | None
    cls: type[str]

reveal_type(StaticInfo(inst=None, cls=str))  # revealed: StaticInfo
```

## `collections.namedtuple` with tuple variable field names

When field names are passed via a tuple variable, we can extract the literal field names from the
inferred tuple type. The class is properly synthesized (not a fallback), but field types are `Any`
since `collections.namedtuple` doesn't include type annotations:

```py
from collections import namedtuple

field_names = ("name", "age")
Person = namedtuple("Person", field_names)

reveal_type(Person)  # revealed: <class 'Person'>

alice = Person("Alice", 42)
reveal_type(alice)  # revealed: Person
reveal_type(alice.name)  # revealed: Any
reveal_type(alice.age)  # revealed: Any
```

## `collections.namedtuple` with list variable field names

When field names are passed via a list variable (not a literal), we fall back to
`NamedTupleFallback` which allows any attribute access. This is a regression test for accessing
`Self` attributes in methods of classes that inherit from namedtuples with dynamic fields:

```py
from collections import namedtuple
from typing_extensions import Self

field_names = ["host", "port"]

class Url(namedtuple("Url", field_names)):
    def with_port(self, port: int) -> Self:
        # Fields are unknown, so attribute access returns `Any`.
        reveal_type(self.host)  # revealed: Any
        reveal_type(self.port)  # revealed: Any
        reveal_type(self.unknown)  # revealed: Any
        return self._replace(port=port)

reveal_type(Url.__match_args__)  # revealed: tuple[str, ...]
```

## `collections.namedtuple` attributes

Functional namedtuples have synthesized attributes similar to class-based namedtuples:

```py
from collections import namedtuple

Person = namedtuple("Person", ["name", "age"])

reveal_type(Person._fields)  # revealed: tuple[Literal["name"], Literal["age"]]
reveal_type(Person.__match_args__)  # revealed: tuple[Literal["name"], Literal["age"]]
reveal_type(Person._field_defaults)  # revealed: dict[str, Any]
reveal_type(Person._make)  # revealed: bound method <class 'Person'>._make(iterable: Iterable[Any]) -> Person
reveal_type(Person._asdict)  # revealed: def _asdict(self) -> dict[str, Any]
reveal_type(Person._replace)  # revealed: [Self](self: Self, /, *, name: Any = ..., age: Any = ...) -> Self

# _make creates instances from an iterable.
reveal_type(Person._make(["Alice", 30]))  # revealed: Person

# _asdict converts to a dictionary.
person = Person("Alice", 30)
reveal_type(person._asdict())  # revealed: dict[str, Any]

# _replace creates a copy with replaced fields.
reveal_type(person._replace(name="Bob"))  # revealed: Person
```

## The symbol `NamedTuple` itself

At runtime, `NamedTuple` is a function, and we understand this:

```py
import types
import typing

def expects_functiontype(x: types.FunctionType): ...

expects_functiontype(typing.NamedTuple)
```

This means we also understand that all attributes on function objects are available on the symbol
`typing.NamedTuple`:

```py
reveal_type(typing.NamedTuple.__name__)  # revealed: str
reveal_type(typing.NamedTuple.__qualname__)  # revealed: str
reveal_type(typing.NamedTuple.__kwdefaults__)  # revealed: dict[str, Any] | None

# error: [missing-attribute]
reveal_type(typing.NamedTuple.__mro__)  # revealed: Unknown
```

By the normal rules, `NamedTuple` and `type[NamedTuple]` should not be valid in type expressions --
there is no object at runtime that is an "instance of `NamedTuple`", nor is there any class at
runtime that is a "subclass of `NamedTuple`" -- these are both impossible, since `NamedTuple` is a
function and not a class. However, for compatibility with other type checkers, we allow `NamedTuple`
in type expressions and understand it as describing an interface that all `NamedTuple` classes would
satisfy:

```py
def expects_named_tuple(x: typing.NamedTuple):
    reveal_type(x)  # revealed: tuple[object, ...] & NamedTupleLike
    # revealed: bound method (type[tuple[object, ...]] & type[NamedTupleLike])._make(iterable: Iterable[Any]) -> tuple[object, ...] & NamedTupleLike
    reveal_type(x._make)
    # revealed: bound method (tuple[object, ...] & NamedTupleLike)._replace(...) -> tuple[object, ...] & NamedTupleLike
    reveal_type(x._replace)
    # revealed: Overload[(value: tuple[object, ...], /) -> tuple[object, ...], [_T](value: tuple[_T, ...], /) -> tuple[object, ...]]
    reveal_type(x.__add__)
    # revealed: bound method (tuple[object, ...] & NamedTupleLike).__iter__() -> Iterator[object]
    reveal_type(x.__iter__)

def _(y: type[typing.NamedTuple]):
    reveal_type(y)  # revealed: type[tuple[object, ...]] & type[NamedTupleLike]

# error: [invalid-type-form] "Special form `typing.NamedTuple` expected no type parameter"
def _(z: typing.NamedTuple[int]): ...
```

NamedTuples are assignable to `NamedTupleLike`. The `NamedTupleLike._replace` method is typed with
`(*args, **kwargs)`, which type checkers treat as equivalent to `...` (per the typing spec), making
all NamedTuple implementations automatically compatible:

```py
from typing import NamedTuple, Protocol, Iterable, Any
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to

class Point(NamedTuple):
    x: int
    y: int

reveal_type(Point._make)  # revealed: bound method <class 'Point'>._make(iterable: Iterable[Any]) -> Point
reveal_type(Point._asdict)  # revealed: def _asdict(self) -> dict[str, Any]
reveal_type(Point._replace)  # revealed: [Self](self: Self, /, *, x: int = ..., y: int = ...) -> Self

# Point is assignable to NamedTuple.
static_assert(is_assignable_to(Point, NamedTuple))

# NamedTuple instances can be passed to functions expecting NamedTupleLike.
expects_named_tuple(Point(x=42, y=56))

# But plain tuples are not NamedTupleLike (they don't have _make, _asdict, _replace, etc.).
# error: [invalid-argument-type] "Argument to function `expects_named_tuple` is incorrect: Expected `tuple[object, ...] & NamedTupleLike`, found `tuple[Literal[1], Literal[2]]`"
expects_named_tuple((1, 2))
```

The type described by `NamedTuple` in type expressions is understood as being assignable to
`tuple[object, ...]` and `tuple[Any, ...]`:

```py
static_assert(is_assignable_to(NamedTuple, tuple))  # error: [missing-type-argument]
static_assert(is_assignable_to(NamedTuple, tuple[object, ...]))
static_assert(is_assignable_to(NamedTuple, tuple[Any, ...]))

def expects_tuple(x: tuple[object, ...]): ...
def _(x: NamedTuple):
    expects_tuple(x)  # fine
```

## NamedTuple with custom `__getattr__`

This is a regression test for <https://github.com/astral-sh/ty/issues/322>. Make sure that the
`__getattr__` method does not interfere with the `NamedTuple` behavior.

```py
from typing import NamedTuple

class Vec2(NamedTuple):
    x: float = 0.0
    y: float = 0.0

    def __getattr__(self, attrs: str): ...

Vec2(0.0, 0.0)
```

## `super()` is not supported in NamedTuple methods

Using `super()` in a method of a `NamedTuple` class will raise an exception at runtime. In Python
3.14+, a `TypeError` is raised; in earlier versions, a confusing `RuntimeError` about
`__classcell__` is raised.

```py
from typing import NamedTuple

class F(NamedTuple):
    x: int

    def method(self):
        # error: [super-call-in-named-tuple-method] "Cannot use `super()` in a method of NamedTuple class `F`"
        super()

    def method_with_args(self):
        # error: [super-call-in-named-tuple-method] "Cannot use `super()` in a method of NamedTuple class `F`"
        super(F, self)

    def method_with_different_pivot(self):
        # Even passing a different pivot class fails.
        # error: [super-call-in-named-tuple-method] "Cannot use `super()` in a method of NamedTuple class `F`"
        super(tuple, self)

    @classmethod
    def class_method(cls):
        # error: [super-call-in-named-tuple-method] "Cannot use `super()` in a method of NamedTuple class `F`"
        super()

    @staticmethod
    def static_method():
        # error: [super-call-in-named-tuple-method] "Cannot use `super()` in a method of NamedTuple class `F`"
        super()

    @property
    def prop(self):
        # error: [super-call-in-named-tuple-method] "Cannot use `super()` in a method of NamedTuple class `F`"
        return super()
```

However, classes that **inherit from** a `NamedTuple` class (but don't directly inherit from
`NamedTuple`) can use `super()` normally:

```py
from typing import NamedTuple

class Base(NamedTuple):
    x: int

class Child(Base):
    def method(self):
        super()
```

And regular classes that don't inherit from `NamedTuple` at all can use `super()` as normal:

```py
class Regular:
    def method(self):
        super()  # fine
```

Using `super()` on a `NamedTuple` class also works fine if it occurs outside the class:

```py
from typing import NamedTuple

class F(NamedTuple):
    x: int

super(F, F(42))  # fine
```

## NamedTuples cannot have field names starting with underscores

```py
from typing import NamedTuple

class Foo(NamedTuple):
    # snapshot: invalid-named-tuple
    _bar: int

class Bar(NamedTuple):
    x: int

class Baz(Bar):
    _whatever: str  # `Baz` is not a NamedTuple class, so this is fine
```

```snapshot
error[invalid-named-tuple]: NamedTuple field name cannot start with an underscore
 --> src/mdtest_snippet.py:5:5
  |
5 |     _bar: int
  |     ^^^^^^^^^ Class definition will raise `TypeError` at runtime due to this field
```

The same validation applies to the functional `typing.NamedTuple` syntax:

```py
from typing import NamedTuple

# snapshot: invalid-named-tuple
Underscore = NamedTuple("Underscore", [("_x", int), ("y", str)])
reveal_type(Underscore)  # revealed: <class 'Underscore'>
```

```snapshot
error[invalid-named-tuple]: Field name `_x` in `NamedTuple()` cannot start with an underscore
  --> src/mdtest_snippet.py:15:39
   |
15 | Underscore = NamedTuple("Underscore", [("_x", int), ("y", str)])
   |                                       ^^^^^^^^^^^^^^^^^^^^^^^^^ Will raise `ValueError` at runtime
```

```py
# snapshot: invalid-named-tuple
Keyword = NamedTuple("Keyword", [("x", int), ("class", str)])
reveal_type(Keyword)  # revealed: <class 'Keyword'>
```

```snapshot
error[invalid-named-tuple]: Field name `class` in `NamedTuple()` cannot be a Python keyword
  --> src/mdtest_snippet.py:18:33
   |
18 | Keyword = NamedTuple("Keyword", [("x", int), ("class", str)])
   |                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Will raise `ValueError` at runtime
```

```py
# snapshot: invalid-named-tuple
Duplicate = NamedTuple("Duplicate", [("x", int), ("y", str), ("x", float)])
reveal_type(Duplicate)  # revealed: <class 'Duplicate'>
```

```snapshot
error[invalid-named-tuple]: Duplicate field name `x` in `NamedTuple()`
  --> src/mdtest_snippet.py:21:37
   |
21 | Duplicate = NamedTuple("Duplicate", [("x", int), ("y", str), ("x", float)])
   |                                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Field `x` already defined; will raise `ValueError` at runtime
```

```py
# snapshot: invalid-named-tuple
Invalid = NamedTuple("Invalid", [("not valid", int), ("ok", str)])
reveal_type(Invalid)  # revealed: <class 'Invalid'>
```

```snapshot
error[invalid-named-tuple]: Field name `not valid` in `NamedTuple()` is not a valid identifier
  --> src/mdtest_snippet.py:24:33
   |
24 | Invalid = NamedTuple("Invalid", [("not valid", int), ("ok", str)])
   |                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Will raise `ValueError` at runtime
```

## NamedTuple fields cannot be qualified with `ClassVar` or `Final`

Type checkers reject `ClassVar` and `Final` qualifiers on `NamedTuple` fields. When annotations are
evaluated eagerly, passing these qualifiers to `typing._type_check` also raises `TypeError` while
the class is defined.

```py
from typing import ClassVar, Final, NamedTuple

class Foo(NamedTuple):
    # error: [invalid-named-tuple] "Type qualifier `ClassVar` is not allowed on NamedTuple field `a`"
    a: ClassVar[int]
    # error: [invalid-named-tuple] "Type qualifier `Final` is not allowed on NamedTuple field `b`"
    b: Final[str] = "foo"
    # error: [invalid-named-tuple] "Type qualifier `ClassVar` is not allowed on NamedTuple field `c`"
    # error: [invalid-named-tuple] "Type qualifier `Final` is not allowed on NamedTuple field `c`"
    # error: [redundant-final-classvar] "Combining `ClassVar` and `Final` is redundant"
    c: ClassVar[Final[int]]
```

An unsubscripted qualifier is rejected for the same reason:

```py
from typing import ClassVar, NamedTuple

class Bare(NamedTuple):
    # error: [invalid-named-tuple] "Type qualifier `ClassVar` is not allowed on NamedTuple field `x`"
    x: ClassVar
```

A class that inherits from a `NamedTuple` class is an ordinary class at runtime, so it may use both
qualifiers freely:

```py
from typing import ClassVar, Final, NamedTuple

class Base(NamedTuple):
    x: int

class Sub(Base):
    y: ClassVar[int] = 1
    z: Final[str] = "z"
```

The full diagnostic points at the offending field:

```py
from typing import ClassVar, NamedTuple

class Snapshot(NamedTuple):
    # snapshot
    a: ClassVar[int]
```

```snapshot
error[invalid-named-tuple]: Type qualifier `ClassVar` is not allowed in a NamedTuple field
  --> src/mdtest_snippet.py:29:5
   |
29 |     a: ClassVar[int]
   |     ^^^^^^^^^^^^^^^^
```

## NamedTuple qualifiers and redeclared symbols

A later method declaration does not change the field annotation processed by `NamedTuple`.

```py
from typing import Final, NamedTuple

class Redeclared(NamedTuple):
    # error: [invalid-named-tuple] "Type qualifier `Final` is not allowed on NamedTuple field `x`"
    x: Final[int]

    def x(self) -> int:
        return 1
```

## NamedTuple qualifiers in conditional declarations

When only one branch qualifies a field, the diagnostic points to the declaration in that branch.

```py
from typing import Final, NamedTuple

def condition() -> bool:
    return True

class Conditional(NamedTuple):
    if condition():
        y: int
    else:
        # error: [invalid-named-tuple] "Type qualifier `Final` is not allowed on NamedTuple field `y`"
        y: Final[int]
```

Statically unreachable qualified declarations are ignored:

```py
class Unreachable(NamedTuple):
    if False:
        hidden: Final[int]
    visible: int
```

## NamedTuple qualifiers in deferred annotations

The restriction still applies when annotation evaluation is postponed. The diagnostic does not claim
that defining the class will fail at runtime, because Python stores a forward reference in this
case.

```py
from __future__ import annotations

from typing import Final, NamedTuple

class Deferred(NamedTuple):
    # snapshot
    x: Final[int]
```

```snapshot
error[invalid-named-tuple]: Type qualifier `Final` is not allowed in a NamedTuple field
 --> src/mdtest_snippet.py:7:5
  |
7 |     x: Final[int]
  |     ^^^^^^^^^^^^^
```

## NamedTuple qualifiers in quoted and wrapped annotations

Explicitly quoted and `Annotated` field annotations are rejected for the same static reason:

```py
from typing import Annotated, Final, NamedTuple

class Quoted(NamedTuple):
    # error: [invalid-named-tuple] "Type qualifier `Final` is not allowed on NamedTuple field `x`"
    x: "Final[int]"

class Wrapped(NamedTuple):
    # error: [invalid-named-tuple] "Type qualifier `Final` is not allowed on NamedTuple field `x`"
    x: Annotated[Final[int], "metadata"]
```

## Prohibited NamedTuple attributes

`NamedTuple` classes have certain synthesized attributes that cannot be overwritten. Attempting to
assign to these attributes (without type annotations) will raise an `AttributeError` at runtime.

```py
from typing import NamedTuple

class F(NamedTuple):
    x: int

    # error: [invalid-named-tuple] "Cannot overwrite NamedTuple attribute `_asdict`"
    _asdict = 42

    # error: [invalid-named-tuple] "Cannot overwrite NamedTuple attribute `_make`"
    _make = "foo"

    # error: [invalid-named-tuple] "Cannot overwrite NamedTuple attribute `_replace`"
    _replace = lambda self: self

    # error: [invalid-named-tuple] "Cannot overwrite NamedTuple attribute `_fields`"
    _fields = ()

    # error: [invalid-named-tuple] "Cannot overwrite NamedTuple attribute `_field_defaults`"
    _field_defaults = {}

    # error: [invalid-named-tuple] "Cannot overwrite NamedTuple attribute `__new__`"
    __new__ = None

    # error: [invalid-named-tuple] "Cannot overwrite NamedTuple attribute `__init__`"
    __init__ = None

    # error: [invalid-named-tuple] "Cannot overwrite NamedTuple attribute `__getnewargs__`"
    __getnewargs__ = None
```

However, other attributes (including those starting with underscores) can be assigned without error:

```py
from typing import NamedTuple

class G(NamedTuple):
    x: int

    # These are fine (not prohibited attributes)
    _custom = 42
    __custom__ = "ok"
    regular_attr = "value"
```

Note that type-annotated attributes become NamedTuple fields, not attribute overrides. They are not
flagged as prohibited attribute overrides (though field names starting with `_` are caught by the
underscore field name check):

```py
from typing import NamedTuple

class H(NamedTuple):
    x: int
    # This is a field declaration, not an override. It's not flagged as an override,
    # but is flagged because field names cannot start with underscores.
    # error: [invalid-named-tuple] "NamedTuple field `_asdict` cannot start with an underscore"
    _asdict: int = 0
```

The check also applies to assignments within conditional blocks:

```py
from typing import NamedTuple

class I(NamedTuple):
    x: int

    if True:
        # error: [invalid-named-tuple] "Cannot overwrite NamedTuple attribute `_asdict`"
        _asdict = 42
```

Method definitions with prohibited names are also flagged:

```py
from typing import NamedTuple

class J(NamedTuple):
    x: int

    # error: [invalid-named-tuple] "Cannot overwrite NamedTuple attribute `_asdict`"
    def _asdict(self):
        return {}

    @classmethod
    # error: [invalid-named-tuple] "Cannot overwrite NamedTuple attribute `_make`"
    def _make(cls, iterable):
        return cls(*iterable)
```

Classes that inherit from a `NamedTuple` class (but don't directly inherit from `NamedTuple`) are
not subject to these restrictions:

```py
from typing import NamedTuple

class Base(NamedTuple):
    x: int

class Child(Base):
    # This is fine - Child is not directly a NamedTuple
    _asdict = 42
```

## `NamedTuple` with `@dataclass` decorator

Applying `@dataclass` to a `NamedTuple` class is invalid. An exception will be raised when
instantiating the class at runtime:

```py
from dataclasses import dataclass
from typing import NamedTuple

@dataclass
# error: [invalid-dataclass] "`NamedTuple` class `Foo` cannot be decorated with `@dataclass`"
class Foo(NamedTuple):
    x: int
    y: str
```

The same error occurs with `dataclasses.dataclass` used with parentheses:

```py
from dataclasses import dataclass
from typing import NamedTuple

@dataclass()
# error: [invalid-dataclass]
class Bar(NamedTuple):
    x: int
```

It also applies when using `frozen=True` or other dataclass parameters:

```py
from dataclasses import dataclass
from typing import NamedTuple

@dataclass(frozen=True)
# error: [invalid-dataclass]
class Baz(NamedTuple):
    x: int
```

Classes that inherit from a `NamedTuple` class also cannot be decorated with `@dataclass`:

```py
from dataclasses import dataclass
from typing import NamedTuple

class Base(NamedTuple):
    x: int

@dataclass
# error: [invalid-dataclass]
class Child(Base):
    y: str
```

The same restriction applies to classes inheriting from functional namedtuples:

```py
from dataclasses import dataclass
from collections import namedtuple
from typing import NamedTuple

@dataclass
# error: [invalid-dataclass]
class Foo(namedtuple("Foo", ["x", "y"])):
    pass

@dataclass
# error: [invalid-dataclass]
class Bar(NamedTuple("Bar", [("x", int), ("y", str)])):
    pass
```

The same applies when using `dataclass` as a function on a functional `NamedTuple`:

```py
from dataclasses import dataclass
from typing import NamedTuple

# error: [invalid-dataclass] "Cannot use `dataclass()` on a `NamedTuple` class"
X = dataclass(NamedTuple("X", [("x", int)]))
```

## Edge case: multiple reachable definitions with distinct issues

```py
from typing import NamedTuple

def coinflip() -> bool:
    return True

class Foo(NamedTuple):
    if coinflip():
        _asdict: bool  # snapshot: invalid-named-tuple
    else:
        # TODO: there should only be one diagnostic here...
        #
        # snapshot: invalid-named-tuple
        # snapshot: invalid-named-tuple
        _asdict = True
```

```snapshot
error[invalid-named-tuple]: NamedTuple field name cannot start with an underscore
 --> src/mdtest_snippet.py:8:9
  |
8 |         _asdict: bool  # snapshot: invalid-named-tuple
  |         ^^^^^^^^^^^^^ Class definition will raise `TypeError` at runtime due to this field

error[invalid-named-tuple]: Cannot overwrite NamedTuple attribute `_asdict`
  --> src/mdtest_snippet.py:14:9
   |
14 |         _asdict = True
   |         ^^^^^^^
info: This will cause the class creation to fail at runtime

error[invalid-named-tuple]: Cannot overwrite NamedTuple attribute `_asdict`
  --> src/mdtest_snippet.py:14:9
   |
14 |         _asdict = True
   |         ^^^^^^^
info: This will cause the class creation to fail at runtime
```

## `super().__new__` in `NamedTuple` subclasses

This is a regression test for <https://github.com/astral-sh/ty/issues/2522>.

```py
from typing import NamedTuple, Generic, TypeVar
from typing_extensions import Self

class Base(NamedTuple):
    x: int
    y: int

class Child(Base):
    def __new__(cls, x: int, y: int) -> Self:
        instance = super().__new__(cls, x, y)
        reveal_type(instance)  # revealed: Self@__new__
        return instance

reveal_type(Child(1, 2))  # revealed: Child

T = TypeVar("T")

class GenericBase(NamedTuple, Generic[T]):
    x: T

class ConcreteChild(GenericBase[str]):
    def __new__(cls, x: str) -> "ConcreteChild":
        instance = super().__new__(cls, x)
        reveal_type(instance)  # revealed: Self@__new__
        return instance

class GenericChild(GenericBase[T]):
    def __new__(cls, x: T) -> Self:
        instance = super().__new__(cls, x)
        reveal_type(instance)  # revealed: Self@__new__
        return instance

reveal_type(GenericChild(x=3.14))  # revealed: GenericChild[float]
```
