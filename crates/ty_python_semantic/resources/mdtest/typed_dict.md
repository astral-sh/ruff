# `TypedDict`

A [`TypedDict`] type represents dictionary objects with a specific set of string keys, and with
specific value types for each valid key. Each string key can be either required or non-required.

## Basic

```toml
[environment]
python-version = "3.12"
```

Here, we define a `TypedDict` using the class-based syntax:

```py
from typing import Optional, TypedDict

class Person(TypedDict):
    name: str
    age: int | None
```

New inhabitants can be created from dict literals. When accessing keys, the correct types should be
inferred based on the `TypedDict` definition:

```py
alice: Person = {"name": "Alice", "age": 30}

reveal_type(alice["name"])  # revealed: Literal["Alice"]
reveal_type(alice["age"])  # revealed: Literal[30]

# error: [invalid-typed-dict-key] "Unknown key "non_existing" for TypedDict `Person`"
reveal_type(alice["non_existing"])  # revealed: Unknown
```

Inhabitants can also be created through a constructor call:

```py
bob = Person(name="Bob", age=25)

reveal_type(bob["name"])  # revealed: str
reveal_type(bob["age"])  # revealed: int | None

# error: [invalid-typed-dict-key] " key "non_existing" for TypedDict `Person`"
reveal_type(bob["non_existing"])  # revealed: Unknown
```

Functional `TypedDict`s with non-identifier keys should synthesize `__init__` without turning those
keys into invalid named parameters:

```py
from typing import Optional, TypedDict

Config = TypedDict("Config", {"in": int, "x-y": str, "ok": int})
# revealed: Overload[(self: Config, map: Config, /, *, ok: int = ..., **kwargs) -> None, (self: Config, /, *, ok: int, **kwargs) -> None]
reveal_type(Config.__init__)
```

If a dict literal is inferred against a union containing both a `TypedDict` and a plain `dict`,
extra keys accepted by the non-`TypedDict` arm should not trigger eager `TypedDict` diagnostics:

```py
from typing_extensions import Any, TypedDict

class FormatterConfig(TypedDict, total=False):
    format: str

def takes_formatter(config: FormatterConfig | dict[str, Any]) -> None: ...

takes_formatter({"format": "%(message)s"})
takes_formatter({"factory": object(), "facility": "local0"})
```

Methods that are available on `dict`s are also available on `TypedDict`s:

```py
bob.update(age=26)
bob.update({"age": 27})

class NamePatch(TypedDict, total=False, closed=True):
    name: str

name_update: NamePatch = {"name": "Bobby"}
string_key_updates: list[tuple[str, str]] = [("name", "Bobby")]
bad_key_updates: list[tuple[int, str]] = [(1, "Bobby")]

bob.update(name_update)
bob.update({"name": "Robert"})
# error: [invalid-argument-type]
bob.update([("name", "Bobby")])
# error: [invalid-argument-type]
bob.update([("age", 27)])
bob.update(name_update, age=26)
# error: [invalid-argument-type]
bob.update([("name", "Bobby")], age=26)

# error: [invalid-argument-type]
bob.update(age="bad")

# error: [unknown-argument]
bob.update(other=1)

# error: [invalid-argument-type]
bob.update(name_update, age="bad")

# error: [unknown-argument]
bob.update(name_update, other=1)

# error: [invalid-argument-type]
# error: [unknown-typed-dict-constructor-key]
bob.update({"other": 1})

# error: [invalid-argument-type]
# error: [invalid-argument-type]
bob.update({"age": "bad"})

# error: [invalid-argument-type]
bob.update([("other", 1)])

# error: [invalid-argument-type]
bob.update([("age", "bad")])

# error: [invalid-argument-type]
bob.update(string_key_updates)

# error: [invalid-argument-type]
bob.update(bad_key_updates)

Require = TypedDict(
    "Require",
    {"source-path": str, "compiled-module-path": str},
    total=False,
)

requirement: Require = {}
requirement.update({"source-path": "src", "compiled-module-path": "build"})
```

`update()` treats the patch operand as partial even when the target `TypedDict` uses `Required` and
`NotRequired`:

```py
from typing_extensions import NotRequired, Required

class Movie(TypedDict, total=False):
    title: Required[str]
    year: int
    director: NotRequired[str]

class MissingRequiredTitle(TypedDict, total=False, closed=True):
    year: int

movie: Movie = {"title": "Alien"}
missing_required_title: MissingRequiredTitle = {"year": 1986}

movie.update(year=1986)
movie.update(director="Cameron")
movie.update({"title": "Aliens"})
movie.update({"director": "Cameron"})
movie.update(missing_required_title)

# error: [invalid-argument-type]
movie.update(title=1986)

# error: [invalid-argument-type]
# error: [invalid-argument-type]
movie.update({"director": 1986})
```

PEP 584-style immutable updates preserve the `TypedDict` type when the other operand is compatible:

```py
reveal_type(bob | {"age": 27})  # revealed: Person
reveal_type({"age": 27} | bob)  # revealed: Person

class SingleField(TypedDict):
    x: int

both_literals: SingleField = {"x": 1} | {"x": 2}

carol_update = Person(name="Carol", age=31)
reveal_type(bob | carol_update)  # revealed: Person
```

Compatible `TypedDict` subset updates are also accepted for `|=`:

```py
from typing_extensions import TypedDict as ExtensionsTypedDict

class NameOnly(ExtensionsTypedDict, closed=True):
    name: str

name_update: NameOnly = {"name": "Bobby"}

bob |= {"age": 27}
bob |= name_update
```

In-place merges cannot supply read-only items, while non-mutating merges can:

```py
from typing_extensions import NotRequired, ReadOnly, TypedDict

class R(TypedDict):
    readonly: NotRequired[ReadOnly[int]]
    mutable: int

class MutableExtras(TypedDict, extra_items=int): ...
class ReadOnlyExtras(TypedDict, extra_items=ReadOnly[int]): ...

def _(
    r: R,
    another_r: R,
    mutable_extras: MutableExtras,
    readonly_extras: ReadOnlyExtras,
    value: int,
) -> None:
    reveal_type(r | {"readonly": value})  # revealed: R

    # error: [unsupported-operator] "Operator `|=` is not supported between objects of type `R` and `dict[str, int]`"
    r |= {"readonly": value}

    # error: [unsupported-operator] "Operator `|=` is not supported between two objects of type `R`"
    r |= another_r

    r |= {"mutable": value}
    mutable_extras |= {"x": value}

    # error: [unsupported-operator] "Operator `|=` is not supported between objects of type `ReadOnlyExtras` and `dict[str, int]`"
    readonly_extras |= {"x": value}
```

TODO: protocol matching for synthesized `TypedDict.__or__` should also accept these cases:

```py
from typing import Callable, Protocol

class PersonOrNameOnly(Protocol):
    def __or__(self, other: NameOnly) -> Person: ...

class PersonOrNameOnlyAttr(Protocol):
    __or__: Callable[[NameOnly], Person]

def takes_person_or_name_only(x: PersonOrNameOnly) -> None: ...
def takes_person_or_name_only_attr(x: PersonOrNameOnlyAttr) -> None: ...

# TODO: this should pass
# error: [invalid-argument-type] "Argument to function `takes_person_or_name_only` is incorrect: Expected `PersonOrNameOnly`, found `Person`"
takes_person_or_name_only(bob)
# TODO: this should pass
# error: [invalid-argument-type] "Argument to function `takes_person_or_name_only_attr` is incorrect: Expected `PersonOrNameOnlyAttr`, found `Person`"
takes_person_or_name_only_attr(bob)
```

When the other operand is not compatible with the `TypedDict`, the result falls back to the normal
`dict.__or__` return type:

```py
# Incompatible value type for a key
reveal_type(bob | {"name": 42})  # revealed: dict[str, object]
reveal_type({"name": 42} | bob)  # revealed: dict[str, object]

# Key not present in the TypedDict
reveal_type(bob | {"unknown_key": 1})  # revealed: dict[str, object]
reveal_type({"unknown_key": 1} | bob)  # revealed: dict[str, object]

# error: [unsupported-operator] "Operator `|=` is not supported between objects of type `Person` and `dict[str, int]`"
bob |= {"unknown_key": 1}
```

`TypedDict` keys do not have to be string literals, as long as they can be statically determined
(inferred to be of type string `Literal`).

```py
from typing import Literal, Final

NAME = "name"
AGE = "age"

def non_literal() -> str:
    return "name"

def name_or_age() -> Literal["name", "age"]:
    return "name"

carol: Person = {NAME: "Carol", AGE: 20}

reveal_type(carol[NAME])  # revealed: str
# error: [non-literal-typed-dict-key] "TypedDict `Person` can only be subscripted with a string literal key, got key of type `str`"
reveal_type(carol[non_literal()])  # revealed: Unknown
reveal_type(carol[name_or_age()])  # revealed: str | int | None

FINAL_NAME: Final = "name"
FINAL_AGE: Final = "age"

def _():
    carol: Person = {FINAL_NAME: "Carol", FINAL_AGE: 20}

CAPITALIZED_NAME = "Name"

# error: [unknown-typed-dict-constructor-key] "Unknown key "Name" for TypedDict `Person` - did you mean "name"?"
# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `Person` constructor"
dave: Person = {CAPITALIZED_NAME: "Dave", "age": 20}

def age() -> Literal["age"] | None:
    return "age"

eve: Person = {"na" + "me": "Eve", age() or "age": 20}
```

The construction of a `TypedDict` is checked for type correctness:

```py
# error: [invalid-argument-type] "Invalid argument to key "name" with declared type `str` on TypedDict `Person`"
eve1a: Person = {"name": b"Eve", "age": None}

# error: [invalid-argument-type] "Invalid argument to key "name" with declared type `str` on TypedDict `Person`"
eve1b = Person(name=b"Eve", age=None)

reveal_type(eve1a)  # revealed: Person
reveal_type(eve1b)  # revealed: Person

# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `Person` constructor"
eve2a: Person = {"age": 22}

# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `Person` constructor"
eve2b = Person(age=22)

reveal_type(eve2a)  # revealed: Person
reveal_type(eve2b)  # revealed: Person

# error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `Person`"
eve3a: Person = {"name": "Eve", "age": 25, "extra": True}

# error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `Person`"
eve3b = Person(name="Eve", age=25, extra=True)

reveal_type(eve3a)  # revealed: Person
reveal_type(eve3b)  # revealed: Person
```

Constructor calls with multiple positional arguments should be rejected, including for empty
`TypedDict`s:

```py
class Empty(TypedDict):
    pass

# error: [too-many-positional-arguments] "Too many positional arguments to TypedDict `Empty` constructor: expected 1, got 2"
Empty({}, {})

# error: [too-many-positional-arguments] "Too many positional arguments to TypedDict `Person` constructor: expected 1, got 2"
Person({}, {})
```

Variadic positional arguments should not panic during `TypedDict` constructor preparation:

```py
class Empty(TypedDict):
    pass

args = []

Empty(*args)
Empty(*)  # error: [invalid-syntax] "Expected an expression"
```

Also, the value types ​​declared in a `TypedDict` affect generic call inference:

```py
class Plot(TypedDict):
    y: list[int | None]
    x: list[int | None] | None

plot1: Plot = {"y": [1, 2, 3], "x": None}

def homogeneous_list[T](*args: T) -> list[T]:
    return list(args)

reveal_type(homogeneous_list(1, 2, 3))  # revealed: list[int]
plot2: Plot = {"y": homogeneous_list(1, 2, 3), "x": None}
reveal_type(plot2["y"])  # revealed: list[int | None]

plot3: Plot = {"y": homogeneous_list(1, 2, 3), "x": homogeneous_list(1, 2, 3)}
reveal_type(plot3["y"])  # revealed: list[int | None]
reveal_type(plot3["x"])  # revealed: list[int | None]

plot3["y"] = homogeneous_list(1, 2, 3)
reveal_type(plot3["y"])  # revealed: list[int | None]

reveal_type(plot1 | {"y": homogeneous_list(1, 2, 3)})  # revealed: Plot
reveal_type({"y": homogeneous_list(1, 2, 3)} | plot1)  # revealed: Plot

Y = "y"
X = "x"

plot4: Plot = {Y: [1, 2, 3], X: None}
plot5: Plot = {Y: homogeneous_list(1, 2, 3), X: None}

reveal_type(plot1 | {Y: homogeneous_list(1, 2, 3)})  # revealed: Plot
reveal_type({Y: homogeneous_list(1, 2, 3)} | plot1)  # revealed: Plot

class Items(TypedDict):
    items: list[int | str]

items1: Items = {"items": homogeneous_list(1, 2, 3)}
ITEMS = "items"
items2: Items = {ITEMS: homogeneous_list(1, 2, 3)}
```

Assignments to keys are also validated:

```py
# error: [invalid-assignment] "Invalid assignment to key "name" with declared type `str` on TypedDict `Person`: value of type `None`"
alice["name"] = None

# error: [invalid-assignment] "Invalid assignment to key "name" with declared type `str` on TypedDict `Person`: value of type `None`"
bob["name"] = None
```

Assignments to non-existing keys are disallowed:

```py
# error: [invalid-typed-dict-key] "Unknown key "extra" for TypedDict `Person`"
alice["extra"] = True

# error: [invalid-typed-dict-key] "Unknown key "extra" for TypedDict `Person`"
bob["extra"] = True
```

## Unpacked assignments to `TypedDict` variables

This is a regression test for a bug in an early implementation of precise annotations for unpacked
assignments.

When a dictionary literal is assigned directly to a `TypedDict` variable, ty checks the literal
against the variable's type and suppresses the assignment diagnostic to avoid reporting the same
error twice. A dictionary literal inside an unpacked value does not receive that type context, so
this more specific diagnostic is never emitted.

The early implementation passed the inner dictionary to the duplicate-diagnostic check after
identifying it for the primary annotation. This incorrectly suppressed the assignment diagnostic as
well, causing ty to report no error for an incompatible dictionary.

```py
from typing import TypedDict

class Payload(TypedDict):
    value: int

payload: Payload
payload, other = ({"value": "wrong"}, 0)  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Object of type `dict[str, str]` is not assignable to `Payload`
 --> src/mdtest_snippet.py:7:19
  |
6 | payload: Payload
  |          ------- Declared type
7 | payload, other = ({"value": "wrong"}, 0)  # snapshot: invalid-assignment
  | -------           ^^^^^^^^^^^^^^^^^^ Incompatible value of type `dict[str, str]`
  | |
  | Assigned to this variable
```

## Nested `TypedDict`

Nested `TypedDict` fields are also supported.

```py
from typing import TypedDict

class Inner(TypedDict):
    name: str
    age: int | None

class Person(TypedDict):
    inner: Inner
```

```py
alice: Person = {"inner": {"name": "Alice", "age": 30}}

reveal_type(alice["inner"]["name"])  # revealed: Literal["Alice"]
reveal_type(alice["inner"]["age"])  # revealed: Literal[30]

# error: [invalid-typed-dict-key] "Unknown key "non_existing" for TypedDict `Inner`"
reveal_type(alice["inner"]["non_existing"])  # revealed: Unknown

# error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `Inner`"
alice: Person = {"inner": {"name": "Alice", "age": 30, "extra": 1}}

class Box(TypedDict):
    inner: Inner

box: Box = {"inner": {"name": "Alice", "age": 30}}
reveal_type(box | {"inner": {"age": 31, "name": "Alice"}})  # revealed: Box
reveal_type({"inner": {"age": 31, "name": "Alice"}} | box)  # revealed: Box
```

## Validation of `TypedDict` construction

```py
from typing import TypedDict

class Person(TypedDict):
    name: str
    age: int | None

class House:
    owner: Person

house = House()

def accepts_person(p: Person) -> None:
    pass
```

The following constructions of `Person` are all valid:

```py
alice1: Person = {"name": "Alice", "age": 30}
Person(name="Alice", age=30)
Person({"name": "Alice", "age": 30})

accepts_person({"name": "Alice", "age": 30})
house.owner = {"name": "Alice", "age": 30}
```

TypedDict constructor validation should not duplicate diagnostics emitted by argument inference:

```py
from typing import TypedDict

class TD(TypedDict):
    x: int

# error: [unresolved-reference] "Name `missing` used when not defined"
TD(x=missing)
```

TypedDict constructor validation should respect string-valued constants used as keys in positional
dict literals:

```py
from typing import Final, TypedDict

VALUE_KEY: Final = "value"

class Record(TypedDict):
    value: str

Record({VALUE_KEY: "x"})
```

TypedDict constructor validation should combine positional dict literals with keyword arguments:

```py
from typing import TypedDict

class TD(TypedDict):
    x: int
    y: str

# error: [invalid-argument-type] "Invalid argument to key "x" with declared type `int` on TypedDict `TD`: value of type `Literal["foo"]`"
TD({"x": "foo"}, y="bar")
```

TypedDict constructor validation should preserve string-valued constant keys in mixed calls:

```py
from typing import Final, TypedDict

VALUE_KEY: Final = "value"

class Record(TypedDict):
    value: str
    count: int

Record({VALUE_KEY: "x"}, count=1)

# error: [invalid-argument-type] "Invalid argument to key "value" with declared type `str` on TypedDict `Record`: value of type `Literal[1]`"
Record({VALUE_KEY: 1}, count=1)
```

Keyword arguments should override a positional mapping, and `TypedDict` constructor inputs should
preserve shared required keys:

```py
from typing import TypedDict

class ChildWithOptionalCount(TypedDict, total=False):
    count: int

ChildWithOptionalCount({"count": "wrong"}, count=1)

class Base(TypedDict):
    name: str

class ChildKwargs(TypedDict):
    name: str
    count: int

class MaybeName(TypedDict, total=False):
    name: str

def _(
    base: Base,
    maybe_name: MaybeName,
):
    ChildKwargs(base, count=1)
    ChildKwargs(**base, count=1)

    # error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `ChildKwargs` constructor"
    ChildKwargs(**maybe_name, count=1)
```

TypedDict constructor validation should support unpacked dict literals with non-identifier keys:

```py
from typing import TypedDict

KeywordTD = TypedDict("KeywordTD", {"in": int, "x-y": int})

KeywordTD(**{"in": 1, "x-y": 2})

# error: [missing-typed-dict-key] "Missing required key 'x-y' in TypedDict `KeywordTD` constructor"
KeywordTD(**{"in": 1})

# error: [invalid-argument-type] "Invalid argument to key "in" with declared type `int` on TypedDict `KeywordTD`: value of type `Literal["bad"]`"
KeywordTD(**{"in": "bad", "x-y": 2})

# error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `KeywordTD`"
KeywordTD(**{"in": 1, "x-y": 2, "extra": 3})
```

Malformed unpacked keyword literals should still trigger the shared `**kwargs` validation:

```py
from typing import TypedDict

class SharedKwargsTD(TypedDict):
    x: int

# error: [invalid-argument-type]
# error: [unknown-typed-dict-constructor-key] "TypedDict `SharedKwargsTD` requires string keys, got key of type `Literal[1]`"
SharedKwargsTD(**{"x": 1, 1: 2})

# error: [invalid-argument-type]
SharedKwargsTD(**{"x": 1, **42})
```

TypedDict positional arguments in mixed constructors should validate their declared keys:

```py
from typing import TypedDict

class Target(TypedDict):
    a: int
    b: int

class Source(TypedDict):
    a: int

class BadSource(TypedDict):
    a: str

class MaybeSource(TypedDict, total=False):
    a: int

class WiderSource(TypedDict):
    a: int
    extra: str

class WiderBadSource(TypedDict):
    a: str
    extra: str

def _(
    source: Source,
    bad: BadSource,
    maybe: MaybeSource,
    wide: WiderSource,
    wide_bad: WiderBadSource,
    cond: bool,
):
    Target(source, b=2)
    Target(source if cond else {"a": 1}, b=2)
    Target(source if cond else {"a": 1, "b": 0}, b=2)
    Target(source if cond else {"a": 1, "b": "shadowed"}, b=2)
    Target(wide, b=2)

    # error: [invalid-argument-type] "Invalid argument to key "a" with declared type `int` on TypedDict `Target`: value of type `str`"
    Target(bad, b=2)

    # error: [invalid-argument-type] "Invalid argument to key "a" with declared type `int` on TypedDict `Target`: value of type `str`"
    Target(wide_bad, b=2)

    # error: [missing-typed-dict-key] "Missing required key 'a' in TypedDict `Target` constructor"
    Target(maybe, b=2)
```

When copying a `TypedDict`, we still check keyword overrides for invalid values and duplicate
arguments.

```py
def _(target: Target):
    reveal_type(Target(target, b=2))  # revealed: Target
    Target(target, b="wrong")  # error: [invalid-argument-type]
    Target(target, **{"b": 1}, b=2)  # error: [parameter-already-assigned]
```

The positional argument still gets the declared types of fields that the keywords leave intact. Here
the constructor supplies the lambda's parameter type and replaces the original `count`.

```py
from typing import Callable

class Factory(TypedDict):
    make: Callable[[int], str]
    count: int

def _(factory: Factory, cond: bool):
    Factory(
        factory if cond else {"make": lambda n: str(reveal_type(n)), "count": "ignored"},  # revealed: int
        count=1,
    )
```

An unannotated dictionary keeps its inferred type. The diagnostic shows the keys left after the
overrides.

```py
def _():
    mapping = {}
    mapping["a"] = 1
    # error: [invalid-argument-type] "Argument of type `dict[str, int]` is not assignable to `<TypedDict with items 'a'>`"
    Target(mapping, b=2)
    reveal_type(mapping)  # revealed: dict[str, int]
```

Mixed constructors should stay lenient for non-`TypedDict` positional mappings once the keyword
arguments cover the full schema:

```py
from typing import TypedDict

class FullFromKeywords(TypedDict):
    a: int

def _(mapping: dict[str, str]):
    FullFromKeywords(mapping, a=1)
```

All of these are missing the required `age` field:

```py
# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `Person` constructor"
alice2: Person = {"name": "Alice"}

# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `Person` constructor"
Person(name="Alice")

# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `Person` constructor"
Person({"name": "Alice"})

# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `Person` constructor"
# error: [invalid-argument-type]
accepts_person({"name": "Alice"})

# TODO: this should report the missing required key, as above
#
# error: [invalid-assignment]
house.owner = {"name": "Alice"}

a_person: Person
# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `Person` constructor"
a_person = {"name": "Alice"}
```

Constructor validation should also run when the call target is a generic alias or a `type[...]`
value:

```py
from typing import Generic, TypeVar, TypedDict

T = TypeVar("T")

class MyGenTD(TypedDict, Generic[T]):
    a: int
    b: T

class MyTD(TypedDict):
    a: int

MyStrTD = MyGenTD[str]

# error: [invalid-argument-type] "Invalid argument to key "a""
x = MyStrTD(a="foo", b="ok")

# No error: `a` is int, `b` is str (matches T=str)
w = MyStrTD(a=1, b="ok")

# error: [invalid-argument-type] "Invalid argument to key "b""
v = MyStrTD(a=1, b=42)

# error: [invalid-argument-type]
y = MyTD(a="foo")

def _(ATD: type[MyTD]):
    # error: [invalid-argument-type]
    z = ATD(a="foo")
```

All of these have an invalid type for the `name` field:

```py
# error: [invalid-argument-type] "Invalid argument to key "name" with declared type `str` on TypedDict `Person`: value of type `None`"
alice3: Person = {"name": None, "age": 30}

# error: [invalid-argument-type] "Invalid argument to key "name" with declared type `str` on TypedDict `Person`: value of type `None`"
Person(name=None, age=30)

# error: [invalid-argument-type] "Invalid argument to key "name" with declared type `str` on TypedDict `Person`: value of type `None`"
Person({"name": None, "age": 30})

# error: [invalid-argument-type] "Invalid argument to key "name" with declared type `str` on TypedDict `Person`: value of type `None`"
# error: [invalid-argument-type]
accepts_person({"name": None, "age": 30})

# TODO: this should report the invalid value for "name", as above
#
# error: [invalid-assignment]
house.owner = {"name": None, "age": 30}

a_person: Person
# error: [invalid-argument-type] "Invalid argument to key "name" with declared type `str` on TypedDict `Person`: value of type `None`"
a_person = {"name": None, "age": 30}

# error: [invalid-argument-type] "Invalid argument to key "name" with declared type `str` on TypedDict `Person`: value of type `None`"
(a_person := {"name": None, "age": 30})
```

All of these have an extra field that is not defined in the `TypedDict`:

```py
# error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `Person`"
alice4: Person = {"name": "Alice", "age": 30, "extra": True}

# error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `Person`"
Person(name="Alice", age=30, extra=True)

# error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `Person`"
Person({"name": "Alice", "age": 30, "extra": True})

# error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `Person`"
# error: [invalid-argument-type]
accepts_person({"name": "Alice", "age": 30, "extra": True})

# TODO: this should report the unknown key, as above
#
# error: [invalid-assignment]
house.owner = {"name": "Alice", "age": 30, "extra": True}

a_person: Person
# error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `Person`"
a_person = {"name": "Alice", "age": 30, "extra": True}

# error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `Person`"
(a_person := {"name": "Alice", "age": 30, "extra": True})
```

Merged dict literals should preserve required keys contributed by unpacked `TypedDict`s:

```py
from typing import TypedDict

class MergeSource(TypedDict):
    aaa: int
    bbb: int

class MergeTarget(TypedDict):
    aaa: int
    bbb: int
    ccc: int

class MergeExtraSource(TypedDict):
    aaa: int
    bbb: int
    extra: int

def _(source: MergeSource):
    merged: MergeTarget = {**source, "ccc": 3}
    MergeTarget({**source, "ccc": 3})

def _(source: MergeExtraSource):
    # error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `MergeTarget`"
    merged: MergeTarget = {**source, "ccc": 3}

    # error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `MergeTarget`"
    MergeTarget({**source, "ccc": 3})
```

## Built-in `dict` constructors

```py
from collections.abc import Mapping
from typing import Any, TypedDict
from typing_extensions import Never

class TD(TypedDict):
    x: int

class BadTD(TypedDict):
    x: str

x1 = dict(x=1)
reveal_type(x1)  # revealed: dict[str, int]

x2: TD = dict(x=1)
x3: TD = dict(**x2)
reveal_type(x2)  # revealed: TD
reveal_type(x3)  # revealed: TD

x4: TD = dict(x="1")  # error: [invalid-argument-type]
reveal_type(x4)  # revealed: TD

def unpack_invalid_typed_dict(src: BadTD) -> TD:
    # The fast path should validate TypedDict-shaped unpacks even when they are not assignable to
    # the target. That preserves the key-level TypedDict diagnostic instead of falling back to a
    # broad `dict[str, str]` assignment error.
    # error: [invalid-argument-type] "Invalid argument to key "x" with declared type `int` on TypedDict `TD`: value of type `str`"
    return dict(**src)

def return_any_unpack(src: Any) -> TD:
    return dict(**src)

def takes_td(value: TD) -> None:
    pass

def pass_never_unpack(src: Never) -> None:
    takes_td(dict(**src))

def pass_unpack(src: TD) -> None:
    takes_td(dict(**src))

def takes_mapping(value: Mapping[str, object]) -> None:
    pass

def keep_keyword_diagnostics(kwargs: Mapping[str, object]) -> None:
    # The TypedDict-aware `dict(...)` fast path should not lose diagnostics from named keywords
    # when unsupported `**kwargs` forces it to fall back to ordinary dict inference.
    # error: [unresolved-reference] "Name `missing` used when not defined"
    # error: [invalid-assignment]
    value: TD = dict(x=missing, **kwargs)
    takes_mapping(value)

def takes_dict(value: dict[str, object]) -> None: ...
def takes_kwargs(**kwargs: object) -> None: ...
def convert_typed_dict(data: TD) -> None:
    reveal_type(dict(data))  # revealed: dict[str, object]
    takes_dict(dict(data))
    takes_kwargs(**dict(data))

def return_dict() -> TD:
    return dict(x=1)

def return_unpack(src: TD) -> TD:
    return dict(**src)

def return_invalid_literal() -> TD:
    # TODO: ideally, this would only emit the first error, but not `invalid-explicit-return` (like
    # the `return_invalid_dict` case below).
    # error: [missing-typed-dict-key] "Missing required key 'x' in TypedDict `TD` constructor"
    # error: [invalid-explicit-return]
    return {}

def return_invalid_dict() -> TD:
    # error: [missing-typed-dict-key] "Missing required key 'x' in TypedDict `TD` constructor"
    return dict()
```

## Mixed positional and unpacked keyword constructors

These calls mix a positional `TypedDict` argument with unpacked keyword arguments. They should
validate normally and produce ordinary diagnostics:

```py
from typing import Any, TypedDict
from typing_extensions import Never

class MixedTarget(TypedDict):
    x: int
    y: int

class MaybeY(TypedDict, total=False):
    y: int

def _(target: MixedTarget, maybe_y: MaybeY, kwargs: Any, never_kwargs: Never, cond: bool):
    MixedTarget(target, **maybe_y)
    MixedTarget(maybe_y if cond else {}, **kwargs)
    MixedTarget(maybe_y if cond else {}, **never_kwargs)

    # error: [missing-typed-dict-key] "Missing required key 'y' in TypedDict `MixedTarget` constructor"
    MixedTarget({"x": 1}, **maybe_y)

class TD(TypedDict):
    a: int

def _(td: TD):
    TD({"a": "foo"}, **{"a": 1})

    TD({"a": "foo"}, a=1)
    TD({"a": "foo"}, **td)

def _(x: Any):
    TD({"a": "foo"}, **x)

class OptionalOverrideTarget(TypedDict, total=False):
    a: int

class BadOptionalSource(TypedDict):
    a: str

def _(source: BadOptionalSource, kwargs: Any):
    OptionalOverrideTarget(source, **{"a": 1, **kwargs})

class ExplicitDictValueTarget(TypedDict):
    a: int
    b: object

def _(flag: bool):
    ExplicitDictValueTarget({"a": 1} if flag else {"a": 2}, b={"a": 1})
```

Each unpacked value supplies its own keys, even with an explicit keyword between the two.

```py
class Title(TypedDict):
    title: str

class PageCount(TypedDict):
    pages: int

class Book(Title, PageCount):
    available: bool

def _(title: Title, page_count: PageCount):
    Book({}, **title, available=True, **page_count)  # no diagnostic
```

## Union of `TypedDict`

When assigning to a union of `TypedDict` types, the type will be narrowed based on the dictionary
literal:

```py
from typing import TypeVar, TypedDict
from typing_extensions import NotRequired

class Foo(TypedDict):
    foo: int

x1: Foo | None = {"foo": 1}
reveal_type(x1)  # revealed: Foo

# A union with no dict-compatible fallback should still validate eagerly against the
# TypedDict arm.
# error: [missing-typed-dict-key] "Missing required key 'foo' in TypedDict `Foo` constructor"
# error: [unknown-typed-dict-constructor-key] "Unknown key "bar" for TypedDict `Foo`"
x1_bad: Foo | None = {"bar": 1}
reveal_type(x1_bad)  # revealed: Foo | None

class Bar(TypedDict):
    bar: int

x2: Foo | Bar = {"foo": 1}
reveal_type(x2)  # revealed: Foo

# The literal matches `Foo`, but its value expression still has an error.
def _(text: str) -> Foo | Bar:
    # error: [too-many-positional-arguments] "Too many positional arguments to function `len`"
    return {"foo": len(text, text)}

x3: Foo | Bar = {"bar": 1}
reveal_type(x3)  # revealed: Bar

x4: Foo | Bar | None = {"bar": 1}
reveal_type(x4)  # revealed: Bar

# error: [invalid-assignment]
x5: Foo | Bar = {"baz": 1}
reveal_type(x5)  # revealed: Foo | Bar

x5_fallback: Foo | Bar | dict[str, object] = {"baz": 1}
reveal_type(x5_fallback)  # revealed: dict[str, object]

class FooBar1(TypedDict):
    foo: int
    bar: int

class FooBar2(TypedDict):
    foo: int
    bar: int

class FooBar3(TypedDict):
    foo: int
    bar: int
    baz: NotRequired[int]

# Both unpacks contribute different keys; the first candidate rejects the second key.
def _(left: Foo, right: Bar):
    merged: Foo | FooBar1 = {**left, **right}
    reveal_type(merged)  # revealed: FooBar1

    # error: [invalid-assignment]
    neither: Foo | Bar = {**left, **right}

x6: FooBar1 | FooBar2 = {"foo": 1, "bar": 1}
reveal_type(x6)  # revealed: FooBar1 | FooBar2

x7: FooBar1 | FooBar3 = {"foo": 1, "bar": 1}
reveal_type(x7)  # revealed: FooBar1 | FooBar3

x8: FooBar1 | FooBar2 | FooBar3 | None = {"foo": 1, "bar": 1}
reveal_type(x8)  # revealed: FooBar1 | FooBar2 | FooBar3

# Nested peer inference must still observe its speculative diagnostics while the outer dictionary
# is tested against multiple TypedDicts.
class PeerContainer(TypedDict):
    nested: Foo

PeerT = TypeVar("PeerT")

def preserve_peer(value: PeerT) -> PeerT:
    return value

def _(payload: Foo | None):
    # error: [invalid-assignment]
    nested: PeerContainer | Bar = {"nested": preserve_peer(payload or {"unexpected": 1})}
    reveal_type(nested)  # revealed: PeerContainer | Bar
```

In doing so, may have to infer the same type with multiple distinct type contexts:

```py
from typing import TypedDict

class NestedFoo(TypedDict):
    foo: list[FooBar1]

class NestedBar(TypedDict):
    foo: list[FooBar2]

x1: NestedFoo | NestedBar = {"foo": [{"foo": 1, "bar": 1}]}
reveal_type(x1)  # revealed: NestedFoo | NestedBar
```

```py
from collections.abc import Iterable, Mapping
from typing import TypedDict

class TD(TypedDict):
    x: int

IntFloatDict = dict[int, float]
TypedDictOrDict = TD | IntFloatDict
TypedDictOrMapping = TD | Mapping[int, float]

# The `dict[int, float]` fallback should still win when it is wrapped in an alias.
x1: TypedDictOrDict = {1: 5.2}
x2: TypedDictOrMapping = {1: 5.2}

# A `Mapping` fallback should only suppress `TypedDict` diagnostics when it accepts the literal.
# error: [missing-typed-dict-key]
# error: [unknown-typed-dict-constructor-key]
x3: TypedDictOrMapping = {"y": 5.2}

# error: [missing-typed-dict-key]
# error: [unknown-typed-dict-constructor-key]
x4: TypedDictOrMapping = {1: "bad"}

def takes_td_or_iterable(value: TD | Iterable[int]) -> None:
    pass

takes_td_or_iterable({42: 42})
```

When no `TypedDict` element matches, the items are inferred against a dictionary alternative with
type context:

```py
x1: Foo | Bar | dict[str, list[int | str]] = {"other": [1]}
reveal_type(x1)  # revealed: dict[str, list[int | str]]

x2: Foo | dict[str, list[int]] | dict[str, list[int | str]] = {"other": [1]}
reveal_type(x2)  # revealed: dict[str, list[int]] | dict[str, list[int | str]]

def takes_mapping(value: Foo | Mapping[str, list[float]]): ...

takes_mapping({"other": [1]})  # ok
```

When the dictionary literal is narrowed to a single matching `TypedDict` element, any diagnostics
emitted use the types inferred using that element as type context.

```py
from typing import Callable, TypedDict

class IntCallback(TypedDict):
    f: Callable[[int], object]

# revealed: int
x1: IntCallback | str = {"f": lambda value: reveal_type(value)}
reveal_type(x1)  # revealed: IntCallback

class Inner(TypedDict):
    value: int

class Outer(TypedDict):
    inner: Inner

x2: Outer | str = {"inner": reveal_type({"value": 1})}  # revealed: Inner
reveal_type(x2)  # revealed: Outer

x3: Outer | dict[str, object] = {"inner": reveal_type({"value": 1})}  # revealed: Inner
reveal_type(x3)  # revealed: Outer
```

When a literal instead produces a union of `TypedDict` types, diagnostics fall back to the types
inferred without type context.

```py
class StrCallback(TypedDict):
    f: Callable[[str], object]

# revealed: Unknown
x1: IntCallback | StrCallback = {"f": lambda value: reveal_type(value)}
reveal_type(x1)  # revealed: IntCallback | StrCallback
```

## Matching the final value of a tag

When a literal assigns the same key twice, its last value determines which `TypedDict` matches.

```py
from typing import Literal, TypedDict

class Start(TypedDict):
    event: Literal["start"]

class Stop(TypedDict):
    event: Literal["stop"]

event: Start | Stop = {"event": "start", "event": "stop"}
reveal_type(event)  # revealed: Stop
```

An unpack or computed key can also replace an earlier tag.

```py
def _(stop: Stop, key: Literal["event"]):
    unpacked: Start | Stop = {"event": "start", **stop}
    reveal_type(unpacked)  # revealed: Stop
    computed: Start | Stop = {"event": "start", key: "stop"}
    reveal_type(computed)  # revealed: Stop
```

## Union of `TypedDict` behind a type alias

```toml
[environment]
python-version = "3.12"
```

A `TypedDict` is still found when the annotation reaches it through a type alias, including when the
alias resolves to a union and is itself one element of a larger union:

```py
from typing import TypedDict
from typing_extensions import TypeAliasType

class Person(TypedDict):
    name: str
    age: int | None

type PersonAlias = Person
type PersonOrId = Person | int
PersonOrIdAliasType = TypeAliasType("PersonOrIdAliasType", Person | int)

aliased: PersonAlias = {"name": "Alice", "age": 30}
reveal_type(aliased)  # revealed: Person

aliased_in_union: PersonAlias | str = {"name": "Alice", "age": 30}
reveal_type(aliased_in_union)  # revealed: Person

union_alias: PersonOrId = {"name": "Alice", "age": 30}
reveal_type(union_alias)  # revealed: Person

union_alias_in_union: PersonOrId | str = {"name": "Alice", "age": 30}
reveal_type(union_alias_in_union)  # revealed: Person

alias_type_in_union: PersonOrIdAliasType | str = {"name": "Alice", "age": 30}
reveal_type(alias_type_in_union)  # revealed: Person
```

A mapping can accept a literal even when it precedes an aliased `TypedDict`. If the mapping rejects
the literal, the single `TypedDict` still reports errors for its fields.

```py
from collections.abc import Mapping

type Names = Mapping[str, str]

fallback_first: Names | PersonOrId = {"nickname": "Ali"}  # ok

# error: [unknown-typed-dict-constructor-key]
bad_fallback: Names | PersonOrId = {"name": "Alice", "age": 30, "nickname": "Ali"}
```

With multiple `TypedDict`s, a matching field takes precedence over a compatible mapping. Errors in
the chosen field's value are reported once.

```py
class Label(TypedDict):
    label: str

def make_label(name: str) -> str:
    return name

# error: [too-many-positional-arguments]
label: Names | PersonOrId | Label = {"label": make_label("name", "extra")}
reveal_type(label)  # revealed: Label
```

A dictionary constructed with keyword arguments uses the same aliased `TypedDict` context:

```py
constructed: PersonOrId | str = dict(name="Alice", age=30)
reveal_type(constructed)  # revealed: Person
```

Keys are still validated against the aliased `TypedDict`:

```py
# error: [unknown-typed-dict-constructor-key] "Unknown key "nickname" for TypedDict `Person`"
unknown_key: PersonOrId | str = {"name": "Alice", "age": 30, "nickname": "Ali"}
```

Expanding can leave a single `TypedDict` rather than a union, when every arm aliases the same one.
Such an annotation is still validated field by field:

```py
type FirstPerson = Person
type SecondPerson = Person

collapsed: FirstPerson | SecondPerson = {"name": "Alice", "age": 30}
reveal_type(collapsed)  # revealed: Person

collapsed_constructor: FirstPerson | SecondPerson = dict(name="Alice", age=30)
reveal_type(collapsed_constructor)  # revealed: Person

# error: [unknown-typed-dict-constructor-key] "Unknown key "nickname" for TypedDict `Person`"
collapsed_unknown_key: FirstPerson | SecondPerson = {"name": "Alice", "age": 30, "nickname": "Ali"}

collapsed_constructor_unknown_key: FirstPerson | SecondPerson = dict(
    name="Alice",
    age=30,
    # error: [unknown-typed-dict-constructor-key] "Unknown key "nickname" for TypedDict `Person`"
    nickname="Ali",
)
```

The same holds where the annotation is a parameter default or a nested field:

```py
class Team(TypedDict):
    lead: FirstPerson | SecondPerson

# error: [unknown-typed-dict-constructor-key] "Unknown key "nickname" for TypedDict `Person`"
def hire(person: FirstPerson | SecondPerson = {"name": "Alice", "age": 30, "nickname": "Ali"}): ...

# error: [unknown-typed-dict-constructor-key] "Unknown key "nickname" for TypedDict `Person`"
team: Team = {"lead": {"name": "Alice", "age": 30, "nickname": "Ali"}}
```

Constructor inference currently ignores compatible non-`TypedDict` union members. This also occurs
without aliases; expansion only exposes the existing limitation:

```py
# TODO: The `dict[str, str]` fallback should accept this constructor without errors.
# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `Person` constructor"
# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `Person` constructor"
# error: [unknown-typed-dict-constructor-key] "Unknown key "other" for TypedDict `Person`"
accepted_by_fallback: PersonOrId | dict[str, str] = dict(other="x")

# TODO: This should reveal `dict[str, str]`, not `Person`.
reveal_type(accepted_by_fallback)  # revealed: Person
```

The same limitation applies to arguments, return values, and nested `TypedDict` fields:

```py
class Roster(TypedDict):
    lead: PersonOrId | dict[str, str]

def takes_fallback(value: PersonOrId | dict[str, str]) -> None: ...

# TODO: The `dict[str, str]` fallback should accept this argument without errors.
# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `Person` constructor"
# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `Person` constructor"
# error: [unknown-typed-dict-constructor-key] "Unknown key "other" for TypedDict `Person`"
takes_fallback(dict(other="x"))

def returns_fallback() -> PersonOrId | dict[str, str]:
    # TODO: The `dict[str, str]` fallback should accept this return without errors.
    # error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `Person` constructor"
    # error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `Person` constructor"
    # error: [unknown-typed-dict-constructor-key] "Unknown key "other" for TypedDict `Person`"
    return dict(other="x")

# TODO: The `dict[str, str]` fallback should accept this nested value without errors.
# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `Person` constructor"
# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `Person` constructor"
# error: [unknown-typed-dict-constructor-key] "Unknown key "other" for TypedDict `Person`"
nested_fallback: Roster = {"lead": dict(other="x")}
```

Broader fallback types are also ignored:

```py
from typing import Any, Mapping

# TODO: The `Any` fallback should accept this constructor without errors.
# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `Person` constructor"
# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `Person` constructor"
# error: [unknown-typed-dict-constructor-key] "Unknown key "other" for TypedDict `Person`"
any_fallback: PersonOrId | Any = dict(other="x")

# TODO: The `Mapping[str, str]` fallback should accept this constructor without errors.
# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `Person` constructor"
# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `Person` constructor"
# error: [unknown-typed-dict-constructor-key] "Unknown key "other" for TypedDict `Person`"
mapping_fallback: PersonOrId | Mapping[str, str] = dict(other="x")
```

A constructor with an invalid key is correctly validated when no union member provides a compatible
dictionary fallback, whether the alias appears directly or in a larger union:

```py
# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `Person` constructor"
# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `Person` constructor"
# error: [unknown-typed-dict-constructor-key] "Unknown key "other" for TypedDict `Person`"
no_fallback: PersonOrId = dict(other="x")

# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `Person` constructor"
# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `Person` constructor"
# error: [unknown-typed-dict-constructor-key] "Unknown key "other" for TypedDict `Person`"
invalid_constructor: PersonOrId | str = dict(other="x")
```

## Overload selection with an aliased `TypedDict`

```toml
[environment]
python-version = "3.12"
```

A dictionary literal selects the matching overload when its `TypedDict` type is nested inside a
union-valued alias:

```py
from typing import TypedDict, assert_type, overload

class Payload(TypedDict):
    required: int

type PayloadOrInt = Payload | int

@overload
def select(value: PayloadOrInt | str) -> str: ...
@overload
def select(value: float) -> bytes: ...
def select(value: object) -> object:
    return str(value)

assert_type(select({"required": 1}), str)
```

## `TypedDict` behind a `TypeAliasType` alias on Python 3.11

```toml
[environment]
python-version = "3.11"
```

Expansion is not tied to the `type` statement. `TypeAliasType` is expanded the same way on versions
that predate it, and the `TypedDict` behind one is still found and validated:

```py
from typing import TypedDict
from typing_extensions import TypeAliasType

class Person(TypedDict):
    name: str
    age: int | None

PersonOrId = TypeAliasType("PersonOrId", Person | int)

union_alias_in_union: PersonOrId | str = {"name": "Alice", "age": 30}
reveal_type(union_alias_in_union)  # revealed: Person
```

Dictionary constructors use the same aliased `TypedDict` context:

```py
constructed: PersonOrId | str = dict(name="Alice", age=30)
reveal_type(constructed)  # revealed: Person
```

Both dictionary literals and constructors reject unknown keys:

```py
# error: [unknown-typed-dict-constructor-key] "Unknown key "nickname" for TypedDict `Person`"
unknown_key: PersonOrId | str = {"name": "Alice", "age": 30, "nickname": "Ali"}

# error: [unknown-typed-dict-constructor-key] "Unknown key "nickname" for TypedDict `Person`"
invalid_constructor: PersonOrId | str = dict(name="Alice", age=30, nickname="Ali")
```

## Type ignore compatibility issues

Users should be able to ignore TypedDict validation errors with `# type: ignore`

```py
from typing import TypedDict

class Person(TypedDict):
    name: str
    age: int

alice_bad: Person = {"name": None}  # type: ignore
Person(name=None, age=30)  # type: ignore
Person(name="Alice", age=30, extra=True)  # type: ignore

class NamedPerson(TypedDict):
    name: str

class IgnoredNamedPerson(NamedPerson):
    name: int  # type: ignore

class SpecificallyIgnoredNamedPerson(NamedPerson):
    name: int  # type: ignore[ty:invalid-typed-dict-field]
```

## Positional dictionary constructor pattern

The positional dictionary constructor pattern (used by libraries like strawberry) should work
correctly:

```py
from typing import TypedDict

class User(TypedDict):
    name: str
    age: int

# Valid usage - all required fields provided
user1 = User({"name": "Alice", "age": 30})

# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `User` constructor"
user2 = User({"name": "Bob"})

# error: [invalid-argument-type] "Invalid argument to key "name" with declared type `str` on TypedDict `User`: value of type `None`"
user3 = User({"name": None, "age": 25})

# error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `User`"
user4 = User({"name": "Charlie", "age": 30, "extra": True})
```

## Constructing TypedDict from existing TypedDict

A `TypedDict` can be constructed from an existing `TypedDict` of the same type using either
positional argument passing or keyword unpacking:

```py
from typing import TypedDict

class Data(TypedDict):
    id: int
    name: str
    value: float

def process_data_positional(data: Data) -> Data:
    return Data(data)

def process_data_unpacking(data: Data) -> Data:
    return Data(**data)
```

Constructing from a compatible TypedDict (with same fields) works:

```py
from typing import TypedDict

class PersonBase(TypedDict):
    name: str
    age: int

class PersonAlias(TypedDict):
    name: str
    age: int

def copy_person(p: PersonBase) -> PersonAlias:
    return PersonAlias(**p)

def copy_person_positional(p: PersonBase) -> PersonAlias:
    return PersonAlias(p)
```

Optional source keys should not satisfy required constructor keys when unpacking:

```py
from typing import TypedDict

class MaybeName(TypedDict, total=False):
    name: str

class NeedsName(TypedDict):
    name: str

def f(maybe: MaybeName) -> NeedsName:
    # error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `NeedsName` constructor"
    return NeedsName(**maybe)
```

Guaranteed duplicate keys from unpacking should be rejected, matching runtime `TypeError`s:

```py
from typing import TypedDict

class DuplicateHasName(TypedDict):
    name: str

class DuplicateNeedsName(TypedDict):
    name: str

def duplicate_name_keys(
    left: DuplicateHasName,
    right: DuplicateHasName,
) -> DuplicateNeedsName:
    # error: [parameter-already-assigned]
    DuplicateNeedsName(**left, name="x")

    # error: [parameter-already-assigned]
    return DuplicateNeedsName(**left, **right)
```

Merged unpacked dict literals should preserve dict overwrite semantics within a single `**{...}`:

```py
from typing import TypedDict

class MergeTarget(TypedDict):
    name: str

class GoodName(TypedDict):
    name: str

class BadName(TypedDict):
    name: int

class MaybeGoodName(TypedDict, total=False):
    name: str

def _(
    good: GoodName,
    bad: BadName,
    maybe_good: MaybeGoodName,
):
    MergeTarget(**{"name": "a", **good})
    MergeTarget(**{**bad, "name": "ok"})
    MergeTarget(**{"name": 1, **good})

    # error: [invalid-argument-type] "Invalid argument to key "name" with declared type `str` on TypedDict `MergeTarget`: value of type `Literal[1]`"
    MergeTarget(**{"name": 1, **maybe_good})
```

Unpacking a TypedDict with extra keys flags the extra keys as errors, for consistency with the
behavior when passing all keys as explicit keyword arguments:

```py
from typing import TypedDict

class Person(TypedDict):
    name: str
    age: int

class Employee(Person):
    employee_id: int

def get_person_from_employee(emp: Employee) -> Person:
    # error: [unknown-typed-dict-constructor-key] "Unknown key "employee_id" for TypedDict `Person`"
    return Person(**emp)
```

However, the positional form allows extra keys, by analogy with the fact that assignment
`p: Person = emp` is allowed (structural subtyping). It's not consistent that `Person(emp)` is more
lenient than `Person(**emp)`; ultimately this is because extra keys _should_ be always allowed for a
non-closed `TypedDict`, but we want to disallow explicit extra keys in order to catch typos, and so
we have to bite the inconsistency bullet somewhere.

```py
def get_person_from_employee_positional(emp: Employee) -> Person:
    return Person(emp)
```

Type mismatches in unpacked TypedDict fields should be detected:

```py
from typing import TypedDict

class Source(TypedDict):
    name: int  # Note: int, not str
    age: int

class Target(TypedDict):
    name: str
    age: int

def convert(src: Source) -> Target:
    # error: [invalid-argument-type]
    return Target(**src)

def convert_positional(src: Source) -> Target:
    # error: [invalid-argument-type]
    return Target(src)
```

Unpacking a narrower `TypedDict` into a wider `TypedDict` literal should preserve the unpacked
required keys:

```py
from typing import Optional, TypedDict

class MyTypedDict1(TypedDict):
    aaa: int
    bbb: int

class MyTypedDict2(TypedDict):
    aaa: int
    bbb: int
    ccc: int

d1: MyTypedDict1 = {
    "aaa": 1,
    "bbb": 2,
}

d2: MyTypedDict2 = {
    **d1,
    "ccc": 3,
}

d3 = MyTypedDict2({**d1, "ccc": 3})

class BadTypedDict1(TypedDict):
    aaa: str
    bbb: int

bad1: BadTypedDict1 = {
    "aaa": "bad",
    "bbb": 2,
}

ok1: MyTypedDict2 = {
    **bad1,
    "aaa": 1,
    "ccc": 3,
}

ok2 = MyTypedDict2({**bad1, "aaa": 1, "ccc": 3})

# error: [invalid-argument-type] "Invalid argument to key "aaa" with declared type `int` on TypedDict `MyTypedDict2`: value of type `str`"
still_union: Optional[MyTypedDict2] = {**bad1, "ccc": 3}
reveal_type(still_union)  # revealed: MyTypedDict2 | None
```

Unpacking `Never` or a dynamic type (`Any`, `Unknown`) passes unconditionally, since these types can
have any keys:

```py
from typing import Any, TypedDict, Never

class Info(TypedDict):
    name: str
    value: int

def unpack_never(data: Never) -> Info:
    return Info(**data)

def unpack_any(data: Any) -> Info:
    return Info(**data)
```

PEP 695 type aliases to TypedDict types are also supported:

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypedDict

class Record(TypedDict):
    id: int
    name: str

type RecordAlias = Record

def process_aliased(data: RecordAlias) -> Record:
    return Record(data)

def process_aliased_unpacking(data: RecordAlias) -> Record:
    return Record(**data)
```

Intersection types containing a TypedDict (e.g., from truthiness narrowing) are also supported. With
`total=False`, TypedDicts can be empty (falsy), so truthiness narrowing creates an intersection:

```py
from typing import TypedDict

class OptionalInfo(TypedDict, total=False):
    id: int
    name: str

def process_truthy(data: OptionalInfo) -> OptionalInfo:
    if data:
        reveal_type(data)  # revealed: OptionalInfo & ~AlwaysFalsy
        # Here data is `OptionalInfo & ~AlwaysFalsy`, but we can still construct OptionalInfo from it
        return OptionalInfo(data)
    return {}

def process_truthy_unpacking(data: OptionalInfo) -> OptionalInfo:
    if data:
        return OptionalInfo(**data)
    return {}
```

When we have an intersection of multiple TypedDict types, we extract ALL keys from ALL TypedDicts
(union of keys), because a value of an intersection type must satisfy all TypedDicts and therefore
has all their keys. For keys that appear in multiple TypedDicts, the types are intersected:

```py
from typing import TypedDict
from ty_extensions import Intersection

class TdA(TypedDict):
    name: str
    a_only: int

class TdB(TypedDict):
    name: str
    b_only: int

class NameOnly(TypedDict):
    name: str

# Positional form allows extra keys (like assignment)
def construct_from_intersection(data: Intersection[TdA, TdB]) -> NameOnly:
    return NameOnly(data)

# Unpacking form flags extra keys as errors
def construct_from_intersection_unpacking(data: Intersection[TdA, TdB]) -> NameOnly:
    # error: [unknown-typed-dict-constructor-key] "Unknown key "a_only" for TypedDict `NameOnly`"
    # error: [unknown-typed-dict-constructor-key] "Unknown key "b_only" for TypedDict `NameOnly`"
    return NameOnly(**data)
```

## Optional fields with `total=False`

By default, all fields in a `TypedDict` are required (`total=True`). You can make all fields
optional by setting `total=False`:

```py
from typing import TypedDict

class OptionalPerson(TypedDict, total=False):
    name: str
    age: int | None

# All fields are optional with total=False
charlie = OptionalPerson()
david = OptionalPerson(name="David")
emily = OptionalPerson(age=30)
frank = OptionalPerson(name="Frank", age=25)

# TODO: we could emit an error here, because these fields are not guaranteed to exist
reveal_type(charlie["name"])  # revealed: str
reveal_type(david["age"])  # revealed: int | None
```

Type validation still applies to provided fields:

```py
# error: [invalid-argument-type] "Invalid argument to key "name" with declared type `str` on TypedDict `OptionalPerson`"
invalid = OptionalPerson(name=123)
```

Extra fields are still not allowed, even with `total=False`:

```py
# error: [unknown-typed-dict-constructor-key] "Unknown key "extra" for TypedDict `OptionalPerson`"
invalid_extra = OptionalPerson(name="George", extra=True)
```

## `Required` and `NotRequired`

You can have fine-grained control over keys using `Required` and `NotRequired` qualifiers. These
qualifiers override the class-level `total` setting, which sets the default (`total=True` means that
all keys are required by default, `total=False` means that all keys are non-required by default):

```py
from typing_extensions import TypedDict, Required, NotRequired, Final

# total=False by default, but id is explicitly Required
class Message(TypedDict, total=False):
    id: Required[int]  # Always required, even though total=False
    content: str  # Optional due to total=False
    timestamp: NotRequired[str]  # Explicitly optional (redundant here)

# total=True by default, but content is explicitly NotRequired
class User(TypedDict):
    name: str  # Required due to total=True (default)
    email: Required[str]  # Explicitly required (redundant here)
    bio: NotRequired[str]  # Optional despite total=True

ID: Final = "id"

# Valid Message constructions
msg1 = Message(id=1)  # id required, content optional
msg2 = Message(id=2, content="Hello")  # both provided
msg3 = Message(id=3, timestamp="2024-01-01")  # id required, timestamp optional
msg4: Message = {"id": 4}  # id required, content optional
msg5: Message = {ID: 5}  # id required, content optional

def msg() -> Message:
    return {ID: 1}

# Valid User constructions
user1 = User(name="Alice", email="alice@example.com")  # required fields
user2 = User(name="Bob", email="bob@example.com", bio="Developer")  # with optional bio

reveal_type(msg1["id"])  # revealed: int
reveal_type(msg1["content"])  # revealed: str
reveal_type(user1["name"])  # revealed: str
reveal_type(user1["bio"])  # revealed: str
```

Constructor validation respects `Required`/`NotRequired` overrides:

```py
# error: [missing-typed-dict-key] "Missing required key 'id' in TypedDict `Message` constructor"
invalid_msg = Message(content="Hello")  # Missing required id

# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `User` constructor"
# error: [missing-typed-dict-key] "Missing required key 'email' in TypedDict `User` constructor"
invalid_user = User(bio="No name provided")  # Missing required name and email
```

Type validation still applies to all fields when provided:

```py
# error: [invalid-argument-type] "Invalid argument to key "id" with declared type `int` on TypedDict `Message`"
invalid_type = Message(id="not-an-int", content="Hello")
```

## Structural assignability

Assignability between `TypedDict` types is structural, that is, it is based on the presence of keys
and their types, rather than the class hierarchy:

```py
from typing import TypedDict
from typing_extensions import ReadOnly
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_subtype_of

class Person(TypedDict):
    name: str

class Employee(TypedDict):
    name: str
    employee_id: int

class Robot(TypedDict):
    name: int

static_assert(is_assignable_to(Employee, Person))

static_assert(not is_assignable_to(Person, Employee))
static_assert(not is_assignable_to(Robot, Person))
static_assert(not is_assignable_to(Person, Robot))
```

In order for one `TypedDict` `B` to be assignable to another `TypedDict` `A`, all required keys in
`A`'s schema must be required in `B`'s schema. If a key is not-required and also mutable in `A`,
then it must be not-required in `B` (because `A` allows the caller to `del` that key). These rules
cover keys that are explicitly marked `NotRequired`, and also all the keys in a `TypedDict` with
`total=False`.

```py
from typing_extensions import NotRequired

class Spy1(TypedDict):
    name: NotRequired[str]

class Spy2(TypedDict, total=False):
    name: str

# invalid because `Spy1` and `Spy2` might be missing `name`
static_assert(not is_assignable_to(Spy1, Person))
static_assert(not is_assignable_to(Spy2, Person))

# invalid because `Spy1` and `Spy2` are allowed to delete `name`, while `Person` is not
static_assert(not is_assignable_to(Person, Spy1))
static_assert(not is_assignable_to(Person, Spy2))

class Amnesiac1(TypedDict):
    name: NotRequired[ReadOnly[str]]

class Amnesiac2(TypedDict, total=False):
    name: ReadOnly[str]

# invalid because `Amnesiac1` and `Amnesiac2` might be missing `name`
static_assert(not is_assignable_to(Amnesiac1, Person))
static_assert(not is_assignable_to(Amnesiac2, Person))

# Allowed. Neither `Amnesiac1` nor `Amnesiac2` can delete `name`, because it's read-only.
static_assert(is_assignable_to(Person, Amnesiac1))
static_assert(is_assignable_to(Person, Amnesiac2))
```

If an item in `A` (the destination `TypedDict` type) is read-only, then the corresponding item in
`B` can have any assignable type. But if the item in `A` is mutable, the item type in `B` must be
"consistent", i.e. both assignable-to and assignable-from. (For fully-static types, consistent is
the same as equivalent.) The required and not-required cases are different codepaths, so we need
test all the permutations:

```py
from typing import Any
from typing_extensions import ReadOnly, TypedDict, Unpack

class RequiredMutableInt(TypedDict):
    x: int

class RequiredReadOnlyInt(TypedDict):
    x: ReadOnly[int]

class NotRequiredMutableInt(TypedDict):
    x: NotRequired[int]

class NotRequiredReadOnlyInt(TypedDict):
    x: NotRequired[ReadOnly[int]]

class RequiredMutableBool(TypedDict):
    x: bool

class RequiredReadOnlyBool(TypedDict):
    x: ReadOnly[bool]

class NotRequiredMutableBool(TypedDict):
    x: NotRequired[bool]

class NotRequiredReadOnlyBool(TypedDict):
    x: NotRequired[ReadOnly[bool]]

class RequiredMutableAny(TypedDict):
    x: Any

class RequiredReadOnlyAny(TypedDict):
    x: ReadOnly[Any]

class NotRequiredMutableAny(TypedDict):
    x: NotRequired[Any]

class NotRequiredReadOnlyAny(TypedDict):
    x: NotRequired[ReadOnly[Any]]

# fmt: off
static_assert(    is_assignable_to( RequiredMutableInt,      RequiredMutableInt))
static_assert(       is_subtype_of( RequiredMutableInt,      RequiredMutableInt))
static_assert(not is_assignable_to( RequiredReadOnlyInt,     RequiredMutableInt))
static_assert(not    is_subtype_of( RequiredReadOnlyInt,     RequiredMutableInt))
static_assert(not is_assignable_to( NotRequiredMutableInt,   RequiredMutableInt))
static_assert(not    is_subtype_of( NotRequiredMutableInt,   RequiredMutableInt))
static_assert(not is_assignable_to( NotRequiredReadOnlyInt,  RequiredMutableInt))
static_assert(not    is_subtype_of( NotRequiredReadOnlyInt,  RequiredMutableInt))
static_assert(not is_assignable_to( RequiredMutableBool,     RequiredMutableInt))
static_assert(not    is_subtype_of( RequiredMutableBool,     RequiredMutableInt))
static_assert(not is_assignable_to( RequiredReadOnlyBool,    RequiredMutableInt))
static_assert(not    is_subtype_of( RequiredReadOnlyBool,    RequiredMutableInt))
static_assert(not is_assignable_to( NotRequiredMutableBool,  RequiredMutableInt))
static_assert(not    is_subtype_of( NotRequiredMutableBool,  RequiredMutableInt))
static_assert(not is_assignable_to( NotRequiredReadOnlyBool, RequiredMutableInt))
static_assert(not    is_subtype_of( NotRequiredReadOnlyBool, RequiredMutableInt))
static_assert(    is_assignable_to( RequiredMutableAny,      RequiredMutableInt))
static_assert(not    is_subtype_of( RequiredMutableAny,      RequiredMutableInt))
static_assert(not is_assignable_to( RequiredReadOnlyAny,     RequiredMutableInt))
static_assert(not    is_subtype_of( RequiredReadOnlyAny,     RequiredMutableInt))
static_assert(not is_assignable_to( NotRequiredMutableAny,   RequiredMutableInt))
static_assert(not    is_subtype_of( NotRequiredMutableAny,   RequiredMutableInt))
static_assert(not is_assignable_to( NotRequiredReadOnlyAny,  RequiredMutableInt))
static_assert(not    is_subtype_of( NotRequiredReadOnlyAny,  RequiredMutableInt))

static_assert(    is_assignable_to( RequiredMutableInt,      RequiredReadOnlyInt))
static_assert(       is_subtype_of( RequiredMutableInt,      RequiredReadOnlyInt))
static_assert(    is_assignable_to( RequiredReadOnlyInt,     RequiredReadOnlyInt))
static_assert(       is_subtype_of( RequiredReadOnlyInt,     RequiredReadOnlyInt))
static_assert(not is_assignable_to( NotRequiredMutableInt,   RequiredReadOnlyInt))
static_assert(not    is_subtype_of( NotRequiredMutableInt,   RequiredReadOnlyInt))
static_assert(not is_assignable_to( NotRequiredReadOnlyInt,  RequiredReadOnlyInt))
static_assert(not    is_subtype_of( NotRequiredReadOnlyInt,  RequiredReadOnlyInt))
static_assert(    is_assignable_to( RequiredMutableBool,     RequiredReadOnlyInt))
static_assert(       is_subtype_of( RequiredMutableBool,     RequiredReadOnlyInt))
static_assert(    is_assignable_to( RequiredReadOnlyBool,    RequiredReadOnlyInt))
static_assert(       is_subtype_of( RequiredReadOnlyBool,    RequiredReadOnlyInt))
static_assert(not is_assignable_to( NotRequiredMutableBool,  RequiredReadOnlyInt))
static_assert(not    is_subtype_of( NotRequiredMutableBool,  RequiredReadOnlyInt))
static_assert(not is_assignable_to( NotRequiredReadOnlyBool, RequiredReadOnlyInt))
static_assert(not    is_subtype_of( NotRequiredReadOnlyBool, RequiredReadOnlyInt))
static_assert(    is_assignable_to( RequiredMutableAny,      RequiredReadOnlyInt))
static_assert(not    is_subtype_of( RequiredMutableAny,      RequiredReadOnlyInt))
static_assert(    is_assignable_to( RequiredReadOnlyAny,     RequiredReadOnlyInt))
static_assert(not    is_subtype_of( RequiredReadOnlyAny,     RequiredReadOnlyInt))
static_assert(not is_assignable_to( NotRequiredMutableAny,   RequiredReadOnlyInt))
static_assert(not    is_subtype_of( NotRequiredMutableAny,   RequiredReadOnlyInt))
static_assert(not is_assignable_to( NotRequiredReadOnlyAny,  RequiredReadOnlyInt))
static_assert(not    is_subtype_of( NotRequiredReadOnlyAny,  RequiredReadOnlyInt))

static_assert(not is_assignable_to( RequiredMutableInt,      NotRequiredMutableInt))
static_assert(not    is_subtype_of( RequiredMutableInt,      NotRequiredMutableInt))
static_assert(not is_assignable_to( RequiredReadOnlyInt,     NotRequiredMutableInt))
static_assert(not    is_subtype_of( RequiredReadOnlyInt,     NotRequiredMutableInt))
static_assert(    is_assignable_to( NotRequiredMutableInt,   NotRequiredMutableInt))
static_assert(       is_subtype_of( NotRequiredMutableInt,   NotRequiredMutableInt))
static_assert(not is_assignable_to( NotRequiredReadOnlyInt,  NotRequiredMutableInt))
static_assert(not    is_subtype_of( NotRequiredReadOnlyInt,  NotRequiredMutableInt))
static_assert(not is_assignable_to( RequiredMutableBool,     NotRequiredMutableInt))
static_assert(not    is_subtype_of( RequiredMutableBool,     NotRequiredMutableInt))
static_assert(not is_assignable_to( RequiredReadOnlyBool,    NotRequiredMutableInt))
static_assert(not    is_subtype_of( RequiredReadOnlyBool,    NotRequiredMutableInt))
static_assert(not is_assignable_to( NotRequiredMutableBool,  NotRequiredMutableInt))
static_assert(not    is_subtype_of( NotRequiredMutableBool,  NotRequiredMutableInt))
static_assert(not is_assignable_to( NotRequiredReadOnlyBool, NotRequiredMutableInt))
static_assert(not    is_subtype_of( NotRequiredReadOnlyBool, NotRequiredMutableInt))
static_assert(not is_assignable_to( RequiredMutableAny,      NotRequiredMutableInt))
static_assert(not    is_subtype_of( RequiredMutableAny,      NotRequiredMutableInt))
static_assert(not is_assignable_to( RequiredReadOnlyAny,     NotRequiredMutableInt))
static_assert(not    is_subtype_of( RequiredReadOnlyAny,     NotRequiredMutableInt))
static_assert(    is_assignable_to( NotRequiredMutableAny,   NotRequiredMutableInt))
static_assert(not    is_subtype_of( NotRequiredMutableAny,   NotRequiredMutableInt))
static_assert(not is_assignable_to( NotRequiredReadOnlyAny,  NotRequiredMutableInt))
static_assert(not    is_subtype_of( NotRequiredReadOnlyAny,  NotRequiredMutableInt))

static_assert(    is_assignable_to( RequiredMutableInt,      NotRequiredReadOnlyInt))
static_assert(       is_subtype_of( RequiredMutableInt,      NotRequiredReadOnlyInt))
static_assert(    is_assignable_to( RequiredReadOnlyInt,     NotRequiredReadOnlyInt))
static_assert(       is_subtype_of( RequiredReadOnlyInt,     NotRequiredReadOnlyInt))
static_assert(    is_assignable_to( NotRequiredMutableInt,   NotRequiredReadOnlyInt))
static_assert(       is_subtype_of( NotRequiredMutableInt,   NotRequiredReadOnlyInt))
static_assert(    is_assignable_to( NotRequiredReadOnlyInt,  NotRequiredReadOnlyInt))
static_assert(       is_subtype_of( NotRequiredReadOnlyInt,  NotRequiredReadOnlyInt))
static_assert(    is_assignable_to( RequiredMutableBool,     NotRequiredReadOnlyInt))
static_assert(       is_subtype_of( RequiredMutableBool,     NotRequiredReadOnlyInt))
static_assert(    is_assignable_to( RequiredReadOnlyBool,    NotRequiredReadOnlyInt))
static_assert(       is_subtype_of( RequiredReadOnlyBool,    NotRequiredReadOnlyInt))
static_assert(    is_assignable_to( NotRequiredMutableBool,  NotRequiredReadOnlyInt))
static_assert(       is_subtype_of( NotRequiredMutableBool,  NotRequiredReadOnlyInt))
static_assert(    is_assignable_to( NotRequiredReadOnlyBool, NotRequiredReadOnlyInt))
static_assert(       is_subtype_of( NotRequiredReadOnlyBool, NotRequiredReadOnlyInt))
static_assert(    is_assignable_to( RequiredMutableAny,      NotRequiredReadOnlyInt))
static_assert(not    is_subtype_of( RequiredMutableAny,      NotRequiredReadOnlyInt))
static_assert(    is_assignable_to( RequiredReadOnlyAny,     NotRequiredReadOnlyInt))
static_assert(not    is_subtype_of( RequiredReadOnlyAny,     NotRequiredReadOnlyInt))
static_assert(    is_assignable_to( NotRequiredMutableAny,   NotRequiredReadOnlyInt))
static_assert(not    is_subtype_of( NotRequiredMutableAny,   NotRequiredReadOnlyInt))
static_assert(    is_assignable_to( NotRequiredReadOnlyAny,  NotRequiredReadOnlyInt))
static_assert(not    is_subtype_of( NotRequiredReadOnlyAny,  NotRequiredReadOnlyInt))
# fmt: on
```

All typed dictionaries can be assigned to `Mapping[str, object]`:

```py
from typing import Mapping, TypedDict

class Person(TypedDict):
    name: str
    age: int | None

alice = Person(name="Alice", age=30)
# Always assignable.
_: Mapping[str, object] = alice
# Follows from above.
_: Mapping[str, Any] = alice
# Also follows from above, because `update` accepts the `SupportsKeysAndGetItem` protocol.
{}.update(alice)
# Not assignable.
# error: [invalid-assignment] "Object of type `Person` is not assignable to `Mapping[str, int]`"
_: Mapping[str, int] = alice
# `Person` does not have `closed=True` or `extra_items`, so it may have additional keys with values
# of unknown type, therefore it can't be assigned to a `Mapping` with value type smaller than `object`.
# error: [invalid-assignment]
_: Mapping[str, str | int | None] = alice
```

They _cannot_ be assigned to `dict[str, object]`, as that would allow them to be mutated in unsafe
ways:

```py
from typing import TypedDict

def dangerous(d: dict[str, object]) -> None:
    d["name"] = 1

class Person(TypedDict):
    name: str

alice: Person = {"name": "Alice"}

# error: [invalid-argument-type] "Argument to function `dangerous` is incorrect: Expected `dict[str, object]`, found `Person`"
dangerous(alice)

reveal_type(alice["name"])  # revealed: Literal["Alice"]
```

Likewise, `dict`s are not assignable to typed dictionaries:

```py
alice: dict[str, str] = {"name": "Alice"}

# error: [invalid-assignment] "Object of type `dict[str, str]` is not assignable to `Person`"
alice: Person = alice
```

## A subtle interaction between two structural assignability rules prevents unsoundness

> For the purposes of these conditions, an open `TypedDict` is treated as if it had **read-only**
> extra items of type `object`.

That language is at the top of [subtyping section of the `TypedDict` spec][subtyping section]. It
sounds like an obscure technicality, but it has an important interaction with another rule:

> For each item in [the destination type]...If it is non-required...If it is mutable...If \[the
> source type does not have an item with the same key and also\] has extra items, the extra items
> type **must not be read-only**...

In other words, by default (`closed=False`) a `TypedDict` cannot be assigned to a different
`TypedDict` that has an additional, optional, mutable item. That implicit rule turns out to be the
only thing standing in the way of this unsound example:

```py
from typing_extensions import TypedDict, NotRequired

class C(TypedDict):
    x: int
    y: str

class B(TypedDict):
    x: int

class A(TypedDict):
    x: int
    y: NotRequired[object]  # incompatible with both C and (surprisingly!) B

def b_from_c(c: C) -> B:
    return c  # allowed

def a_from_b(b: B) -> A:
    # error: [invalid-explicit-return] "Return type does not match returned value: expected `A`, found `B`"
    return b

# The [invalid-explicit-return] error above is the only thing that keeps us from corrupting the
# type of c['y'].
c: C = {"x": 1, "y": "hello"}
a: A = a_from_b(b_from_c(c))
a["y"] = 42
```

If the additional, optional item in the target is read-only, the requirements are _somewhat_
relaxed. In this case, because the source might contain have undeclared extra items of any type, the
target item must be assignable from `object`:

```py
from typing_extensions import ReadOnly

class A2(TypedDict):
    x: int
    y: NotRequired[ReadOnly[object]]

def a2_from_b(b: B) -> A2:
    return b  # allowed

class A3(TypedDict):
    x: int
    y: NotRequired[ReadOnly[int]]  # not assignable from `object`

def a3_from_b(b: B) -> A3:
    return b  # error: [invalid-explicit-return]
```

## Structural assignability supports `TypedDict`s that contain other `TypedDict`s

```py
from typing_extensions import TypedDict, ReadOnly, NotRequired
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_subtype_of

class Inner1(TypedDict):
    name: str

class Inner2(TypedDict):
    name: str

class Outer1(TypedDict):
    a: Inner1
    b: ReadOnly[Inner1]
    c: NotRequired[Inner1]
    d: ReadOnly[NotRequired[Inner1]]

class Outer2(TypedDict):
    a: Inner2
    b: ReadOnly[Inner2]
    c: NotRequired[Inner2]
    d: ReadOnly[NotRequired[Inner2]]

def _(o1: Outer1, o2: Outer2):
    static_assert(is_assignable_to(Outer1, Outer2))
    static_assert(is_subtype_of(Outer1, Outer2))
    static_assert(is_assignable_to(Outer2, Outer1))
    static_assert(is_subtype_of(Outer2, Outer1))
```

This also extends to gradual types:

```py
from typing import Any

class Inner3(TypedDict):
    name: Any

class Outer3(TypedDict):
    a: Inner3
    b: ReadOnly[Inner3]
    c: NotRequired[Inner3]
    d: ReadOnly[NotRequired[Inner3]]

class Outer4(TypedDict):
    a: Any
    b: ReadOnly[Any]
    c: NotRequired[Any]
    d: ReadOnly[NotRequired[Any]]

def _(o1: Outer1, o2: Outer2, o3: Outer3, o4: Outer4):
    static_assert(is_assignable_to(Outer3, Outer1))
    static_assert(not is_subtype_of(Outer3, Outer1))
    static_assert(is_assignable_to(Outer4, Outer1))
    static_assert(not is_subtype_of(Outer4, Outer1))

    static_assert(is_assignable_to(Outer3, Outer2))
    static_assert(not is_subtype_of(Outer3, Outer2))
    static_assert(is_assignable_to(Outer4, Outer2))
    static_assert(not is_subtype_of(Outer4, Outer2))

    static_assert(is_assignable_to(Outer1, Outer3))
    static_assert(not is_subtype_of(Outer1, Outer3))
    static_assert(is_assignable_to(Outer2, Outer3))
    static_assert(not is_subtype_of(Outer2, Outer3))
    static_assert(is_assignable_to(Outer3, Outer3))
    static_assert(is_subtype_of(Outer3, Outer3))
    static_assert(is_assignable_to(Outer4, Outer3))
    static_assert(not is_subtype_of(Outer4, Outer3))

    static_assert(is_assignable_to(Outer1, Outer4))
    static_assert(not is_subtype_of(Outer1, Outer4))
    static_assert(is_assignable_to(Outer2, Outer4))
    static_assert(not is_subtype_of(Outer2, Outer4))
    static_assert(is_assignable_to(Outer3, Outer4))
    static_assert(not is_subtype_of(Outer3, Outer4))
    static_assert(is_assignable_to(Outer4, Outer4))
    static_assert(is_subtype_of(Outer4, Outer4))
```

## Structural equivalence

Two `TypedDict`s with equivalent fields are equivalent types. This includes fields with gradual
types:

```py
from typing_extensions import Any, TypedDict, ReadOnly, assert_type
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_equivalent_to

class Foo(TypedDict):
    x: int
    y: Any

# exactly the same fields
class Bar(TypedDict):
    x: int
    y: Any

# the same fields but in a different order
class Baz(TypedDict):
    y: Any
    x: int

static_assert(is_assignable_to(Foo, Bar))
static_assert(is_equivalent_to(Foo, Bar))
static_assert(is_assignable_to(Foo, Baz))
static_assert(is_equivalent_to(Foo, Baz))

foo: Foo = {"x": 1, "y": "hello"}
assert_type(foo, Foo)
assert_type(foo, Bar)
assert_type(foo, Baz)
```

Equivalent `TypedDict`s within unions can also produce equivalent unions, which currently relies on
"normalization" machinery:

```py
def f(var: Foo | int):
    assert_type(var, Foo | int)
    assert_type(var, Bar | int)
    assert_type(var, Baz | int)
    assert_type(var, Foo | Bar | Baz | int)
```

Here are several cases that are not equivalent. In particular, assignability does not imply
equivalence:

```py
class FewerFields(TypedDict):
    x: int

static_assert(is_assignable_to(Foo, FewerFields))
static_assert(not is_equivalent_to(Foo, FewerFields))

class DifferentMutability(TypedDict):
    x: int
    y: ReadOnly[Any]

static_assert(is_assignable_to(Foo, DifferentMutability))
static_assert(not is_equivalent_to(Foo, DifferentMutability))

class MoreFields(TypedDict):
    x: int
    y: Any
    z: str

static_assert(not is_assignable_to(Foo, MoreFields))
static_assert(not is_equivalent_to(Foo, MoreFields))

class DifferentFieldStaticType(TypedDict):
    x: str
    y: Any

static_assert(not is_assignable_to(Foo, DifferentFieldStaticType))
static_assert(not is_equivalent_to(Foo, DifferentFieldStaticType))

class DifferentFieldGradualType(TypedDict):
    x: int
    y: Any | str

static_assert(is_assignable_to(Foo, DifferentFieldGradualType))
static_assert(not is_equivalent_to(Foo, DifferentFieldGradualType))
```

## Structural equivalence understands the interaction between `Required`/`NotRequired` and `total`

```py
from ty_extensions import static_assert
from ty_extensions._internal import is_equivalent_to
from typing_extensions import TypedDict, Required, NotRequired

class Foo1(TypedDict, total=False):
    x: int
    y: str

class Foo2(TypedDict):
    y: NotRequired[str]
    x: NotRequired[int]

static_assert(is_equivalent_to(Foo1, Foo2))
static_assert(is_equivalent_to(Foo1 | int, int | Foo2))

class Bar1(TypedDict, total=False):
    x: int
    y: Required[str]

class Bar2(TypedDict):
    y: str
    x: NotRequired[int]

static_assert(is_equivalent_to(Bar1, Bar2))
static_assert(is_equivalent_to(Bar1 | int, int | Bar2))
```

## Assignability and equivalence work with recursive `TypedDict`s

```py
from typing_extensions import TypedDict
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_equivalent_to

class Node1(TypedDict):
    value: int
    next: "Node1 | None"

class Node2(TypedDict):
    value: int
    next: "Node2 | None"

static_assert(is_assignable_to(Node1, Node2))
static_assert(is_equivalent_to(Node1, Node2))

class Person1(TypedDict):
    name: str
    friends: list["Person1"]

class Person2(TypedDict):
    name: str
    friends: list["Person2"]

static_assert(is_assignable_to(Person1, Person2))
static_assert(is_equivalent_to(Person1, Person2))
```

`Tree` lacks the `name` field required by both `Other` and `NamedNode`. When checking the child
field of `NamedNode`, ty reuses the failure against `Other` and provisionally accepts `Tree` as a
`NamedNode` to break the cycle. Caching that union result would incorrectly make `Tree` assignable
to `Parent`.

```py
from typing_extensions import ReadOnly

class Tree(TypedDict):
    child: "Tree | None"

class Other(TypedDict):
    name: int

class Parent(TypedDict):
    child: ReadOnly["Other | NamedNode | None"]

class NamedNode(Parent):
    name: str

static_assert(not is_assignable_to(Tree, Other | NamedNode | Parent))
```

## Comparing recursive tagged variants

Distinct literal tags rule out assignability even when both variants have the same recursive field.
For a shared tag we still need to check the other fields. A read-only view can accept multiple
variants.

```py
from typing import Literal, TypedDict
from typing_extensions import ReadOnly, assert_type
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_subtype_of

class ListNode(TypedDict):
    children: list["Node"]
    tag: Literal["list"]

class SetNode(TypedDict):
    children: list["Node"]
    tag: Literal["set"]

Node = ListNode | SetNode

class EmptySet(TypedDict):
    children: None
    tag: Literal["set"]

class NodeView(TypedDict):
    tag: ReadOnly[Literal["list", "set"]]

static_assert(is_subtype_of(SetNode, Node))
static_assert(not is_assignable_to(ListNode, SetNode))
static_assert(not is_assignable_to(SetNode, EmptySet))
static_assert(is_subtype_of(Node, NodeView))

def copy_node(node: Node) -> None:
    assert_type(node.copy(), ListNode | SetNode)
```

## Recursively-specialized generic `TypedDict`s

```toml
[environment]
python-version = "3.12"
```

```py
from __future__ import annotations

from typing import TypedDict
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of

class LeftRecursiveDict[T](TypedDict):
    child: LeftRecursiveDict[list[T]]

class RightRecursiveDict[T](TypedDict):
    child: RightRecursiveDict[list[T]]

class DifferentRecursiveDict[T](TypedDict):
    child: DifferentRecursiveDict[set[T]]

# TODO: These structurally equivalent TypedDicts should be recognized as subtypes.
static_assert(not is_subtype_of(LeftRecursiveDict[int], RightRecursiveDict[int]))
# A conservative cycle fallback must not accept structurally different recursive TypedDicts.
static_assert(not is_subtype_of(LeftRecursiveDict[int], DifferentRecursiveDict[int]))

class ShiftingLeftDict[A, B, C](TypedDict):
    value: A
    child: ShiftingLeftDict[B, C, None]

class ShiftingRightDict[A, B, C](TypedDict):
    value: A
    child: ShiftingRightDict[B, C, None]

# These recursive specializations reach an exact repetition after shifting out every initial
# argument.
static_assert(
    is_subtype_of(
        ShiftingLeftDict[int, str, bytes],
        ShiftingRightDict[int, str, bytes],
    )
)

class SaturatingLeftDict[T](TypedDict):
    value: T
    child: SaturatingLeftDict[T | int]

class SaturatingRightDict[T](TypedDict):
    value: T
    child: SaturatingRightDict[T | int]

# Repeatedly adding the same union element also reaches an exact repetition.
static_assert(is_subtype_of(SaturatingLeftDict[str], SaturatingRightDict[str]))

class FiniteLeftDict[T](TypedDict):
    value: T

class FiniteRightDict[T](TypedDict):
    value: T

# Reusing a non-recursive TypedDict at a finite nesting depth is not a recursive definition.
static_assert(
    is_subtype_of(
        FiniteLeftDict[FiniteLeftDict[int]],
        FiniteRightDict[FiniteRightDict[int]],
    )
)
static_assert(
    not is_subtype_of(
        FiniteLeftDict[FiniteLeftDict[int]],
        FiniteRightDict[FiniteRightDict[str]],
    )
)

class DictBox[T](TypedDict):
    value: T

class NestedLeftDict[T](TypedDict):
    child: DictBox[DictBox[NestedLeftDict[list[T]]]]

class NestedRightDict[T](TypedDict):
    child: DictBox[DictBox[NestedRightDict[list[T]]]]

# TODO: These structurally equivalent TypedDicts should be recognized as subtypes.
static_assert(not is_subtype_of(NestedLeftDict[int], NestedRightDict[int]))
```

## Redundant cast warnings

Casting between equivalent types produces a redundant cast warning. When the types have different
names, the warning makes that clear:

```py
from typing import TypedDict, cast

class Foo2(TypedDict):
    x: int

class Bar2(TypedDict):
    x: int

foo: Foo2 = {"x": 1}
_ = cast(Foo2, foo)  # snapshot: redundant-cast
_ = cast(Bar2, foo)  # snapshot: redundant-cast
```

```snapshot
warning[redundant-cast]: Value is already of type `Foo2`
  --> src/mdtest_snippet.py:10:5
   |
10 | _ = cast(Foo2, foo)  # snapshot: redundant-cast
   |     ^^^^^^^^^^^^^^^
help: Remove the redundant `cast`
   |
9  | foo: Foo2 = {"x": 1}
   - _ = cast(Foo2, foo)  # snapshot: redundant-cast
10 + _ = foo  # snapshot: redundant-cast
11 | _ = cast(Bar2, foo)  # snapshot: redundant-cast
   |

warning[redundant-cast]: Value is already of type `Bar2`
  --> src/mdtest_snippet.py:11:5
   |
11 | _ = cast(Bar2, foo)  # snapshot: redundant-cast
   |     ^^^^^^^^^^^^^^^
info: `Bar2` is equivalent to `Foo2`
help: Remove the redundant `cast`
   |
10 | _ = cast(Foo2, foo)  # snapshot: redundant-cast
   - _ = cast(Bar2, foo)  # snapshot: redundant-cast
11 + _ = foo  # snapshot: redundant-cast
   |
```

## Key-based access

### Reading

```py
from typing import TypedDict, Final, Literal, Any

RecursiveKey = list["RecursiveKey | None"]

class Person(TypedDict):
    name: str
    age: int | None
    leg: str

class Animal(TypedDict):
    name: str
    log: str

class Movie(TypedDict):
    name: str

NAME_FINAL: Final = "name"
AGE_FINAL: Final[Literal["age"]] = "age"

def _(
    recursive_key: RecursiveKey,
    movie: Movie,
    person: Person,
    animal: Animal,
    being: Person | Animal,
    literal_key: Literal["age"],
    union_of_keys: Literal["age", "name"],
    str_key: str,
    unknown_key: Any,
) -> None:
    reveal_type(person["name"])  # revealed: str
    reveal_type(person["age"])  # revealed: int | None

    reveal_type(person[NAME_FINAL])  # revealed: str
    reveal_type(person[AGE_FINAL])  # revealed: int | None

    reveal_type(person[literal_key])  # revealed: int | None

    reveal_type(person[union_of_keys])  # revealed: int | None | str

    # error: [invalid-typed-dict-key] "Unknown key "non_existing" for TypedDict `Person`"
    reveal_type(person["non_existing"])  # revealed: Unknown

    # error: [non-literal-typed-dict-key] "TypedDict `Person` can only be subscripted with a string literal key, got key of type `str`"
    reveal_type(person[str_key])  # revealed: Unknown

    # Direct calls to the synthesized method accept any string key, including keys not declared
    # by the TypedDict.
    reveal_type(movie.__getitem__("anything"))  # revealed: object
    reveal_type(movie.__getitem__(str_key))  # revealed: object

    # No error here:
    reveal_type(person[unknown_key])  # revealed: Unknown

    # error: [invalid-typed-dict-key] "got key of type `list[RecursiveKey | None]`"
    # error: [invalid-typed-dict-key] "got key of type `None`"
    reveal_type(movie[recursive_key[0]])  # revealed: Unknown

    # error: [invalid-typed-dict-key] "Unknown key "anything" for TypedDict `Animal`"
    reveal_type(animal["anything"])  # revealed: Unknown

    reveal_type(being["name"])  # revealed: str

    # error: [invalid-typed-dict-key] "Unknown key "age" for TypedDict `Animal` (subscripted object has type `Person | Animal`)"
    reveal_type(being["age"])  # revealed: int | None | Unknown

    # error: [invalid-typed-dict-key]
    # error: [invalid-typed-dict-key]
    reveal_type(being["legs"])  # revealed: Unknown
```

### Writing

```py
from typing_extensions import TypedDict, Final, Literal, LiteralString, Any
from ty_extensions import Intersection

class Person(TypedDict):
    name: str
    surname: str
    age: int | None
    leg: str

class Animal(TypedDict):
    name: str
    legs: int

NAME_FINAL: Final = "name"
AGE_FINAL: Final[Literal["age"]] = "age"

def _(person: Person):
    person["name"] = "Alice"
    person["age"] = 30

    # error: [invalid-typed-dict-key] "Unknown key "nane" for TypedDict `Person` - did you mean "name"?"
    person["nane"] = "Alice"

def _(person: Person):
    person[NAME_FINAL] = "Alice"
    person[AGE_FINAL] = 30

def _(person: Person, literal_key: Literal["age"]):
    person[literal_key] = 22

def _(person: Person, union_of_keys: Literal["name", "surname"]):
    person[union_of_keys] = "unknown"

    # error: [invalid-assignment] "Invalid assignment to key "name" with declared type `str` on TypedDict `Person`: value of type `Literal[1]`"
    # error: [invalid-assignment] "Invalid assignment to key "surname" with declared type `str` on TypedDict `Person`: value of type `Literal[1]`"
    person[union_of_keys] = 1

def _(being: Person | Animal):
    being["name"] = "Being"

    # error: [invalid-assignment] "Invalid assignment to key "name" with declared type `str` on TypedDict `Person`: value of type `Literal[1]`"
    # error: [invalid-assignment] "Invalid assignment to key "name" with declared type `str` on TypedDict `Animal`: value of type `Literal[1]`"
    being["name"] = 1

    # error: [invalid-typed-dict-key] "Unknown key "leg" for TypedDict `Animal` (subscripted object has type `Person | Animal`)"
    being["leg"] = "unknown"

def _(centaur: Intersection[Person, Animal]):
    centaur["name"] = "Chiron"
    centaur["age"] = 100
    centaur["legs"] = 4

    # error: [invalid-typed-dict-key] "Unknown key "unknown" for TypedDict `Person` (subscripted object has type `Person & Animal`)"
    centaur["unknown"] = "value"

def _(person: Person, union_of_keys: Literal["name", "age"], unknown_value: Any):
    person[union_of_keys] = unknown_value

    # error: [invalid-assignment] "Invalid assignment to key "name" with declared type `str` on TypedDict `Person`: value of type `None`"
    person[union_of_keys] = None

def _(person: Person, str_key: str, literalstr_key: LiteralString):
    # error: [non-literal-typed-dict-key] "TypedDict `Person` can only be subscripted with a string literal key, got key of type `str`."
    person[str_key] = None

    # error: [non-literal-typed-dict-key] "TypedDict `Person` can only be subscripted with a string literal key, got key of type `LiteralString`."
    person[literalstr_key] = None

def _(person: Person, unknown_key: Any):
    # We accept a dynamic key and still infer the type of the value.
    person[unknown_key] = reveal_type("Eve")  # revealed: Literal["Eve"]
```

### Suppressing non-literal key errors

A read with a `str | int` key can report both `non-literal-typed-dict-key` and
`invalid-typed-dict-key`. Ignoring either rule leaves the error for the other key type visible.

```py
from typing import Any
from typing_extensions import ReadOnly, TypedDict

class Movie(TypedDict):
    title: str

def _(movie: Movie, key: str | int):
    # error: [invalid-typed-dict-key] "got key of type `int`"
    movie[key]  # ty: ignore[non-literal-typed-dict-key]

    # error: [non-literal-typed-dict-key] "got key of type `str`"
    movie[key]  # ty: ignore[invalid-typed-dict-key]

    # TODO: Report each rejected key type separately on writes, like for reads, i.e.
    # do not report `unused-ignore-comment`, and change the message in the first
    # assertion
    # error: [invalid-typed-dict-key] "got key of type `str | int`"
    # error: [unused-ignore-comment]
    movie[key] = "Alien"  # ty: ignore[non-literal-typed-dict-key]

    # TODO: Still report `non-literal-typed-dict-key` for the `str` member.
    movie[key] = "Alien"  # ty: ignore[invalid-typed-dict-key]
```

For a gradual `str | Any` key type, ignoring `non-literal-typed-dict-key` suppresses the read error.

```py
def _(movie: Movie, key: str | Any):
    # no diagnostic
    movie[key]  # ty: ignore[non-literal-typed-dict-key]

    # error: [non-literal-typed-dict-key] "got key of type `str`"
    # error: [unused-ignore-comment]
    movie[key]  # ty: ignore[invalid-typed-dict-key]

    # TODO: see above
    # error: [invalid-typed-dict-key] "got key of type `str | Any`"
    # error: [unused-ignore-comment]
    movie[key] = "Alien"  # ty: ignore[non-literal-typed-dict-key]

    # TODO: see above
    movie[key] = "Alien"  # ty: ignore[invalid-typed-dict-key]
```

For a closed `TypedDict` with a writable field, a caller can suppress the non-literal key error:

```py
class ClosedMovie(TypedDict, closed=True):
    title: str

def _(mutable: ClosedMovie, key: str):
    mutable[key] = "Alien"  # ty: ignore[non-literal-typed-dict-key]
```

However, in the following two examples, suppressing `non-literal-typed-dict-key` would not help,
since the write to all keys is invalid:

```py
class ClosedReadOnlyMovie(TypedDict, closed=True):
    title: ReadOnly[str]

class MovieWithReadOnlyExtras(TypedDict, extra_items=ReadOnly[str]):
    title: ReadOnly[str]

def _(mutable: ClosedMovie, closed: ClosedReadOnlyMovie, extra: MovieWithReadOnlyExtras, key: str):
    # error: [invalid-typed-dict-key] "got key of type `str`"
    closed[key] = "Alien"

    # error: [invalid-typed-dict-key] "got key of type `str`"
    extra[key] = "Alien"
```

The old `invalid-key` name still suppresses an invalid subscript key, and ty suggests using the new
rule name.

```py
def _(movie: Movie):
    # error: [renamed-rule-in-ignore-comment] "Rule `invalid-key` has been renamed to `invalid-typed-dict-key`"
    movie["titel"]  # ty: ignore[invalid-key]
```

## `ReadOnly`

Assignments to keys that are marked `ReadOnly` will produce an error:

```py
from typing_extensions import TypedDict, ReadOnly, Required

class Person(TypedDict, total=False):
    id: ReadOnly[Required[int]]
    name: str
    age: int | None

alice: Person = {"id": 1, "name": "Alice", "age": 30}
alice["age"] = 31  # okay

# error: [invalid-assignment] "Cannot assign to key "id" on TypedDict `Person`: key is marked read-only"
alice["id"] = 2
```

This also works if all fields on a `TypedDict` are `ReadOnly`, in which case we synthesize a
`__setitem__` method with a `key` type of `Never`:

```py
class Config(TypedDict):
    host: ReadOnly[str]
    port: ReadOnly[int]

config: Config = {"host": "localhost", "port": 8080}

# error: [invalid-assignment] "Cannot assign to key "host" on TypedDict `Config`: key is marked read-only"
config["host"] = "127.0.0.1"
# error: [invalid-assignment] "Cannot assign to key "port" on TypedDict `Config`: key is marked read-only"
config["port"] = 80
```

Read-only keys also can't be deleted, even if they are not required:

```py
from typing_extensions import NotRequired

class Cache(TypedDict):
    value: NotRequired[ReadOnly[int]]

def _(cache: Cache) -> None:
    # snapshot: invalid-argument-type
    del cache["value"]
```

```snapshot
error[invalid-argument-type]: Cannot delete read-only key "value" from TypedDict `Cache`
  --> src/mdtest_snippet.py:30:15
   |
30 |     del cache["value"]
   |               ^^^^^^^
```

Read-only keys cannot be removed with `pop()` either. We also reject `setdefault()`, which can
insert a value if the key is missing:

```py
def _(cache: Cache) -> None:
    # error: [invalid-argument-type] "Cannot pop read-only key "value" from TypedDict `Cache`"
    cache.pop("value")
    # error: [invalid-argument-type] "Cannot pop read-only key "value" from TypedDict `Cache`"
    cache.pop("value", 0)
    # error: [invalid-argument-type] "Cannot set default for read-only key "value" on TypedDict `Cache`"
    cache.setdefault("value", 0)
```

## Diagnostics in read-only method arguments

An invalid mutation of a non-required read-only key does not suppress errors in the key or default
argument:

```py
from typing_extensions import Literal, NotRequired, ReadOnly, TypedDict

class Cache(TypedDict):
    value: NotRequired[ReadOnly[int]]

def key(value: str) -> Literal["value"]:
    return "value"

def _(cache: Cache) -> None:
    # error: [invalid-argument-type] "Cannot pop read-only key"
    # error: [unresolved-reference] "Name `missing_default` used when not defined"
    cache.pop("value", missing_default)

    # error: [invalid-argument-type] "Cannot set default for read-only key"
    # error: [unresolved-reference] "Name `missing_default` used when not defined"
    cache.setdefault("value", missing_default)

    # error: [invalid-argument-type] "Cannot pop read-only key"
    # error: [invalid-argument-type] "Argument to function `key` is incorrect"
    cache.pop(key(1))
```

Errors in the key are also reported when the mutation is an argument to an overloaded call:

```py
def _(cache: Cache) -> None:
    # error: [invalid-argument-type] "Cannot pop read-only key"
    # error: [invalid-argument-type] "Argument to function `key` is incorrect"
    sorted((cache.pop(key(1)),))
```

## `update()` with `ReadOnly` items

`update()` also cannot write to `ReadOnly` items, unless the source key is bottom-typed and
therefore cannot be present:

```py
from typing_extensions import Never, NotRequired, ReadOnly, TypedDict

class ReadOnlyPerson(TypedDict):
    id: ReadOnly[int]
    age: int

class AgePatch(TypedDict, total=False, closed=True):
    age: int

class IdPatch(TypedDict, total=False):
    id: int

class ImpossibleIdPatch(TypedDict, total=False, closed=True):
    id: NotRequired[Never]

person: ReadOnlyPerson = {"id": 1, "age": 30}
age_patch: AgePatch = {"age": 31}
id_patch: IdPatch = {"id": 2}
impossible_id_patch: ImpossibleIdPatch = {}

person.update(age_patch)

# error: [invalid-argument-type]
person.update(id_patch)

# error: [invalid-argument-type]
# error: [invalid-argument-type]
person.update({"id": 2})

# error: [invalid-argument-type]
person.update(id=2)

person.update(impossible_id_patch)
```

## Updates with undeclared source items

An open `TypedDict` can contain items that are not declared in its type. A `NamePatch` may contain a
`count` item with an incompatible type, so neither `update()` nor `|=` can safely apply it to a
`Counter`. A source declaring every destination field is accepted when those declared types are
compatible.

```py
from typing_extensions import TypedDict

class NamePatch(TypedDict):
    name: str

class Counter(TypedDict):
    name: str
    count: int

def _(counter: Counter, patch: NamePatch, other: Counter):
    counter.update(patch)  # error: [invalid-argument-type]
    counter |= patch  # error: [unsupported-operator]
    counter.update(other)
    counter |= other
    counter |= {"name": "updated", "count": 1}
```

## Updates with undeclared read-only items

An open source may contain a destination's read-only item even when it does not declare that item.
Although `id` accepts any object, the update is rejected because it could overwrite a read-only
item.

```py
from typing_extensions import Never, NotRequired, ReadOnly, TypedDict

class Person(TypedDict):
    id: ReadOnly[object]
    name: str

class NamePatch(TypedDict):
    name: str

def _(person: Person, patch: NamePatch):
    person.update(patch)  # error: [invalid-argument-type]
    person |= patch  # error: [unsupported-operator]
```

A source with an `id: NotRequired[Never]` item cannot contain `id`, so it can update the mutable
`name` item even when the source is open.

```py
class ImpossibleIdPatch(TypedDict):
    id: NotRequired[Never]
    name: str

def _(person: Person, patch: ImpossibleIdPatch):
    person.update(patch)
    person |= patch
```

## Updates with undeclared destination items

By default, an open `TypedDict`'s undeclared items behave as read-only items of type `object`. This
allows subtypes to give those items narrower types: `destination` may contain a `count` item of type
`str`. Even a closed source cannot update an undeclared destination key, because it could overwrite
such an item with an incompatible value. A non-mutating merge can include these keys because it
leaves the destination unchanged.

```py
from typing_extensions import TypedDict

class Named(TypedDict):
    name: str

class CountPatch(TypedDict, closed=True):
    count: int

def _(destination: Named, patch: CountPatch):
    destination.update(patch)  # error: [invalid-argument-type]
    destination |= patch  # error: [unsupported-operator]
    reveal_type(destination | patch)  # revealed: Named
```

Explicit mutable extra items permit these updates when the source's value types are compatible. An
`object` extra-item type accepts both integer and string values, while `int` only accepts the
integer patch. Explicit read-only extra items reject writes even when their value type is
compatible.

```py
from typing_extensions import ReadOnly

class ObjectExtras(Named, extra_items=object): ...
class IntExtras(Named, extra_items=int): ...
class ReadOnlyExtras(Named, extra_items=ReadOnly[object]): ...

class StringPatch(TypedDict, closed=True):
    count: str

def _(
    objects: ObjectExtras,
    ints: IntExtras,
    read_only: ReadOnlyExtras,
    count: CountPatch,
    text: StringPatch,
):
    objects.update(count)
    objects |= count
    objects.update(text)
    objects |= text
    ints.update(count)
    ints |= count
    ints.update(text)  # error: [invalid-argument-type]
    ints |= text  # error: [unsupported-operator]
    read_only.update(count)  # error: [invalid-argument-type]
    read_only |= count  # error: [unsupported-operator]
```

An optional bottom-typed item cannot be present, so it does not write an undeclared destination key:

```py
from typing_extensions import Never, NotRequired

class AbsentCountPatch(TypedDict, closed=True):
    count: NotRequired[Never]

def _(destination: Named, patch: AbsentCountPatch):
    destination.update(patch)
```

## Methods on `TypedDict`

```py
from typing import TypedDict
from typing_extensions import NotRequired

class Inner(TypedDict):
    inner: int

class Person(TypedDict):
    name: str
    age: int | None
    extra: NotRequired[str]
    inner: NotRequired[Inner]

def _(p: Person) -> None:
    reveal_type(p.keys())  # revealed: dict_keys[str, object]
    reveal_type(p.values())  # revealed: dict_values[str, object]

    # `get()` returns the field type for required keys (no None union)
    reveal_type(p.get("name"))  # revealed: str
    reveal_type(p.get("age"))  # revealed: int | None

    # It doesn't matter if a default is specified:
    reveal_type(p.get("name", "default"))  # revealed: str
    reveal_type(p.get("age", 999))  # revealed: int | None

    # `get()` can return `None` for non-required keys
    reveal_type(p.get("extra"))  # revealed: str | None
    reveal_type(p.get("extra", "default"))  # revealed: str

    # The type of the default parameter can be anything:
    reveal_type(p.get("extra", 0))  # revealed: str | Literal[0]

    # Even another typed dict:
    reveal_type(p.get("inner", {"inner": 0}))  # revealed: Inner

    # We allow access to unknown keys (they could be set for a subtype of Person)
    reveal_type(p.get("unknown"))  # revealed: Unknown | None
    reveal_type(p.get("unknown", "default"))  # revealed: Unknown | Literal["default"]

    # `pop()` only works on non-required fields
    reveal_type(p.pop("extra"))  # revealed: str
    reveal_type(p.pop("extra", "fallback"))  # revealed: str
    # error: [invalid-argument-type] "Cannot pop required field 'name' from TypedDict `Person`"
    reveal_type(p.pop("name"))  # revealed: Unknown

    # Similar to above, the default parameter can be of any type:
    reveal_type(p.pop("extra", 0))  # revealed: str | Literal[0]

    # `setdefault()` always returns the field type
    reveal_type(p.setdefault("name", "Alice"))  # revealed: str
    reveal_type(p.setdefault("extra", "default"))  # revealed: str

    # error: [invalid-typed-dict-key] "Unknown key "extraz" for TypedDict `Person` - did you mean "extra"?"
    reveal_type(p.setdefault("extraz", "value"))  # revealed: Unknown
```

Known-key `get()` calls also use the field type as bidirectional context when that produces a valid
default:

```py
from typing import TypedDict

class ResolvedData(TypedDict, total=False):
    x: int

class Payload(TypedDict, total=False):
    resolved: ResolvedData

class Payload2(TypedDict, total=False):
    resolved: ResolvedData

def takes_resolved(value: ResolvedData) -> None: ...
def _(payload: Payload) -> None:
    reveal_type(payload.get("resolved", {}))  # revealed: ResolvedData
    takes_resolved(payload.get("resolved", {}))

def _(payload: Payload | Payload2) -> None:
    reveal_type(payload.get("resolved", {}))  # revealed: ResolvedData
    takes_resolved(payload.get("resolved", {}))
```

Keys with identical declared types retain their common value type when the key is a union of
literals. Required and non-required fields remain separate because only non-required fields can
return the default:

```py
from typing import Literal, NotRequired, TypedDict

class Counts(TypedDict):
    first: int
    second: int
    optional_first: NotRequired[int]
    optional_second: NotRequired[int]

def equivalent_keys(
    data: Counts,
    required: Literal["first", "second"],
    optional: Literal["optional_first", "optional_second"],
    default: bytes,
) -> None:
    reveal_type(data.get(required))  # revealed: int
    reveal_type(data.get(required, default))  # revealed: int
    reveal_type(data.get(optional))  # revealed: int | None
    reveal_type(data.get(optional, default))  # revealed: int | bytes
    reveal_type(data.get("optional_second", default))  # revealed: int | bytes
```

The field type also provides context for an empty dictionary default with a union of optional keys:

```py
class ResolvedPayload(TypedDict, total=False):
    first: ResolvedData
    second: ResolvedData

def _(data: ResolvedPayload, key: Literal["first", "second"]):
    reveal_type(data.get(key, {}))  # revealed: ResolvedData
```

Grouping currently uses type identity. Reordered unions get separate overloads, as do a PEP 695 type
alias and its target. TODO: Group keys with equivalent declared types.

```py
class ReorderedFields(TypedDict):
    first: int | str
    second: str | int

def _(data: ReorderedFields, key: Literal["first", "second"]):
    reveal_type(data.get(key))  # revealed: Unknown | None
```

Nested calls can infer different defaults even when the overloads for different keys share a
synthetic type variable.

```py
from typing import TypedDict
from typing_extensions import assert_type

class Record(TypedDict, total=False):
    name: str
    count: int

def _(record: Record, backup: bytes) -> None:
    assert_type(record.get("count", record.get("name", backup)), int | str | bytes)
```

The overload for a later key can give the default a different type context.

```py
from typing_extensions import NotRequired, TypeForm, TypedDict

class Fields(TypedDict):
    text: str
    form: NotRequired[TypeForm[int]]

def _(data: Fields):
    value: TypeForm[int] = data.get("form", 1)  # error: [invalid-type-form]
```

With a gradual default, the specialized known-key overload and generic default overload both match,
so we currently fall back to `Unknown`:

```py
from typing import Any, TypedDict

class GradualDefault(TypedDict, total=False):
    x: int

def _(td: GradualDefault, default: Any) -> None:
    reveal_type(td.get("x", default))  # revealed: Unknown
```

Synthesized `get()` on unions falls back to generic resolution when a key is missing from one arm:

```py
class HasX(TypedDict):
    x: int

class NoX(TypedDict):
    y: str

class OptX(TypedDict):
    x: NotRequired[int]

def _(u: HasX | NoX) -> None:
    # Key "x" is missing from `NoX`, so specialization does not apply.
    reveal_type(u.get("x"))  # revealed: int | Unknown | None

def union_get(u: HasX | OptX, default: bytes) -> None:
    # `HasX.x` is required (returns `int`), `OptX.x` is not (returns `int | None`).
    reveal_type(u.get("x"))  # revealed: int | None
    reveal_type(u.get("x", default))  # revealed: int | bytes

def mixed_get(u: OptX | dict[str, bytes]) -> None:
    reveal_type(u.get("x"))  # revealed: int | None | bytes

class Wrapper:
    def __init__(self, record: OptX):
        self.get = record.pop

def stored_method(wrapper: Wrapper) -> None:
    reveal_type(wrapper.get("x"))  # revealed: int
```

`pop()` also uses the field type as bidirectional context for the default argument:

```py
class Config(TypedDict, total=False):
    data: dict[str, int]

def _(c: Config) -> None:
    reveal_type(c.pop("data", {}))  # revealed: dict[str, int]
```

Synthesized `pop()` overloads on `TypedDict` unions correctly handle per-arm requiredness:

```py
class OptionalX(TypedDict):
    x: NotRequired[int]

class RequiredX(TypedDict):
    x: int

class OptStrX(TypedDict):
    x: NotRequired[str]

def _(v: OptionalX | RequiredX) -> None:
    # TODO: it's correct that we emit an error,
    # but this is a terrible error message:
    #
    # error: [not-callable] "Object of type `Overload[]` is not callable"
    reveal_type(v.pop("x"))  # revealed: int | Unknown

def union_pop_with_default(u: OptionalX | OptStrX) -> None:
    # `Literal[0]` is assignable to `int`, so `OptionalX` arm returns `int`; `OptStrX` arm
    # returns `str | Literal[0]`.
    reveal_type(u.pop("x", 0))  # revealed: int | str
```

Synthesized `setdefault()` overloads on `TypedDict` unions:

```py
class IntX(TypedDict):
    x: int

class StrX(TypedDict):
    x: str

def _(u: IntX | StrX) -> None:
    # error: [invalid-argument-type]
    reveal_type(u.setdefault("x", 1))  # revealed: int | str
```

## Nested defaults on a union of `TypedDict` types

When both lookups use the same literal key, each default still gets the type context of that field
on each union member. In particular, the empty dictionary is inferred as `Metadata`.

```py
from typing import Literal, TypedDict

class Metadata(TypedDict, total=False):
    title: str

class Number(TypedDict, total=False):
    type: Literal["number"]
    metadata: Metadata
    value: int
    previous: int

class Text(TypedDict, total=False):
    type: Literal["text"]
    metadata: Metadata
    value: str
    previous: str

def nested(child: Number | Text, parent: Number | Text):
    reveal_type(child.get("metadata", parent.get("metadata", {})))  # revealed: Metadata
    reveal_type(child.get("value", parent.get("previous", 0)))  # revealed: int | str
```

## Callable defaults for `get()`

A bound method used as the default keeps its generic overload. For a lambda, the expected return
type of the enclosing function can supply the parameter type.

```py
from typing import Callable, TypedDict

class Options(TypedDict, total=False):
    count: int
    parser: type[int] | None
    pop_hook: Callable[[str, str], str]

def take_count(options: Options):
    pop = options.get("pop_hook", options.pop)
    reveal_type(pop("count", "missing"))  # revealed: str | int

def choose_parser(options: Options) -> Callable[[str], int]:
    return options.get("parser", lambda text: int(reveal_type(text), 16)) or int  # revealed: str
```

## Defaults containing a `partial` of `get()`

Both defaults should match a generic `get()` overload (TODO). The conditional default currently has
different inferred types across overloads, preventing argument expansion. For the undeclared key,
error recovery takes the lambda's parameter type from `callbacks`.

```py
from collections.abc import Callable, Sequence
from functools import partial
from typing import TypedDict

Handler = Callable[[str], object]

class Options(TypedDict, total=False):
    callbacks: list[Handler]
    handlers: Sequence[Handler]

def defaults(options: Options, enabled: bool):
    handler = partial(options.get)
    # error: [no-matching-overload]
    reveal_type(options.get("handlers", [handler] if enabled else None))  # revealed: Unknown
    # error: [no-matching-overload]
    options.get("other", [handler, lambda key: reveal_type(key)])  # revealed: str
```

## `get()` with an overloaded method on another union member

Both alternatives of the default are valid for `Row`. When checking `Other.get`, we expand the
default so that each alternative can match a different overload.

```py
from typing import Protocol, TypedDict, overload

class Row(TypedDict):
    count: int
    items: list[object]

class Other(Protocol):
    @overload
    def get(self, key: str, default: list[int]) -> list[object]: ...
    @overload
    def get(self, key: str, default: int) -> list[object]: ...

def get_items(row: Row | Other, flag: bool) -> list[object]:
    return row.get("items", [1] if flag else 0)
```

## `get()` with literal union defaults

```toml
[environment]
python-version = "3.12"
```

For a non-required field, `get()` returns the union of the field type and the default type. Passing
that result to a typed function preserves all of its possible literal values:

```py
from typing import Literal, TypedDict
from typing_extensions import assert_type

Value = Literal[0, 1, 2]

class OptionalValue(TypedDict, total=False):
    value: Value

def accept(value: Value | None) -> None: ...
def optional_default(mapping: OptionalValue, default: Value | None) -> None:
    accept(mapping.get("value", default))
    result: Value | None = mapping.get("value", default)
    assert_type(result, Value | None)
```

An incompatible default is still reflected in the result and rejected by the typed function:

```py
def invalid_default(mapping: OptionalValue) -> None:
    # error: [invalid-argument-type]
    accept(mapping.get("value", "invalid"))
```

For a required field, the default cannot contribute to the result. This also holds when the field
type is a PEP 695 alias:

```py
type ValueAlias = Value

class RequiredValue(TypedDict):
    value: ValueAlias

def required_default(mapping: RequiredValue, default: Value | None) -> None:
    result: Value | None = mapping.get("value", default)
    assert_type(result, Value)
```

## Unlike normal classes

`TypedDict` types do not act like normal classes. For example, calling `type(..)` on an inhabitant
of a `TypedDict` type will return `dict`:

```py
from typing import TypedDict

class Person(TypedDict):
    name: str
    age: int | None

def _(p: Person) -> None:
    reveal_type(type(p))  # revealed: <class 'dict[str, object]'>

    reveal_type(p.__class__)  # revealed: <class 'dict[str, object]'>
```

Truthiness narrowing can give a `TypedDict` value an intersection type, but its runtime class is
still `dict`.

```py
class OptionalPerson(TypedDict, total=False):
    name: str

def narrowed_class(person: OptionalPerson) -> None:
    if person:
        reveal_type(type(person))  # revealed: <class 'dict[str, object]'>
        reveal_type(person.__class__)  # revealed: <class 'dict[str, object]'>
```

Excluding `None` from a type variable's `TypedDict` bound should also identify `dict` as the runtime
class. This is difficult to represent while preserving the type variable: `type[Person]` describes
the `TypedDict` schema constructor, not the runtime `dict` class.

```py
def exclude_none[T: Person | None](value: T) -> None:
    if value is not None:
        # TODO: Preserve the runtime class. Intersecting `type[T]` with the exact `dict`
        # class is not sufficient: specializing `T` to `Person` makes that intersection `Never`.
        reveal_type(type(value))  # revealed: type[T@exclude_none]
```

Passing a `TypedDict` to `dict()` copies it into a regular dictionary:

```py
from typing import TypedDict

class Movie(TypedDict):
    title: str
    year: int

def takes_dict(value: dict[str, object]) -> None: ...
def _(movie: Movie) -> None:
    reveal_type(dict(movie))  # revealed: dict[str, object]
    takes_dict(dict(movie))

def mixed(movie_or_int: Movie | int) -> None:
    # A union with a non-TypedDict member should still use normal overload resolution.
    dict(movie_or_int)  # error: [no-matching-overload]
```

The same result is inferred efficiently for a union of `TypedDict`s, including when the result is
checked against a bare `dict`:

```toml
[environment]
python-version = "3.12"
```

```py
from collections import ChainMap, OrderedDict, defaultdict
from collections.abc import Mapping, MutableMapping
from typing import Any, Literal, TypedDict

A = TypedDict("A", {"type": Literal["a"]})
B = TypedDict("B", {"type": Literal["b"]})
C = TypedDict("C", {"type": Literal["c"]})
D = TypedDict("D", {"type": Literal["d"]})
E = TypedDict("E", {"type": Literal["e"]})
F = TypedDict("F", {"type": Literal["f"]})
G = TypedDict("G", {"type": Literal["g"]})
H = TypedDict("H", {"type": Literal["h"]})
I = TypedDict("I", {"type": Literal["i"]})
J = TypedDict("J", {"type": Literal["j"]})
K = TypedDict("K", {"type": Literal["k"]})
L = TypedDict("L", {"type": Literal["l"]})
M = TypedDict("M", {"type": Literal["m"]})
N = TypedDict("N", {"type": Literal["n"]})
O = TypedDict("O", {"type": Literal["o"]})
P = TypedDict("P", {"type": Literal["p"]})
Q = TypedDict("Q", {"type": Literal["q"]})
R = TypedDict("R", {"type": Literal["r"]})
S = TypedDict("S", {"type": Literal["s"]})
T = TypedDict("T", {"type": Literal["t"]})
U = TypedDict("U", {"type": Literal["u"]})
V = TypedDict("V", {"type": Literal["v"]})
W = TypedDict("W", {"type": Literal["w"]})
X = TypedDict("X", {"type": Literal["x"]})

Item = A | B | C | D | E | F | G | H | I | J | K | L | M | N | O | P | Q | R | S | T | U | V | W | X

def takes_bare_dict(value: dict[Any, Any]) -> None: ...
def _(item: Item) -> None:
    reveal_type(dict(item))  # revealed: dict[str, object]
    takes_bare_dict(dict(item))

# Runtime narrowing preserves each `TypedDict` schema without exposing unrestricted dictionary
# operations. The union should still reuse its common protocol constraints.
# Regression test for https://github.com/astral-sh/ty/issues/3974.
def _(item: Item | str) -> None:
    if isinstance(item, dict):
        reveal_type(dict(item))  # revealed: dict[str, object]
```

A successful membership test for an undeclared key narrows each union member to an intersection with
a synthesized `TypedDict`. Its mapping methods should retain their precise types, and copying the
narrowed union should remain efficient even when each member has a distinct optional field:

```py
from typing import NotRequired

MembershipA = TypedDict("MembershipA", {"kind": Literal["a"], "field_a": NotRequired[int]})
MembershipB = TypedDict("MembershipB", {"kind": Literal["b"], "field_b": NotRequired[int]})
MembershipC = TypedDict("MembershipC", {"kind": Literal["c"], "field_c": NotRequired[int]})
MembershipD = TypedDict("MembershipD", {"kind": Literal["d"], "field_d": NotRequired[int]})
MembershipE = TypedDict("MembershipE", {"kind": Literal["e"], "field_e": NotRequired[int]})
MembershipF = TypedDict("MembershipF", {"kind": Literal["f"], "field_f": NotRequired[int]})
MembershipG = TypedDict("MembershipG", {"kind": Literal["g"], "field_g": NotRequired[int]})
MembershipH = TypedDict("MembershipH", {"kind": Literal["h"], "field_h": NotRequired[int]})
MembershipI = TypedDict("MembershipI", {"kind": Literal["i"], "field_i": NotRequired[int]})
MembershipJ = TypedDict("MembershipJ", {"kind": Literal["j"], "field_j": NotRequired[int]})

type MembershipItem = (
    MembershipA
    | MembershipB
    | MembershipC
    | MembershipD
    | MembershipE
    | MembershipF
    | MembershipG
    | MembershipH
    | MembershipI
    | MembershipJ
)

def _(item: MembershipItem) -> None:
    if "missing" in item:
        reveal_type(item.keys())  # revealed: dict_keys[str, object]
        reveal_type(item.items())  # revealed: dict_items[str, object]
        reveal_type(item.values())  # revealed: dict_values[str, object]
        reveal_type(item["missing"])  # revealed: object
        reveal_type(dict(item))  # revealed: dict[str, object]

def _(item: MembershipA) -> None:
    if "missing" in item:
        reveal_type(item.copy())  # revealed: MembershipA & <TypedDict with items 'missing'>
```

Adding a regular dictionary to the union should not make copying it slow:

```py
def _(item: Item | dict[str, Any]) -> None:
    reveal_type(dict(item))  # revealed: dict[str, object]
    if isinstance(item, dict):
        reveal_type(dict(item))  # revealed: dict[str, object]
```

An unrelated `Any` field on a `TypedDict` should not disable this optimization:

```py
class ItemWithAny(TypedDict):
    type: Literal["any"]
    other: Any

def _(item: Item | ItemWithAny | dict[str, Any]) -> None:
    reveal_type(dict(item))  # revealed: dict[str, object]
```

`Mapping`, `MutableMapping`, and other standard-library mappings should also be copied efficiently:

```py
def _(item: Item | Mapping[str, Any]) -> None:
    reveal_type(dict(item))  # revealed: dict[str, object]

def _(item: Item | MutableMapping[str, Any]) -> None:
    reveal_type(dict(item))  # revealed: dict[str, object]

def _(item: Item | OrderedDict[str, Any]) -> None:
    reveal_type(dict(item))  # revealed: dict[str, object]

def _(item: Item | defaultdict[str, Any]) -> None:
    reveal_type(dict(item))  # revealed: dict[str, object]

def _(item: Item | ChainMap[str, Any]) -> None:
    reveal_type(dict(item))  # revealed: dict[str, object]
```

A mapping should still be copied efficiently after `isinstance()` narrows it to a dictionary:

```py
def _(item: Item | Mapping[str, Any]) -> None:
    if isinstance(item, dict):
        reveal_type(dict(item))  # revealed: dict[str, object]
```

The union can also be assembled from type aliases:

```py
type FirstGroup = A | B | C | D | E | F | G | H
type SecondGroup = I | J | K | L | M | N | O | P
type AliasedItem = FirstGroup | SecondGroup | Q | R | S | T | U | V | W | X

def _(item: AliasedItem) -> None:
    reveal_type(dict(item))  # revealed: dict[str, object]

# Reusing sub-aliases should not make the common-constraint check exponential.
type Left0 = A
type Right0 = B
type Left1 = Left0 | Right0
type Right1 = Left0 | Right0
type Left2 = Left1 | Right1
type Right2 = Left1 | Right1
type Left3 = Left2 | Right2
type Right3 = Left2 | Right2
type Left4 = Left3 | Right3
type Right4 = Left3 | Right3
type Left5 = Left4 | Right4
type Right5 = Left4 | Right4
type Left6 = Left5 | Right5
type Right6 = Left5 | Right5
type Left7 = Left6 | Right6
type Right7 = Left6 | Right6
type Left8 = Left7 | Right7
type Right8 = Left7 | Right7
type Left9 = Left8 | Right8
type Right9 = Left8 | Right8
type Left10 = Left9 | Right9
type Right10 = Left9 | Right9
type Left11 = Left10 | Right10
type Right11 = Left10 | Right10
type Left12 = Left11 | Right11
type Right12 = Left11 | Right11
type Left13 = Left12 | Right12
type Right13 = Left12 | Right12
type Left14 = Left13 | Right13
type Right14 = Left13 | Right13
type Left15 = Left14 | Right14
type Right15 = Left14 | Right14
type Left16 = Left15 | Right15
type Right16 = Left15 | Right15
type Left17 = Left16 | Right16
type Right17 = Left16 | Right16
type Left18 = Left17 | Right17
type Right18 = Left17 | Right17
type Left19 = Left18 | Right18
type Right19 = Left18 | Right18
type Left20 = Left19 | Right19
type Right20 = Left19 | Right19
type Left21 = Left20 | Right20
type Right21 = Left20 | Right20
type Left22 = Left21 | Right21

def _(item: Left22) -> None:
    reveal_type(dict(item))  # revealed: dict[str, object]

type RecursiveItem = A | RecursiveItem  # error: [cyclic-type-alias-definition]

def _(item: RecursiveItem) -> None:
    # The common-constraint check must terminate when an alias refers back to its containing union.
    reveal_type(dict(item))  # revealed: dict[str, object]
```

Generic protocol inference must preserve structural constraints that differ from
`dict[str, object]`:

```py
from _collections_abc import dict_items
from collections.abc import Callable
from typing import Protocol, TypeVar, TypedDict, runtime_checkable

ItemsT = TypeVar("ItemsT", covariant=True)

class HasItems(Protocol[ItemsT]):
    def items(self) -> ItemsT: ...

class ItemsA(TypedDict):
    x: int

class ItemsB(TypedDict):
    x: int

def accept(value: HasItems[ItemsT], callback: Callable[[ItemsT], None]) -> None: ...
def takes_dict_items(value: dict_items[str, object]) -> None: ...
def _(value: ItemsA | ItemsB) -> None:
    accept(value, takes_dict_items)

ClearT = TypeVar("ClearT", covariant=True)

@runtime_checkable
class HasClear(Protocol):
    def clear(self) -> None: ...

class ClearResult(Protocol[ClearT]):
    def clear(self) -> ClearT: ...

class ClearA(TypedDict):
    a: int

class ClearB(TypedDict):
    b: int

def clear_result(value: ClearResult[ClearT]) -> ClearT:
    raise NotImplementedError

def _(value: ClearA | ClearB) -> None:
    if isinstance(value, HasClear):
        # Preserve the protocol constraints added by narrowing instead of extracting only the
        # positive `TypedDict` elements from these intersections.
        reveal_type(clear_result(value))  # revealed: None
```

An `isinstance()` check against a protocol can establish that `__getitem__()` returns `Any`. That
return type must be preserved for unions containing a `TypedDict`:

```py
from typing import Any, Literal, Protocol, TypeVar, TypedDict, runtime_checkable

ValueT = TypeVar("ValueT", covariant=True)

class GetValue(Protocol[ValueT]):
    def __getitem__(self, key: Literal["value"], /) -> ValueT: ...

class StringValue(TypedDict):
    value: str

@runtime_checkable
class GetAnyValue(Protocol):
    def __getitem__(self, key: Literal["value"], /) -> Any: ...

def get_value(value: GetValue[ValueT]) -> ValueT:
    raise NotImplementedError

def _(value: StringValue | dict[str, Any]) -> None:
    if isinstance(value, GetAnyValue):
        reveal_type(value)  # revealed: StringValue | dict[str, Any]
        # TODO: this returns `object` due to a synthesized `__getitem__` fallback overload on the `StringValue` TypedDict.
        # This is a generic solver limitation. Inferring `str | Any` would be more accurate.
        reveal_type(get_value(value))  # revealed: object
```

The same `Any` result must remain valid when the mapping protocol uses a bounded type variable:

```py
from _typeshed import SupportsKeysAndGetItem
from collections.abc import Iterable

BoundedValueT = TypeVar("BoundedValueT", bound=str)

@runtime_checkable
class AnyValueMapping(Protocol):
    def keys(self) -> Iterable[str]: ...
    def __getitem__(self, key: str, /) -> Any: ...

def get_bounded_mapping(value: SupportsKeysAndGetItem[str, BoundedValueT]) -> BoundedValueT:
    raise NotImplementedError

def _(value: StringValue | dict[str, Any]) -> None:
    if isinstance(value, AnyValueMapping):
        # TODO: this should not emit an `invalid-argument-type` error (see TODO above)
        # error: [invalid-argument-type]
        reveal_type(get_bounded_mapping(value))  # revealed: Unknown
```

A `TypedDict` that permits extra items of type `Any` keeps that type when copied:

```py
from typing_extensions import TypedDict as ExtensionsTypedDict

class AnyExtraItems(ExtensionsTypedDict, extra_items=Any): ...

def _(value: AnyExtraItems | dict[str, str]) -> None:
    reveal_type(dict(value))  # revealed: dict[str, Any | str]
```

A union of two such `TypedDict`s must also preserve `Any` when copied or passed to a mapping
protocol with a bounded type variable:

```py
class OtherAnyExtraItems(ExtensionsTypedDict, extra_items=Any): ...

def _(value: AnyExtraItems | OtherAnyExtraItems) -> None:
    reveal_type(dict(value))  # revealed: dict[str, Any]
    dict(value)["x"].strip()
    reveal_type(get_bounded_mapping(value))  # revealed: Any
```

Rejected common-constraint probes must not affect fallback protocol inference. Both mappings below
contain an `int`, so inference selects the `int` constraint rather than the broader `object`
constraint:

```py
from typing import Literal, Protocol, TypeVar, TypedDict

ConstrainedValue = TypeVar("ConstrainedValue", int, object, covariant=True)

class GetValue(Protocol[ConstrainedValue]):
    def __getitem__(self, key: Literal["value"], /) -> ConstrainedValue: ...

class ValueA(TypedDict):
    value: int

class ValueB(TypedDict):
    value: int

def get_value(value: GetValue[ConstrainedValue]) -> ConstrainedValue:
    raise NotImplementedError

def takes_str(value: str) -> None: ...
def _(value: ValueA | ValueB) -> None:
    reveal_type(get_value(value))  # revealed: int
    takes_str(get_value(value))  # error: [invalid-argument-type]
```

Common constraints must preserve correlations in mutable protocols:

```py
from typing import Any, Protocol, TypeVar, TypedDict

Key = TypeVar("Key", contravariant=True)
Value = TypeVar("Value")

class SetAndGet(Protocol[Key, Value]):
    def __getitem__(self, key: Key, /) -> Value: ...
    def __setitem__(self, key: Key, value: Value, /) -> None: ...

class CorrelatedA(TypedDict):
    a: Any
    b: str

class CorrelatedB(TypedDict):
    a: Any
    b: str

def set_and_get(value: SetAndGet[Key, Value], key: Key, item: Value) -> Value:
    value[key] = item
    return value[key]

def takes_int(value: int) -> None: ...
def _(value: CorrelatedA | CorrelatedB) -> None:
    takes_int(set_and_get(value, "a", 1))  # ok
```

Generic protocols that use `keys()` and `__getitem__()` can infer their type variables from a
`TypedDict`:

```py
from _typeshed import SupportsKeysAndGetItem
from typing import TypeVar, TypedDict

class Movie(TypedDict):
    title: str
    year: int

KT = TypeVar("KT")
VT = TypeVar("VT")

def copy(value: SupportsKeysAndGetItem[KT, VT]) -> dict[KT, VT]:
    return dict(value)

def _(movie: Movie) -> None:
    reveal_type(copy(movie))  # revealed: dict[str, object]
```

Also, the "attributes" on the class definition cannot be accessed. Neither on the class itself, nor
on inhabitants of the type defined by the class:

```py
# error: [missing-attribute] "Class `Person` has no attribute `name`"
Person.name

def _(P: type[Person]):
    # error: [missing-attribute] "Object of type `type[Person]` has no attribute `name`"
    P.name

def _(p: Person) -> None:
    # error: [missing-attribute] "Object of type `Person` has no attribute `name`"
    p.name

    type(p).name  # error: [missing-attribute] "Class `dict[str, object]` has no attribute `name`"
```

## Special properties

### Python 3.12

```toml
[environment]
python-version = "3.12"
```

`TypedDict` class definitions have some special properties that can be used for introspection:

```py
from typing import TypedDict as TypingTypedDict
from typing_extensions import TypedDict

class StdlibPerson(TypingTypedDict):
    name: str

StdlibFunctionalPerson = TypingTypedDict("StdlibFunctionalPerson", {"name": str})
DynamicStdlibPerson = type("DynamicStdlibPerson", (StdlibPerson,), {})

class Person(TypedDict):
    name: str
    age: int | None

FunctionalPerson = TypedDict("FunctionalPerson", {"name": str, "age": int | None})
DynamicPerson = type("DynamicPerson", (Person,), {})

class Employee(Person):
    employee_id: int

class GenericPerson[T](TypedDict):
    value: T

StdlibPerson.__closed__  # error: [missing-attribute]
StdlibPerson.__readonly_keys__  # error: [missing-attribute]
StdlibFunctionalPerson.__closed__  # error: [missing-attribute]
DynamicStdlibPerson.__closed__  # error: [missing-attribute]

reveal_type(Person.__total__)  # revealed: bool
reveal_type(Person.__required_keys__)  # revealed: frozenset[str]
reveal_type(Person.__optional_keys__)  # revealed: frozenset[str]
reveal_type(Person.__closed__)  # revealed: bool | None
reveal_type(Person.__extra_items__)  # revealed: Any
reveal_type(Person.__readonly_keys__)  # revealed: frozenset[str]
reveal_type(FunctionalPerson.__closed__)  # revealed: bool | None
reveal_type(FunctionalPerson.__extra_items__)  # revealed: Any
reveal_type(Employee.__closed__)  # revealed: bool | None
reveal_type(DynamicPerson.__closed__)  # revealed: bool | None
reveal_type(GenericPerson[int].__readonly_keys__)  # revealed: frozenset[str]
```

These attributes cannot be accessed on inhabitants:

```py
def _(person: Person) -> None:
    person.__total__  # error: [missing-attribute]
    person.__required_keys__  # error: [missing-attribute]
    person.__optional_keys__  # error: [missing-attribute]
    person.__closed__  # error: [missing-attribute]
    person.__extra_items__  # error: [missing-attribute]
```

Also, they cannot be accessed on `type(person)`, as that would be `dict` at runtime:

```py
def _(person: Person) -> None:
    type(person).__total__  # error: [missing-attribute]
    type(person).__required_keys__  # error: [missing-attribute]
    type(person).__optional_keys__  # error: [missing-attribute]
    type(person).__closed__  # error: [missing-attribute]
    type(person).__extra_items__  # error: [missing-attribute]
```

But they _can_ be accessed on `type[Person]`, because this function would accept the class object
`Person` as an argument:

```py
def accepts_typed_dict_class(t_person: type[Person]) -> None:
    reveal_type(t_person.__total__)  # revealed: bool
    reveal_type(t_person.__required_keys__)  # revealed: frozenset[str]
    reveal_type(t_person.__optional_keys__)  # revealed: frozenset[str]
    reveal_type(t_person.__closed__)  # revealed: bool | None
    reveal_type(t_person.__extra_items__)  # revealed: Any

accepts_typed_dict_class(Person)

def accepts_stdlib_typed_dict_class(t_person: type[StdlibPerson]) -> None:
    t_person.__closed__  # error: [missing-attribute]
```

### Python 3.13

The standard-library `TypedDict` has the PEP 705 attributes on Python 3.13, but not the PEP 728
attributes:

```toml
[environment]
python-version = "3.13"
```

```py
from typing import TypedDict

class Foo(TypedDict):
    x: int

reveal_type(Foo.__readonly_keys__)  # revealed: frozenset[str]
Foo.__closed__  # error: [missing-attribute]
```

### Python 3.15

On Python 3.15 and newer, classes defined using the standard-library `TypedDict` also have the PEP
728 attributes:

```toml
[environment]
python-version = "3.15"
```

```py
from typing import TypedDict

class Person(TypedDict):
    name: str

reveal_type(Person.__closed__)  # revealed: bool | None
reveal_type(Person.__extra_items__)  # revealed: Any
```

## Subclassing

```toml
[environment]
python-version = "3.12"
```

`TypedDict` types can be subclassed. The subclass can add new keys:

```py
from typing import TypedDict

class Person(TypedDict):
    name: str

class Employee(Person):
    employee_id: int

alice: Employee = {"name": "Alice", "employee_id": 1}

# error: [missing-typed-dict-key] "Missing required key 'employee_id' in TypedDict `Employee` constructor"
eve: Employee = {"name": "Eve"}

def combine(p: Person, e: Employee):
    reveal_type(p.copy())  # revealed: Person
    reveal_type(e.copy())  # revealed: Employee

    reveal_type(p | p)  # revealed: Person
    reveal_type(e | e)  # revealed: Employee

    # `Employee` is assignable to `Person`, so the result is `Person` in both directions.
    # The result dict will also contain the `employee_id` key at runtime, but that's
    # compatible with `Person` (which simply doesn't require it).
    reveal_type(p | e)  # revealed: Person
    reveal_type(e | p)  # revealed: Person
```

The `TypedDict` special forms from `typing` and `typing_extensions` cannot both appear in the same
bases list:

```py
from typing import TypedDict as TypingTypedDict
from typing_extensions import TypedDict as TypingExtensionsTypedDict

class MixedTypedDict(TypingTypedDict, TypingExtensionsTypedDict): ...  # error: [duplicate-base]
```

When inheriting from a `TypedDict` with a different `total` setting, inherited fields maintain their
original requirement status, while new fields follow the child class's `total` setting:

```py
from typing import TypedDict

# Case 1: total=True parent, total=False child
class PersonBase(TypedDict):
    id: int  # required (from total=True)
    name: str  # required (from total=True)

class PersonOptional(PersonBase, total=False):
    age: int  # optional (from total=False)
    email: str  # optional (from total=False)

# Inherited fields keep their original requirement status
person1 = PersonOptional(id=1, name="Alice")  # Valid - id/name still required
person2 = PersonOptional(id=1, name="Alice", age=25)  # Valid - age optional
person3 = PersonOptional(id=1, name="Alice", email="alice@test.com")  # Valid

# These should be errors - missing required inherited fields
# error: [missing-typed-dict-key] "Missing required key 'id' in TypedDict `PersonOptional` constructor"
person_invalid1 = PersonOptional(name="Bob")

# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `PersonOptional` constructor"
person_invalid2 = PersonOptional(id=2)

# Case 2: total=False parent, total=True child
class PersonBaseOptional(TypedDict, total=False):
    id: int  # optional (from total=False)
    name: str  # optional (from total=False)

class PersonRequired(PersonBaseOptional):  # total=True by default
    age: int  # required (from total=True)

# New fields in child are required, inherited fields stay optional
person4 = PersonRequired(age=30)  # Valid - only age required, id/name optional
person5 = PersonRequired(id=1, name="Charlie", age=35)  # Valid - all provided

# This should be an error - missing required new field
# error: [missing-typed-dict-key] "Missing required key 'age' in TypedDict `PersonRequired` constructor"
person_invalid3 = PersonRequired(id=3, name="David")
```

This also works with `Required` and `NotRequired`:

```py
from typing_extensions import TypedDict, Required, NotRequired

# Case 3: Mixed inheritance with Required/NotRequired
class PersonMixed(TypedDict, total=False):
    id: Required[int]  # required despite total=False
    name: str  # optional due to total=False

class Employee(PersonMixed):  # total=True by default
    department: str  # required due to total=True

# id stays required (Required override), name stays optional, department is required
emp1 = Employee(id=1, department="Engineering")  # Valid
emp2 = Employee(id=2, name="Eve", department="Sales")  # Valid

# Errors for missing required keys
# error: [missing-typed-dict-key] "Missing required key 'id' in TypedDict `Employee` constructor"
emp_invalid1 = Employee(department="HR")

# error: [missing-typed-dict-key] "Missing required key 'department' in TypedDict `Employee` constructor"
emp_invalid2 = Employee(id=3)
```

## Class-based inheritance from functional `TypedDict`

Class-based TypedDicts can inherit from functional TypedDicts:

```py
from typing import TypedDict

Base = TypedDict("Base", {"a": int}, total=False)

class Child(Base):
    b: str
    c: list[int]

child1 = Child(b="hello", c=[1, 2, 3])
child2 = Child(a=1, b="world", c=[])

reveal_type(child1["a"])  # revealed: int
reveal_type(child1["b"])  # revealed: str
reveal_type(child1["c"])  # revealed: list[int]

# error: [missing-typed-dict-key] "Missing required key 'b' in TypedDict `Child` constructor"
bad_child1 = Child(c=[1])

# error: [missing-typed-dict-key] "Missing required key 'c' in TypedDict `Child` constructor"
bad_child2 = Child(b="test")
```

## Subclassing an imported recursive `TypedDict`

Checking a subclass can be the first time ty needs the fields of its base. Here, resolving
`Node.parent` leads back to `Node` itself. We should still diagnose the incompatible override.

```toml
[environment]
extra-paths = ["/packages"]
```

`/packages/model.py`:

```py
from __future__ import annotations
from typing_extensions import ReadOnly, TypedDict

class Base(TypedDict, extra_items=ReadOnly[object]):
    parent: Node | None

class Linked(Base):
    next: Linked | None

class Node(Linked): ...
```

`app.py`:

```py
from model import Node

class Leaf(Node):
    parent: str  # error: [invalid-typed-dict-field] "Inherited mutable field type `Node | None` is incompatible with `str`"
```

## Imported fields that refer back to sibling subclasses

To check `Child`, ty needs the fields of `Node`. Resolving their annotations leads back to `Child`
and `Sibling`. We should still infer both alternatives for the inherited `extra` field.

```toml
[environment]
python-version = "3.12"
extra-paths = ["/packages"]
```

`/packages/model.py`:

```py
from __future__ import annotations

from typing import TYPE_CHECKING, Self
from typing_extensions import ReadOnly, TypedDict

if TYPE_CHECKING:
    from child import Child, Sibling

class Base(TypedDict, extra_items=ReadOnly[object]):
    value: Self | Sibling

class Linked(Base):
    target: Sibling | None

class Node(Linked):
    tag: Sibling | Self
    extra: Child | Sibling
```

`child.py`:

```py
from model import Node

class Child(Node): ...
class Sibling(Node): ...

def check(child: Child):
    reveal_type(child["extra"])  # revealed: Child | Sibling
```

## Calling `get` on a recursive `TypedDict`

To infer the return type of `Left.get`, ty collects the inherited fields of `Left`. Resolving
`Base.value` can lead back to those fields through `Child`.

```py
from __future__ import annotations
from typing_extensions import ReadOnly, TypedDict

class Base(TypedDict, extra_items=ReadOnly[object]):
    value: Child | None

class Left(Base):
    left: Left | None

class Right(Base):
    right: int | Child

class Child(Left, Right): ...

def make_left() -> Left:
    return {"value": None, "left": None}

reveal_type(make_left().get("value"))  # revealed: Child | None
```

## Incompatible field overrides

Overriding an inherited `TypedDict` field must preserve the compatibility rules from the typing
spec. We reject both direct overwrites and incompatible merges from multiple bases.

Mutable fields are invariant, so they cannot be overwritten with a different type, even if the new
type is a subtype of the old one:

```py
from typing import TypedDict
from typing_extensions import NotRequired, ReadOnly, Required

class Base(TypedDict):
    value: int

class BadSubtype(Base):
    # error: [invalid-typed-dict-field] "Inherited mutable field type `int` is incompatible with `bool`"
    value: bool

FunctionalBase = TypedDict("FunctionalBase", {"value": int})

class BadFunctionalSubtype(FunctionalBase):
    # error: [invalid-typed-dict-field] "Inherited mutable field type `int` is incompatible with `bool`"
    value: bool

class L(TypedDict):
    value: int

class R(TypedDict):
    value: bool

class BadMerge(L, R):  # error: [invalid-typed-dict-field] "Inherited mutable field type `bool` is incompatible with `int`"
    pass

class R2(TypedDict):
    value: int
    other: str

class GoodMerge(L, R2):
    pass
```

Read-only fields, on the other hand, can be overwritten with a compatible read-only type (a
subtype):

```py
class ReadOnlyBase(TypedDict):
    value: ReadOnly[int]

class ReadOnlySubtype(ReadOnlyBase):
    value: ReadOnly[bool]

class BadReadOnlySubtype(ReadOnlyBase):
    # error: [invalid-typed-dict-field] "Inherited read-only field type `int` is not assignable from `object`"
    value: ReadOnly[object]
```

Read-only fields can be made mutable in a subtype, but not the other way around:

```py
named_dict: ReadOnlyBase = {"value": 1}
named_dict["value"] = 2  # error: [invalid-assignment]

class MutableSubtype(ReadOnlyBase):
    value: int

album: MutableSubtype = {"value": 1}
album["value"] = 2  # no error here

class MutableBase(TypedDict):
    value: int

class BadReadOnlySubtype(MutableBase):
    # error: [invalid-typed-dict-field] "Mutable inherited fields cannot be redeclared as read-only"
    value: ReadOnly[int]
```

Read-only, non-required fields can be made required in a subtype, but not the other way around:

```py
class OptionalName(TypedDict):
    name: ReadOnly[NotRequired[str]]

optional_name: OptionalName = {}

class RequiredName(OptionalName):
    name: ReadOnly[Required[str]]

required_name: RequiredName = {"name": "Flood"}
bad_required_name: RequiredName = {}  # error: [missing-typed-dict-key]

class RequiredName(TypedDict):
    name: ReadOnly[Required[str]]

class BadOptionalName(RequiredName):
    # error: [invalid-typed-dict-field] "Required inherited fields cannot be redeclared as `NotRequired`"
    name: ReadOnly[NotRequired[str]]
```

This is not allowed for mutable fields, however (in either direction):

```py
class MutableNotRequired(TypedDict):
    value: NotRequired[int]

class BadNonRequiredSubtype(MutableNotRequired):
    # error: [invalid-typed-dict-field] "Mutable inherited `NotRequired` fields cannot be redeclared as required"
    value: Required[int]

class MutableRequired(TypedDict):
    value: Required[int]

class BadRequiredSubtype(MutableRequired):
    # error: [invalid-typed-dict-field] "Required inherited fields cannot be redeclared as `NotRequired`"
    value: NotRequired[int]
```

Inconsistencies are reported only once per field, even if they occur multiple times in the
hierarchy:

```py
class P1(TypedDict):
    value: str

class P2(TypedDict):
    value: str

class P3(TypedDict):
    value: str

class Child(P1, P2, P3):
    value: bytes  # error: [invalid-typed-dict-field]
```

## Generic `TypedDict`

`TypedDict`s can also be generic.

### Legacy generics

```py
from typing import Generic, TypeVar, TypedDict, Any
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_subtype_of

T = TypeVar("T")

class TaggedData(TypedDict, Generic[T]):
    data: T
    tag: str

p1: TaggedData[int] = {"data": 42, "tag": "number"}
p2: TaggedData[str] = {"data": "Hello", "tag": "text"}

# error: [invalid-argument-type] "Invalid argument to key "data" with declared type `int` on TypedDict `TaggedData[int]`: value of type `Literal["not a number"]`"
p3: TaggedData[int] = {"data": "not a number", "tag": "number"}

class Items(TypedDict, Generic[T]):
    items: list[T]

def homogeneous_list(*args: T) -> list[T]:
    return list(args)

items1: Items[int] = {"items": [1, 2, 3]}
items2: Items[str] = {"items": ["a", "b", "c"]}
items3: Items[int] = {"items": homogeneous_list(1, 2, 3)}
items4: Items[str] = {"items": homogeneous_list("a", "b", "c")}
items5: Items[int | str] = {"items": homogeneous_list(1, 2, 3)}

# structural assignability
static_assert(is_assignable_to(Items[int], Items[int]))
static_assert(is_subtype_of(Items[int], Items[int]))
static_assert(not is_assignable_to(Items[str], Items[int]))
static_assert(not is_subtype_of(Items[str], Items[int]))
static_assert(is_assignable_to(Items[Any], Items[int]))
static_assert(not is_subtype_of(Items[Any], Items[int]))
```

### PEP-695 generics

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypedDict, Any
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_subtype_of

class TaggedData[T](TypedDict):
    data: T
    tag: str

p1: TaggedData[int] = {"data": 42, "tag": "number"}
p2: TaggedData[str] = {"data": "Hello", "tag": "text"}

# error: [invalid-argument-type] "Invalid argument to key "data" with declared type `int` on TypedDict `TaggedData[int]`: value of type `Literal["not a number"]`"
p3: TaggedData[int] = {"data": "not a number", "tag": "number"}

class Items[T](TypedDict):
    items: list[T]

def homogeneous_list[T](*args: T) -> list[T]:
    return list(args)

items1: Items[int] = {"items": [1, 2, 3]}
items2: Items[str] = {"items": ["a", "b", "c"]}
items3: Items[int] = {"items": homogeneous_list(1, 2, 3)}
items4: Items[str] = {"items": homogeneous_list("a", "b", "c")}
items5: Items[int | str] = {"items": homogeneous_list(1, 2, 3)}

# structural assignability
static_assert(is_assignable_to(Items[int], Items[int]))
static_assert(is_subtype_of(Items[int], Items[int]))
static_assert(not is_assignable_to(Items[str], Items[int]))
static_assert(not is_subtype_of(Items[str], Items[int]))
static_assert(is_assignable_to(Items[Any], Items[int]))
static_assert(not is_subtype_of(Items[Any], Items[int]))
```

### Inherited methods

Methods on a generic `TypedDict` subclass use the subclass's type arguments when checking the
receiver. Methods that return `Self`, such as `copy()`, preserve the subclass and its
specialization.

```py
from typing import Generic, TypeVar, TypedDict

T = TypeVar("T")

class Base(TypedDict, Generic[T]):
    value: T

class Child(Base[T]): ...

def methods(child: Child[int]) -> None:
    reveal_type(child.keys())  # revealed: dict_keys[str, object]
    reveal_type(child.items())  # revealed: dict_items[str, object]
    reveal_type(child.values())  # revealed: dict_values[str, object]
    reveal_type(child.copy())  # revealed: Child[int]
```

Accessing a method through the specialized class also specializes its field types, while still
rejecting incompatible updates.

```py
def unbound_methods(child: Child[int]) -> None:
    reveal_type(Child[int].get(child, "value"))  # revealed: int
    Child[int].update(child, value=1)
    Child[int].update(child, value="wrong")  # error: [invalid-argument-type]
```

A specialized `TypedDict` subclass can also be unpacked into a call or a dictionary. Calls still
check the inherited field's specialized type against the parameter type.

```py
def takes_int(value: int) -> None: ...
def unpack(child: Child[int], wrong: Child[str]) -> None:
    takes_int(**child)
    unpacked = {**child}
    takes_int(**wrong)  # error: [invalid-argument-type]
```

### Inherited methods with type parameter defaults

An explicit specialization overrides a type parameter's default, including for inherited methods. An
unbound method accessed through the unsubscripted class uses the default when checking its receiver.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import TypedDict

class Base[T = int](TypedDict):
    value: T

class Child[T = int](Base[T]): ...

def methods(base: Base[str], child: Child[str], default: Child[int]) -> None:
    reveal_type(base.copy())  # revealed: Base[str]
    reveal_type(child.copy())  # revealed: Child[str]
    reveal_type(Child[str].copy(child))  # revealed: Child[str]
    reveal_type(Child.copy(default))  # revealed: Child[int]
    Child[int].copy(child)  # error: [invalid-argument-type]
    Child.copy(child)  # error: [invalid-argument-type]
```

### Inherited methods on closed TypedDicts

A closed generic `TypedDict` subclass exposes its specialized item types through its view methods.
Its inherited `copy()` method also preserves the specialization.

```toml
[environment]
python-version = "3.12"
```

```py
from typing_extensions import TypedDict

class Base[T](TypedDict, closed=True):
    value: T

class Child[T](Base[T]): ...

def methods(child: Child[int]) -> None:
    reveal_type(child.keys())  # revealed: dict_keys[Literal["value"], int]
    reveal_type(child.items())  # revealed: dict_items[Literal["value"], int]
    reveal_type(child.values())  # revealed: dict_values[Literal["value"], int]
    reveal_type(child.copy())  # revealed: Child[int]
```

### Specialized constructor signatures

An explicitly specialized constructor substitutes its type parameter in both the receiver and the
fields.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypedDict

class Box[T](TypedDict):
    value: T

# revealed: Overload[(self: Box[int], map: Box[int], /, *, value: int = ...) -> None, (self: Box[int], /, *, value: int) -> None]
reveal_type(Box[int].__init__)
```

### Constructor inference from keyword arguments

Both PEP 695 and legacy generic constructors infer their type arguments from keyword values.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Generic, TypeVar, TypedDict

class Box[T](TypedDict):
    value: T

reveal_type(Box(value=1))  # revealed: Box[int]

T = TypeVar("T")

class LegacyBox(TypedDict, Generic[T]):
    value: T

reveal_type(LegacyBox(value=1))  # revealed: LegacyBox[int]
```

### Generic constructor diagnostics

Generic constructors preserve the usual diagnostics for missing and unexpected fields.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypedDict

class Box[T](TypedDict):
    value: T

Box()  # error: [missing-typed-dict-key]
Box(value=1, extra=2)  # error: [unknown-typed-dict-constructor-key]
```

An invalid field value points to the field declaration and retains the usual `TypedDict`
annotations.

```py
class LabeledBox[T](TypedDict):
    value: T
    label: str

# snapshot: invalid-argument-type
LabeledBox(value=1, label=2)
```

```snapshot
error[invalid-argument-type]: Invalid argument to key "label" with declared type `str` on TypedDict `LabeledBox`
  --> src/mdtest_snippet.py:13:27
   |
13 | LabeledBox(value=1, label=2)
   | ----------          ------^
   | |                   |     |
   | |                   |     value of type `Literal[2]`
   | |                   key has declared type `str`
   | TypedDict `LabeledBox`
info: Item declaration
  --> src/mdtest_snippet.py:10:5
   |
10 |     label: str
   |     ---------- Item declared here
```

### Constructor inference from multiple fields

Different fields can contribute different types to the same type parameter.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypedDict

class Pair[T](TypedDict):
    first: T
    second: T

reveal_type(Pair(first=1, second="x"))  # revealed: Pair[int | str]
```

### Constructor inference from inherited fields

An inherited field constrains the child class's type parameter.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypedDict

class Base[T](TypedDict):
    value: T

class Child[T](Base[T]):
    pass

reveal_type(Child(value=1))  # revealed: Child[int]
```

### Constructor inference and mapping arguments

A named keyword can infer the element type of a mutable container.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypedDict

class ListBox[T](TypedDict):
    value: list[T]

reveal_type(ListBox(value=[1]))  # revealed: ListBox[int]
```

Positional and unpacked dictionary literals are validated but do not yet infer type arguments.

```py
# TODO: Infer `ListBox[int]`.
reveal_type(ListBox({"value": [1]}))  # revealed: ListBox[Unknown]
# TODO: Infer `ListBox[int]`.
reveal_type(ListBox(**{"value": [1]}))  # revealed: ListBox[Unknown]
```

A dictionary containing different field types, or multiple unpacked dictionaries, must not cause
spurious argument errors.

```py
class Pair[T](TypedDict):
    first: T
    second: str

reveal_type(Pair(**{"first": 1, "second": "x"}))  # revealed: Pair[Unknown]
reveal_type(Pair(**{"first": 1}, **{"second": "x"}))  # revealed: Pair[Unknown]
```

### Constructor inference from unpacked TypedDicts

Unpacking a `TypedDict` with required keys contributes each field's type to constructor inference.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import NotRequired, TypedDict

class Source(TypedDict):
    value: int

class Box[T](TypedDict):
    value: T

def unpack(source: Source):
    reveal_type(Box(**source))  # revealed: Box[int]
```

A type alias to a single `TypedDict` contributes the same field information.

```py
type SourceAlias = Source

def unpack_alias(source: SourceAlias):
    reveal_type(Box(**source))  # revealed: Box[int]
```

Different unpacked `TypedDict` arguments retain their separate field types.

```py
class First(TypedDict):
    first: int

class Second(TypedDict):
    second: str

class Pair[T](TypedDict):
    first: T
    second: str

def unpack_multiple(first: First, second: Second):
    reveal_type(Pair(**first, **second))  # revealed: Pair[int]
```

An optional source key does not satisfy a required constructor field.

```py
class MaybeSource(TypedDict):
    value: NotRequired[int]

def unpack_optional(source: MaybeSource):
    Box(**source)  # error: [missing-typed-dict-key]
```

### Constructor inference from unpacked TypedDict unions

A union can associate different value types with different callbacks. Inference remains gradual
because combining those fields independently would reject a valid constructor call.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Callable, TypedDict

class IntSource(TypedDict):
    value: int
    callback: Callable[[int], None]

class StrSource(TypedDict):
    value: str
    callback: Callable[[str], None]

class Box[T](TypedDict):
    value: T
    callback: Callable[[T], None]

def unpack(source: IntSource | StrSource):
    reveal_type(Box(**source))  # revealed: Box[Unknown]
```

### Constructor inference from recursive fields

Recursive construction remains valid even though the outer constructor cannot yet infer its type
argument from the nested value.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import NotRequired, TypedDict

class Node[T](TypedDict):
    value: NotRequired[T]
    child: NotRequired["Node[T]"]

# TODO: Infer `Node[int]`.
reveal_type(Node(child=Node(value=1)))  # revealed: Node[Unknown]
```

A recursive field wrapped in a union also remains diagnostic-free.

```py
class UnionNode[T](TypedDict):
    value: NotRequired[T]
    child: NotRequired["UnionNode[T] | None"]

# TODO: Infer `UnionNode[int]`.
reveal_type(UnionNode(child=UnionNode(value=1)))  # revealed: UnionNode[Unknown]
```

The same applies when a type alias wraps the recursive union.

```py
class AliasNode[T](TypedDict):
    value: NotRequired[T]
    child: NotRequired["AliasNodeChild[T]"]

type AliasNodeChild[T] = AliasNode[T] | None

# TODO: Infer `AliasNode[int]`.
reveal_type(AliasNode(child=AliasNode(value=1)))  # revealed: AliasNode[Unknown]
```

### Constructor inference through recursive aliases

A generic `TypedDict` inside a recursive alias does not acquire an incompatible type argument from
another constructor field. Both alias syntaxes preserve the unresolved outer type argument.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypedDict, TypeVar

T = TypeVar("T")

class Item[T](TypedDict):
    value: T

Tree = Item[T] | list["Tree[T]"]
type ExplicitTree[T] = Item[T] | list[ExplicitTree[T]]

class Box[T](TypedDict):
    data: Tree[T]
    marker: T

class ExplicitBox[T](TypedDict):
    data: ExplicitTree[T]
    marker: T

reveal_type(Box(data={"value": 1}, marker="x"))  # revealed: Box[Unknown]
reveal_type(ExplicitBox(data={"value": 1}, marker="x"))  # revealed: ExplicitBox[Unknown]
reveal_type(Box(data=Item(value=1), marker="x"))  # revealed: Box[Unknown]
reveal_type(ExplicitBox(data=Item(value=1), marker="x"))  # revealed: ExplicitBox[Unknown]
```

Aliases whose type arguments change at every recursive step also keep constructor inference
conservative.

```py
Growing = tuple[T, "Growing[list[T]] | None"]
type ExplicitGrowing[T] = tuple[T, ExplicitGrowing[list[T]] | None]

class GrowingBox[T](TypedDict):
    data: Growing[T]

class ExplicitGrowingBox[T](TypedDict):
    data: ExplicitGrowing[T]

reveal_type(GrowingBox(data=(1, None)))  # revealed: GrowingBox[Unknown]
reveal_type(ExplicitGrowingBox(data=(1, None)))  # revealed: ExplicitGrowingBox[Unknown]
```

### Constructor inference from nested values

Nested `TypedDict` fields do not yet contribute constraints to the outer constructor.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypedDict

class Inner[T](TypedDict):
    value: T

class Outer[T](TypedDict):
    inner: Inner[T]
    marker: T

# TODO: Infer `Outer[int | str]`.
reveal_type(Outer(inner=Inner(value=1), marker="x"))  # revealed: Outer[Unknown]
```

A nested dictionary literal also falls back without exposing an internal type parameter.

```py
# TODO: Infer `Outer[int | str]`.
reveal_type(Outer(inner={"value": 1}, marker="x"))  # revealed: Outer[Unknown]
```

A generic `TypedDict` nested in a container or type alias must not acquire an incompatible concrete
type from another field.

```py
type MaybeInner[T] = Inner[T] | None

class AliasOuter[T](TypedDict):
    values: list[MaybeInner[T]]
    marker: T

# TODO: Infer `AliasOuter[int | str]`.
outer = AliasOuter(values=[Inner(value=1)], marker="x")
reveal_type(outer)  # revealed: AliasOuter[Unknown]
item = outer["values"][0]
if item is not None:
    reveal_type(item["value"])  # revealed: Unknown
```

A non-generic nested `TypedDict` does not prevent another field from inferring the type argument.

```py
class FixedInner(TypedDict):
    value: int

class FixedOuter[T](TypedDict):
    inner: FixedInner
    marker: T

reveal_type(FixedOuter(inner={"value": 1}, marker="x"))  # revealed: FixedOuter[str]
```

A type alias without a nested `TypedDict` still contributes its ordinary field constraints.

```py
type Values[T] = list[T]

class AliasBox[T](TypedDict):
    value: Values[T]

reveal_type(AliasBox(value=[1]))  # revealed: AliasBox[int]
```

### Constructor inference with upper bounds

A literal upper bound preserves its literal, while an ordinary `int` upper bound permits the usual
promotion.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Literal, TypedDict

class LiteralBound[T: Literal[1]](TypedDict):
    value: T

reveal_type(LiteralBound(value=1))  # revealed: LiteralBound[Literal[1]]

class IntBound[T: int](TypedDict):
    value: T

reveal_type(IntBound(value=1))  # revealed: IntBound[int]
```

### Constructor inference with callable parameters

A callback that accepts a literal type can prevent literal promotion for other arguments to a
constructor:

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Callable, Literal, TypedDict

class Box[T](TypedDict):
    value: T
    callback: Callable[[T], None]

def accepts_one(value: Literal[1]) -> None: ...

box = Box(value=1, callback=accepts_one)
reveal_type(box)  # revealed: Box[Literal[1]]
```

### Constructor inference with an expected type

The expected type can preserve a literal that inference from the value alone would promote.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Literal, TypedDict

class Box[T](TypedDict):
    value: T

literal: Box[Literal[1]] = Box(value=1)
```

A wider expected type is also respected because a mutable `TypedDict` is invariant.

```py
class Animal: ...
class Dog(Animal): ...

animal: Box[Animal] = Box(value=Dog())
```

### Constructor inference with read-only fields

A type parameter that appears only in a read-only field is covariant.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Generic, Literal, TypeVar, TypedDict
from typing_extensions import ReadOnly

class Animal: ...
class Dog(Animal): ...

class Box[T](TypedDict):
    value: ReadOnly[T]

dog = Box(value=Dog())
animal: Box[Animal] = dog
```

A read-only field also preserves a literal when the inferred value is used with a narrower type.

```py
literal_box = Box(value=1)
literal: Box[Literal[1]] = literal_box
```

A legacy type variable is invariant by default, so assigning `LegacyBox[Dog]` to `LegacyBox[Animal]`
should eventually produce an error.

```py
T = TypeVar("T")

class LegacyBox(TypedDict, Generic[T]):
    value: ReadOnly[T]

legacy_dog = LegacyBox(value=Dog())
# TODO: Reject this assignment: https://github.com/astral-sh/ty/issues/1017
legacy_animal: LegacyBox[Animal] = legacy_dog
```

### Constructor inference with contravariant fields

A read-only field is covariant in its value, while a callable is contravariant in its parameter.
Combining them makes the `TypedDict`'s type parameter contravariant.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Callable, TypedDict
from typing_extensions import ReadOnly

class Animal: ...
class Dog(Animal): ...

class Consumer[T](TypedDict):
    callback: ReadOnly[Callable[[T], None]]

def accepts_animal(value: Animal) -> None: ...
def accepts_dog(value: Dog) -> None: ...

dog_consumer: Consumer[Dog] = Consumer(callback=accepts_animal)
```

An incompatible callback reports an assignability error without producing an additional argument
error.

```py
# error: [invalid-assignment]
animal_consumer: Consumer[Animal] = Consumer(
    callback=accepts_dog,
)
```

### Constructor inference from extra items

An extra keyword constrains the type parameter used by mutable extra items.

```toml
[environment]
python-version = "3.12"
```

```py
from typing_extensions import TypedDict

class Box[T](TypedDict, extra_items=T): ...

box = Box(value=1)
reveal_type(box)  # revealed: Box[int]
box["value"] = "invalid"  # error: [invalid-assignment]
```

A nested generic extra item should constrain its enclosing `TypedDict` without rejecting the inner
constructor.

```py
class Inner[T](TypedDict):
    value: T

class NestedExtra[T](TypedDict, extra_items=Inner[T]): ...

# TODO: Infer `NestedExtra[int]`.
reveal_type(NestedExtra(item=Inner(value=1)))  # revealed: NestedExtra[Unknown]
```

### Constructor inference and context-sensitive arguments

After inferring the type parameter, the constructor checks a lambda with its inferred parameter
type.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Callable, TypedDict

class Box[T](TypedDict):
    value: T
    callback: Callable[[T], int]

Box(value=1, callback=lambda x: x.upper())  # error: [missing-attribute]
```

### Constructor inference with a contextual callable

An expected specialization supplies the parameter type of a lambda stored in a field.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Callable, TypedDict

class Box[T](TypedDict):
    value: T

direct: Box[Callable[[int], int]] = Box(value=lambda x: x.upper())  # error: [missing-attribute]
optional: Box[Callable[[int], int]] | None = Box(
    value=lambda x: x.upper(),  # error: [missing-attribute]
)
```

### Constructor inference with a default type parameter

A constructor argument takes precedence over the type parameter's default.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import TypedDict

class Defaulted[T = str](TypedDict):
    value: T

reveal_type(Defaulted(value=1))  # revealed: Defaulted[int]
```

### Validation of generic `TypedDict`s

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypedDict

class L[T](TypedDict):
    value: T

class R[T](TypedDict):
    value: T

class Merge(L[int], R[int]): ...
class MergeGeneric[T](L[T], R[T]): ...

# error: [invalid-typed-dict-field] "Inherited mutable field type `str` is incompatible with `int`"
class BadMerge(L[int], R[str]): ...

# error: [invalid-typed-dict-field] "Inherited mutable field type `T@BadMergeGeneric` is incompatible with `int`"
class BadMergeGeneric[T](L[int], R[T]): ...
```

## Recursive `TypedDict`

`TypedDict`s can also be recursive, allowing for nested structures:

```py
from __future__ import annotations
from typing import TypedDict

class Node(TypedDict):
    name: str
    parent: Node | None

root: Node = {"name": "root", "parent": None}
child: Node = {"name": "child", "parent": root}
grandchild: Node = {"name": "grandchild", "parent": child}

nested: Node = {"name": "n1", "parent": {"name": "n2", "parent": {"name": "n3", "parent": None}}}

# error: [invalid-argument-type] "Invalid argument to key "name" with declared type `str` on TypedDict `Node`: value of type `Literal[3]`"
nested_invalid: Node = {"name": "n1", "parent": {"name": "n2", "parent": {"name": 3, "parent": None}}}
```

Structural assignment works for recursive `TypedDict`s too:

```py
class Person(TypedDict):
    name: str
    parent: Person | None

def _(node: Node, person: Person):
    _: Person = node
    _: Node = person

_: Node = Person(name="Alice", parent=Node(name="Bob", parent=Person(name="Charlie", parent=None)))
```

The `Self` special form can also appear in recursive `TypedDict` fields:

```py
from typing_extensions import Self

class A(TypedDict):
    pass

class B(TypedDict):
    foo: A | Self

# error: [missing-typed-dict-key] "Missing required key 'foo' in TypedDict `B` constructor"
_: B = {}
```

TypedDict constructor calls should also use field type context when inferring nested values:

```py
from typing import TypedDict

class Comparison(TypedDict):
    field: str
    value: object

class Logical(TypedDict):
    primary: Comparison
    conditions: list[Comparison]

logical_from_literal = Logical(
    primary=Comparison(field="a", value="b"),
    conditions=[Comparison(field="c", value="d")],
)
logical_from_dict_call = Logical(dict(primary=dict(field="a", value="b"), conditions=[dict(field="c", value="d")]))

# error: [missing-typed-dict-key]
missing_primary_from_dict_call = Logical(primary=dict(field="a"), conditions=[dict(field="c", value="d")])

# error: [missing-typed-dict-key]
missing_primary_from_literal = Logical(primary={"field": "a"}, conditions=[dict(field="c", value="d")])
```

## Function/assignment syntax

TypedDicts can be created using the functional syntax:

```py
from typing_extensions import TypedDict
from ty_extensions._internal import reveal_mro

Movie = TypedDict("Movie", {"name": str, "year": int})

reveal_type(Movie)  # revealed: <class 'Movie'>
reveal_mro(Movie)  # revealed: (<class 'Movie'>, typing.TypedDict, <class 'object'>)

movie = Movie(name="The Matrix", year=1999)

reveal_type(movie)  # revealed: Movie
reveal_type(movie["name"])  # revealed: str
reveal_type(movie["year"])  # revealed: int
```

An empty functional `TypedDict` should pass an empty dict for the `fields` argument:

```py
from typing_extensions import TypedDict

Empty = TypedDict("Empty", {})
empty = Empty()

reveal_type(Empty)  # revealed: <class 'Empty'>
reveal_type(empty)  # revealed: Empty

EmptyPartial = TypedDict("EmptyPartial", {}, total=False)
reveal_type(EmptyPartial())  # revealed: EmptyPartial
```

Omitting the `fields` argument entirely is an error:

```py
from typing_extensions import TypedDict

# error: [missing-argument] "No argument provided for required parameter `fields` of function `TypedDict`"
Empty = TypedDict("Empty")
reveal_type(Empty)  # revealed: type[Mapping[str, object]] & Unknown
```

Constructor validation also works with dict literals:

```py
from typing_extensions import TypedDict

Film = TypedDict("Film", {"title": str, "year": int})

# Valid usage
film1 = Film({"title": "The Matrix", "year": 1999})
film2 = Film(title="Inception", year=2010)

reveal_type(film1)  # revealed: Film
reveal_type(film2)  # revealed: Film

# error: [invalid-argument-type] "Invalid argument to key "year" with declared type `int` on TypedDict `Film`: value of type `Literal["not a year"]`"
invalid_type = Film({"title": "Bad", "year": "not a year"})

# error: [missing-typed-dict-key] "Missing required key 'year' in TypedDict `Film` constructor"
missing_key = Film({"title": "Incomplete"})

# error: [unknown-typed-dict-constructor-key] "Unknown key "director" for TypedDict `Film`"
extra_key = Film({"title": "Extra", "year": 2020, "director": "Someone"})
```

Inline functional `TypedDict`s preserve their field types too:

```py
from typing_extensions import TypedDict

inline = TypedDict("Inline", {"x": int})(x=1)
reveal_type(inline["x"])  # revealed: int

# error: [invalid-argument-type] "Invalid argument to key "x" with declared type `int` on TypedDict `InlineBad`: value of type `Literal["bad"]`"
inline_bad = TypedDict("InlineBad", {"x": int})(x="bad")
```

Inline functional `TypedDict`s preserve `ReadOnly` qualifiers:

```py
from typing_extensions import TypedDict, ReadOnly

inline_readonly = TypedDict("InlineReadOnly", {"id": ReadOnly[int]})(id=1)

# error: [invalid-assignment] "Cannot assign to key "id" on TypedDict `InlineReadOnly`: key is marked read-only"
inline_readonly["id"] = 2
```

Inline functional `TypedDict`s resolve string forward references to existing names:

```py
from typing_extensions import TypedDict

class Director:
    pass

inline_ref = TypedDict("InlineRef", {"director": "Director"})(director=Director())
reveal_type(inline_ref["director"])  # revealed: Director
```

## Function syntax with `total=False`

The `total=False` keyword makes all fields optional by default:

```py
from typing_extensions import TypedDict

# With total=False, all fields are optional by default
PartialMovie = TypedDict("PartialMovie", {"name": str, "year": int}, total=False)

# All fields are optional
partial = PartialMovie()
partial_with_name = PartialMovie(name="The Matrix")

# Non-bool arguments are rejected:
# error: [invalid-argument-type] "Invalid argument to parameter `total` of `TypedDict()`"
TotalNone = TypedDict("TotalNone", {"id": int}, total=None)

# Non-literal bool arguments are also rejected per the spec:
def f(total: bool) -> None:
    # error: [invalid-argument-type] "Invalid argument to parameter `total` of `TypedDict()`"
    TotalDynamic = TypedDict("TotalDynamic", {"id": int}, total=total)

# An expression that evaluates to a bool literal is still not a literal expression:
# error: [invalid-argument-type] "Invalid argument to parameter `total` of `TypedDict()`"
TotalExpression = TypedDict("TotalExpression", {"id": int}, total=1 == 1)
```

## Function syntax with `Required` and `NotRequired`

The `Required` and `NotRequired` wrappers can be used to override the default requiredness:

```py
from typing_extensions import TypedDict, Required, NotRequired

# With total=True (default), all fields are required unless wrapped in NotRequired
MovieWithOptional = TypedDict("MovieWithOptional", {"name": str, "year": NotRequired[int]})

# name is required, year is optional
# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `MovieWithOptional` constructor"
empty_movie = MovieWithOptional()
movie_no_year = MovieWithOptional(name="The Matrix")
reveal_type(movie_no_year)  # revealed: MovieWithOptional
reveal_type(movie_no_year["name"])  # revealed: str
reveal_type(movie_no_year["year"])  # revealed: int
```

```py
from typing_extensions import TypedDict, Required, NotRequired

# With total=False, all fields are optional unless wrapped in Required
PartialWithRequired = TypedDict("PartialWithRequired", {"name": Required[str], "year": int}, total=False)

# name is required, year is optional
# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `PartialWithRequired` constructor"
empty_partial = PartialWithRequired()
partial_no_year = PartialWithRequired(name="The Matrix")
reveal_type(partial_no_year)  # revealed: PartialWithRequired
```

## Function syntax with invalid qualifiers

All type qualifiers except for `ReadOnly`, `Required` and `NotRequired` are rejected:

```py
from typing_extensions import ClassVar, Final, TypedDict
from dataclasses import InitVar

TD1 = TypedDict("TD1", {"x": ClassVar[int]})  # error: [invalid-type-form]
TD2 = TypedDict("TD2", {"x": Final[int]})  # error: [invalid-type-form]
TD3 = TypedDict("TD3", {"x": InitVar[int]})  # error: [invalid-type-form]

class TD4(TypedDict("TD4", {"x": ClassVar[int]})): ...  # error: [invalid-type-form]
class TD5(TypedDict("TD5", {"x": Final[int]})): ...  # error: [invalid-type-form]
class TD6(TypedDict("TD6", {"x": InitVar[int]})): ...  # error: [invalid-type-form]
```

## Function syntax with `closed`

The `closed` keyword is accepted but not yet fully supported:

```py
from typing_extensions import TypedDict

# closed is accepted (no error)
OtherMessage = TypedDict("OtherMessage", {"id": int, "content": str}, closed=True)

# Non-bool arguments are rejected:
# error: [invalid-argument-type] "Invalid argument to parameter `closed` of `TypedDict()`"
ClosedNone = TypedDict("ClosedNone", {"id": int}, closed=None)

# Non-literal bool arguments are also rejected per the spec:
def f(closed: bool) -> None:
    # error: [invalid-argument-type] "Invalid argument to parameter `closed` of `TypedDict()`"
    ClosedDynamic = TypedDict("ClosedDynamic", {"id": int}, closed=closed)

# An expression that evaluates to a bool literal is still not a literal expression:
# error: [invalid-argument-type] "Invalid argument to parameter `closed` of `TypedDict()`"
ClosedExpression = TypedDict("ClosedExpression", {"id": int}, closed=1 == 1)
```

## Function syntax with `extra_items`

The `extra_items` keyword is accepted and validated as an annotation expression:

```py
from typing_extensions import ReadOnly, TypedDict, NotRequired, Required, ClassVar, Final
from dataclasses import InitVar

# extra_items is accepted (no error)
MovieWithExtras = TypedDict("MovieWithExtras", {"name": str}, extra_items=bool)

# Invalid type expressions are rejected:
# error: [invalid-syntax-in-forward-annotation] "Syntax error in forward annotation: Unexpected token at the end of an expression"
BadExtras = TypedDict("BadExtras", {"name": str}, extra_items="not a type expression")

# Forward references in extra_items are supported:
TD = TypedDict("TD", {}, extra_items="TD | None")
reveal_type(TD)  # revealed: <class 'TD'>

class Foo(TypedDict("T", {}, extra_items="Foo | None")): ...

reveal_type(Foo)  # revealed: <class 'Foo'>

# The `ReadOnly` type qualifier is valid in `extra_items` (annotation expression, not type expression):
TD2 = TypedDict("TD2", {}, extra_items=ReadOnly[int])

class Bar(TypedDict("TD3", {}, extra_items=ReadOnly[int])): ...

# But all other qualifiers are rejected:

TD4 = TypedDict("TD4", {}, extra_items=Required[int])  # error: [invalid-type-form]
TD5 = TypedDict("TD5", {}, extra_items=NotRequired[int])  # error: [invalid-type-form]
TD6 = TypedDict("TD6", {}, extra_items=ClassVar[int])  # error: [invalid-type-form]
TD7 = TypedDict("TD7", {}, extra_items=InitVar[int])  # error: [invalid-type-form]
TD8 = TypedDict("TD8", {}, extra_items=Final[int])  # error: [invalid-type-form]

class TD9(TypedDict("TD9", {}, extra_items=Required[int])): ...  # error: [invalid-type-form]
class TD10(TypedDict("TD10", {}, extra_items=NotRequired[int])): ...  # error: [invalid-type-form]
class TD11(TypedDict("TD11", {}, extra_items=ClassVar[int])): ...  # error: [invalid-type-form]
class TD12(TypedDict("TD12", {}, extra_items=InitVar[int])): ...  # error: [invalid-type-form]
class TD13(TypedDict("TD13", {}, extra_items=Final[int])): ...  # error: [invalid-type-form]
```

## Function syntax inside string annotations

A functional `TypedDict` can appear in `Annotated` metadata. Inferring `extra_items` in a stub must
retain the enclosing string's identity rather than looking up its parsed nodes in the module's
semantic index.

```pyi
from typing_extensions import Annotated, TypedDict

value: "Annotated[int, TypedDict('T', {}, extra_items=int)]"
reveal_type(value)  # revealed: int
```

## Function syntax with forward references

Functional TypedDict supports forward references (string annotations):

```py
from typing_extensions import TypedDict, NotRequired

# Forward reference to a class defined below
MovieWithDirector = TypedDict("MovieWithDirector", {"title": str, "director": "Director"})

class Director:
    name: str

movie: MovieWithDirector = {"title": "The Matrix", "director": Director()}
reveal_type(movie)  # revealed: MovieWithDirector

# Forward reference to a class defined above
MovieWithDirector2 = TypedDict("MovieWithDirector2", {"title": str, "director": NotRequired["Director"]})

movie2: MovieWithDirector2 = {"title": "The Matrix"}
reveal_type(movie2)  # revealed: MovieWithDirector2
```

String annotations can also wrap the entire `Required` or `NotRequired` qualifier:

```py
from typing_extensions import TypedDict, Required, NotRequired

# NotRequired as a string annotation
TD = TypedDict("TD", {"required": str, "optional": "NotRequired[int]"})

# 'required' is required, 'optional' is not required
td1: TD = {"required": "hello"}  # Valid - optional is not required
td2: TD = {"required": "hello", "optional": 42}  # Valid - all keys provided
reveal_type(td1)  # revealed: TD
reveal_type(td1["required"])  # revealed: Literal["hello"]
reveal_type(td1["optional"])  # revealed: int

# error: [missing-typed-dict-key] "Missing required key 'required' in TypedDict `TD` constructor"
bad_td: TD = {"optional": 42}

# Also works with Required in total=False TypedDicts
TD2 = TypedDict("TD2", {"required": "Required[str]", "optional": int}, total=False)

# 'required' is required, 'optional' is not required
td3: TD2 = {"required": "hello"}  # Valid
# error: [missing-typed-dict-key] "Missing required key 'required' in TypedDict `TD2` constructor"
bad_td2: TD2 = {"optional": 42}
```

## `Unpack[TypedDict]` in `**kwargs`

Using `Unpack[TypedDict]` on a `**kwargs` parameter should expose named keyword parameters to
callers while preserving the original `TypedDict` shape inside the function body.

### Parameter binding

Inside the function, `kwargs` should still behave like the original `TypedDict`, including
flow-sensitive access to optional keys.

```py
from typing_extensions import NotRequired, Required, TypedDict, Unpack

class TD1(TypedDict):
    v1: Required[int]
    v2: NotRequired[str]

class TD2(TD1):
    v3: Required[str]

def func(**kwargs: Unpack[TD2]) -> None:
    reveal_type(kwargs)  # revealed: TD2
    reveal_type(kwargs["v1"])  # revealed: int
    if "v2" in kwargs:
        reveal_type(kwargs["v2"])  # revealed: str
    reveal_type(kwargs["v3"])  # revealed: str
```

### Call-site validation

At the call site, required keys must be provided and known keys must be type-checked. Extra keywords
are accepted as `object` for ordinary open `TypedDict`s.

```py
from typing_extensions import NotRequired, Required, TypedDict, Unpack

class TD1(TypedDict):
    v1: Required[int]
    v2: NotRequired[str]

class TD2(TD1):
    v3: Required[str]

def func(**kwargs: Unpack[TD2]) -> None:
    pass

# error: [missing-argument]
func()
func(v1=1, v3="ok")
func(v1=1, v2="optional", v3="ok")
func(v1=1, v3="ok", v4=1)

# error: [invalid-argument-type]
func(v1=1, v3=1)
```

### Extra keyword arguments

Extra keyword arguments are modeled according to the unpacked `TypedDict`'s openness and extra-item
policy.

```py
from typing_extensions import TypedDict, Unpack

class Movie(TypedDict, extra_items=bool):
    name: str

def movie(**kwargs: Unpack[Movie]) -> None:
    pass

movie(name="Blade Runner", novel_adaptation=True)

# error: [invalid-argument-type] "Expected `bool`, found `Literal[1982]`"
movie(name="Blade Runner", year=1982)

class ClosedMovie(TypedDict, closed=True):
    name: str

def closed_movie(**kwargs: Unpack[ClosedMovie]) -> None:
    pass

closed_movie(name="Blade Runner")

# error: [unknown-argument]
closed_movie(name="Blade Runner", year=1982)
```

### Assignability with explicit keyword-only signatures

A callable using `**kwargs: Unpack[TD2]` should line up with equivalent explicit keyword-only
signatures when assigning to the explicit form. The reverse assignment is rejected because an open
unpacked `TypedDict` may still receive hidden extra items.

```py
from functools import partial
from typing import Callable, ParamSpec, Protocol, TypeVar
from typing_extensions import NotRequired, Required, TypedDict, Unpack

class TD1(TypedDict):
    v1: Required[int]
    v2: NotRequired[str]

class TD2(TD1):
    v3: Required[str]

def func(**kwargs: Unpack[TD2]) -> None:
    pass

class ExtraTD(TypedDict, extra_items=int):
    name: str

def extra_typed_dict(**kwargs: Unpack[ExtraTD]) -> None:
    pass

def extra_explicit(*, name: str, **kwargs: int) -> None:
    pass

class ExplicitKwargs(Protocol):
    def __call__(self, *, v1: int, v3: str, v2: str = "") -> None: ...

class TypedDictKwargs(Protocol):
    def __call__(self, **kwargs: Unpack[TD2]) -> None: ...

class ExtraExplicitKwargs(Protocol):
    def __call__(self, *, name: str, **kwargs: int) -> None: ...

class ExtraTypedDictKwargs(Protocol):
    def __call__(self, **kwargs: Unpack[ExtraTD]) -> None: ...

explicit_ok: ExplicitKwargs = func
typed_dict_ok: TypedDictKwargs = func
extra_explicit_from_typed_dict: ExtraExplicitKwargs = extra_typed_dict
extra_typed_dict_from_explicit: ExtraTypedDictKwargs = extra_explicit

P = ParamSpec("P")
R = TypeVar("R")

def preserve_signature(callback: Callable[P, R]) -> Callable[P, R]:
    return callback

preserved_typed_dict_target: TypedDictKwargs = preserve_signature(func)
preserved_extra_explicit: ExtraExplicitKwargs = preserve_signature(extra_typed_dict)
preserved_extra_typed_dict: ExtraTypedDictKwargs = preserve_signature(extra_explicit)

def _(explicit: ExplicitKwargs, typed_dict: TypedDictKwargs) -> None:
    typed_dict_2: TypedDictKwargs = explicit  # error: [invalid-assignment]
    explicit_2: ExplicitKwargs = typed_dict

def func7(*, v1: int, v3: str, v2: str = "") -> None:
    pass

typed_dict_from_explicit: TypedDictKwargs = func7  # error: [invalid-assignment]

class EmptyOpenTD(TypedDict):
    pass

class EmptyOpenTypedDictKwargs(Protocol):
    def __call__(self, **kwargs: Unpack[EmptyOpenTD]) -> None: ...

def no_kwargs() -> None:
    pass

empty_open_typed_dict_from_explicit: EmptyOpenTypedDictKwargs = no_kwargs  # error: [invalid-assignment]

class ClosedTD(TypedDict, closed=True):
    v1: Required[int]
    v2: NotRequired[str]
    v3: Required[str]

class ClosedTypedDictKwargs(Protocol):
    def __call__(self, **kwargs: Unpack[ClosedTD]) -> None: ...

closed_typed_dict_from_explicit: ClosedTypedDictKwargs = func7

class TraditionalKwargsTD(TypedDict):
    value: int

class TraditionalKwargsTarget(Protocol):
    def __call__(self, **kwargs: Unpack[TraditionalKwargsTD]) -> None: ...

def traditional_kwargs_source(**kwargs: int) -> None:
    pass

traditional_kwargs_target: TraditionalKwargsTarget = traditional_kwargs_source  # error: [invalid-assignment]

partial_typed_dict_target: TypedDictKwargs = partial(func)
partial_explicit_target: TypedDictKwargs = partial(func7)  # error: [invalid-assignment]
partial_extra_explicit: ExtraExplicitKwargs = partial(extra_typed_dict)
partial_extra_typed_dict: ExtraTypedDictKwargs = partial(extra_explicit)
```

### Missing required keys remain incompatible

A callable that does not accept all required unpacked keys should not be assignable to the unpacked
form.

```py
from typing import Protocol
from typing_extensions import NotRequired, Required, TypedDict, Unpack

class TD(TypedDict):
    v1: Required[int]
    v2: NotRequired[str]
    v3: Required[str]

def func(**kwargs: Unpack[TD]) -> None:
    pass

class MissingRequiredKwarg(Protocol):
    def __call__(self, *, v1: int) -> None: ...

# error: [invalid-assignment]
missing_required: MissingRequiredKwarg = func
```

### Optional-only unpacked kwargs still expose named keys

An unpacked all-optional open `TypedDict` exposes its declared keys as optional named keyword
arguments while accepting extra keyword arguments as `object`.

```py
from typing import Protocol
from typing_extensions import TypedDict, Unpack

class OptionalOnlyKwargs(TypedDict, total=False):
    a: int

def accepts_optional_kwargs(**kwargs: Unpack[OptionalOnlyKwargs]) -> None:
    pass

class WantsA(Protocol):
    def __call__(self, *, a: int = 1) -> None: ...

wants_a: WantsA = accepts_optional_kwargs
accepts_optional_kwargs(b="whatever")

# error: [invalid-argument-type]
accepts_optional_kwargs(a="bad")
```

### Invalid `Unpack` signatures

These signatures should be rejected. Some of them use a well-formed `Unpack[...]` expression, but
the overall `**kwargs` signature is still invalid: mixing explicit parameters with conflicting
unpacked names, using a type variable, or using a union instead of a concrete `TypedDict`.

```py
from typing import TypeVar, Union
from typing_extensions import NotRequired, TypedDict, Unpack

class TD1(TypedDict):
    v1: int
    v2: NotRequired[str]

class TD2(TypedDict):
    v3: str

class DunderTD(TypedDict):
    __x: int

def func5(v1: int, **kwargs: Unpack[TD1]) -> None:  # error: [invalid-type-form]
    pass

T = TypeVar("T", bound=TD1)

def func6(**kwargs: Unpack[T]) -> None:  # error: [invalid-type-form]
    pass

TDUnion = Union[TD1, TD2]

def func_union(**kwargs: Unpack[TDUnion]) -> None:  # error: [invalid-type-form]
    pass

def func_nested(**kwargs: Unpack[Unpack[TD1]]) -> None:  # error: [invalid-type-form]
    pass

def func_stringified_nested(**kwargs: "Unpack[Unpack[TD1]]") -> None:  # error: [invalid-type-form]
    pass

def func_union_nested(**kwargs: Unpack[TD1] | None) -> None:  # error: [invalid-type-form]
    pass

def func_list_nested(**kwargs: list[Unpack[TD1]]) -> None:  # error: [invalid-type-form]
    pass

def func_stringified_list_nested(**kwargs: "list[Unpack[TD1]]") -> None:  # error: [invalid-type-form]
    pass

def func_keyword_only_overlap(*, v1: int, **kwargs: Unpack[TD1]) -> None:  # error: [invalid-type-form]
    pass

# error: [invalid-legacy-positional-parameter]
# error: [invalid-type-form]
def func_keyword_only_dunder_overlap(*, __x: int, **kwargs: Unpack[DunderTD]) -> None:
    pass
```

### Aliases are followed

Type aliases to a `TypedDict` should still be accepted in `Unpack`.

```py
from typing_extensions import NotRequired, Required, TypedDict, Unpack

class TD1(TypedDict):
    v1: Required[int]
    v2: NotRequired[str]

class TD2(TD1):
    v3: Required[str]

TD2Alias = TD2

def func_alias(**kwargs: Unpack[TD2Alias]) -> None:
    reveal_type(kwargs)  # revealed: TD2
```

### PEP 695 aliases are followed

PEP 695 type aliases to a `TypedDict` should still be accepted in `Unpack`.

```toml
[environment]
python-version = "3.12"
```

```py
from typing_extensions import NotRequired, Required, TypedDict, Unpack

class TD1(TypedDict):
    v1: Required[int]
    v2: NotRequired[str]

class TD2(TD1):
    v3: Required[str]

type TD2Alias = TD2

def func_alias(**kwargs: Unpack[TD2Alias]) -> None:
    reveal_type(kwargs)  # revealed: TD2
```

### Stringified annotations are followed

Quoted annotations should behave the same way as unquoted `Unpack[TypedDict]` annotations.

```py
from typing_extensions import TypedDict, Unpack

class StringifiedTD(TypedDict):
    a: int

def stringified(**kwargs: "Unpack[StringifiedTD]") -> None:
    reveal_type(kwargs)  # revealed: StringifiedTD

stringified(a=1)
```

## Bare `TypedDict` annotations in `**kwargs`

A bare `TypedDict` annotation on `**kwargs` still means “arbitrary keyword names whose values have
this `TypedDict` type”. Only `Unpack[TypedDict]` should expose named keyword parameters.

```py
from typing import Protocol
from typing_extensions import TypedDict

class BareKwargs(TypedDict):
    a: int

def plain(**kwargs: BareKwargs) -> None:
    reveal_type(kwargs)  # revealed: dict[str, BareKwargs]

plain(a=BareKwargs(a=1))

# error: [invalid-argument-type]
plain(a=1)

class BareKwargsProtocol(Protocol):
    def __call__(self, **kwargs: BareKwargs) -> None: ...

class ExplicitAProtocol(Protocol):
    def __call__(self, *, a: int) -> None: ...

bare_kwargs_ok: BareKwargsProtocol = plain

# error: [invalid-assignment]
explicit_a_bad: ExplicitAProtocol = plain

def unrelated_named_parameter(x: int, **kwargs: BareKwargs) -> None:
    reveal_type(kwargs)  # revealed: dict[str, BareKwargs]
```

## Recursive functional `TypedDict` (unstringified forward reference)

Forward references in functional `TypedDict` calls must be stringified, since the field types are
evaluated at runtime. An unstringified self-reference is an error:

```py
from typing import TypedDict

# error: [unresolved-reference] "Name `T` used when not defined"
T = TypedDict("T", {"x": T | None})
```

## Recursive functional `TypedDict`

Functional `TypedDict`s can also be recursive, referencing themselves in field types:

```py
from __future__ import annotations
from typing_extensions import TypedDict

# Self-referencing TypedDict using functional syntax
TreeNode = TypedDict("TreeNode", {"value": int, "left": "TreeNode | None", "right": "TreeNode | None"})

reveal_type(TreeNode)  # revealed: <class 'TreeNode'>

leaf: TreeNode = {"value": 1, "left": None, "right": None}
reveal_type(leaf["value"])  # revealed: Literal[1]
reveal_type(leaf["left"])  # revealed: None

tree: TreeNode = {
    "value": 10,
    "left": {"value": 5, "left": None, "right": None},
    "right": {"value": 15, "left": None, "right": None},
}

# error: [invalid-argument-type]
bad_tree: TreeNode = {"value": 1, "left": "not a node", "right": None}
```

## Recursive functional `TypedDict` in a shared expression

The recursive field is approximated during cycle recovery, while the other fields keep their types.

```py
from typing_extensions import NotRequired, TypedDict

Node = Alias = TypedDict("Node", {"child": "Node | None", "name": str, "id": NotRequired[int]})
reveal_type(Node)  # revealed: <class 'Node'>
reveal_type(Alias)  # revealed: <class 'Node'>

node = Node(child=None, name="root")
reveal_type(node["child"])  # revealed: Divergent
reveal_type(node["name"])  # revealed: str
Node(child=None, name=1)  # error: [invalid-argument-type]

Other = OtherAlias = TypedDict("Other", {"child": "OtherAlias"})
reveal_type(OtherAlias(child=None)["child"])  # revealed: Divergent
```

## Recursive functional `TypedDict` nested in an expression

```py
from typing import TypedDict

Node = (TypedDict("Node", {"child": "Node | None", "name": str}),)[0]
reveal_type(Node(child=None, name="root")["name"])  # revealed: str

def conditional(flag: bool):
    Conditional = TypedDict("Conditional", {"child": "Conditional | None"}) if flag else None
    reveal_type(Conditional)  # revealed: <class 'Conditional'> | None
```

## Recursive `extra_items` in a shared expression

```py
from typing_extensions import ReadOnly, TypedDict

Extra = Alias = TypedDict("Extra", {"name": str}, extra_items="ReadOnly[Extra]")
value = Extra(name="root")
reveal_type(value["name"])  # revealed: str
reveal_type(value["other"])  # revealed: Divergent
value["other"] = value  # error: [invalid-assignment] "key is marked read-only"
```

## Deprecated keyword-argument syntax

The deprecated keyword-argument syntax (fields as keyword arguments instead of a dict) is rejected.
This syntax is deprecated since Python 3.11, and raises an exception on Python 3.13+:

```py
from typing_extensions import TypedDict

# error: [unknown-argument] "Argument `name` does not match any known parameter of function `TypedDict`"
# error: [unknown-argument] "Argument `year` does not match any known parameter of function `TypedDict`"
# error: [missing-argument] "No argument provided for required parameter `fields` of function `TypedDict`"
Movie2 = TypedDict("Movie2", name=str, year=int)

# The invalid declaration does not cause another diagnostic when used as an annotation.
def use(value: Movie2): ...  # ok
```

## Function syntax with invalid arguments

```py
from typing_extensions import TypedDict

# snapshot: too-many-positional-arguments
TypedDict("Foo", {}, {})
# snapshot: missing-argument
TypedDict()
# snapshot: missing-argument
TypedDict("Foo")
```

```snapshot
error[too-many-positional-arguments]: Too many positional arguments to function `TypedDict`: expected 2, got 3
 --> src/mdtest_snippet.py:4:22
  |
4 | TypedDict("Foo", {}, {})
  |                      ^^

error[missing-argument]: No arguments provided for required parameters `typename` and `fields` of function `TypedDict`
 --> src/mdtest_snippet.py:6:1
  |
6 | TypedDict()
  | ^^^^^^^^^^^

error[missing-argument]: No argument provided for required parameter `fields` of function `TypedDict`
 --> src/mdtest_snippet.py:8:1
  |
8 | TypedDict("Foo")
  | ^^^^^^^^^^^^^^^^
```

```py
# snapshot: invalid-argument-type
Bad1 = TypedDict(123, {"name": str})

# snapshot: mismatched-typeddict-name
BadTypedDict3 = TypedDict("WrongName", {"name": str})
reveal_type(BadTypedDict3)  # revealed: <class 'WrongName'>
```

```snapshot
error[invalid-argument-type]: Invalid argument to parameter `typename` of `TypedDict()`
  --> src/mdtest_snippet.py:10:18
   |
10 | Bad1 = TypedDict(123, {"name": str})
   |                  ^^^ Expected `str`, found `Literal[123]`

warning[mismatched-typeddict-name]: The name passed to `TypedDict` must match the variable it is assigned to
  --> src/mdtest_snippet.py:13:27
   |
13 | BadTypedDict3 = TypedDict("WrongName", {"name": str})
   |                           ^^^^^^^^^^^ Expected "BadTypedDict3", got "WrongName"
help: Use `"BadTypedDict3"` as the name
   |
12 | # snapshot: mismatched-typeddict-name
   - BadTypedDict3 = TypedDict("WrongName", {"name": str})
13 + BadTypedDict3 = TypedDict("BadTypedDict3", {"name": str})
14 | reveal_type(BadTypedDict3)  # revealed: <class 'WrongName'>
   |
```

```py
def f(x: str) -> None:
    # snapshot: mismatched-typeddict-name
    Y = TypedDict(x, {})

def g(x: str) -> None:
    TypedDict(x, {})  # fine

name = "GoodTypedDict"
GoodTypedDict = TypedDict(name, {"name": str})
```

```snapshot
warning[mismatched-typeddict-name]: The name passed to `TypedDict` must match the variable it is assigned to
  --> src/mdtest_snippet.py:17:19
   |
17 |     Y = TypedDict(x, {})
   |                   ^ Cannot verify that a value of type `str` matches "Y"
help: Use `"Y"` as the name
   |
16 |     # snapshot: mismatched-typeddict-name
   -     Y = TypedDict(x, {})
17 +     Y = TypedDict("Y", {})
18 |
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: invalid-argument-type
Bad2 = TypedDict("Bad2", "not a dict")
# snapshot: invalid-argument-type
TypedDict("Bad2", "not a dict")
```

```snapshot
error[invalid-argument-type]: Expected a dict literal for parameter `fields` of `TypedDict()`
  --> src/mdtest_snippet.py:25:26
   |
25 | Bad2 = TypedDict("Bad2", "not a dict")
   |                          ^^^^^^^^^^^^

error[invalid-argument-type]: Expected a dict literal for parameter `fields` of `TypedDict()`
  --> src/mdtest_snippet.py:27:19
   |
27 | TypedDict("Bad2", "not a dict")
   |                   ^^^^^^^^^^^^
```

```py
def get_fields() -> dict[str, object]:
    return {"name": str}

# snapshot: invalid-argument-type
Bad2b = TypedDict("Bad2b", get_fields())
```

```snapshot
error[invalid-argument-type]: Expected a dict literal for parameter `fields` of `TypedDict()`
  --> src/mdtest_snippet.py:32:28
   |
32 | Bad2b = TypedDict("Bad2b", get_fields())
   |                            ^^^^^^^^^^^^
```

```py
# snapshot: invalid-argument-type
Bad3 = TypedDict("Bad3", {"name": str}, total="not a bool")

# snapshot: invalid-argument-type
Bad4 = TypedDict("Bad4", {"name": str}, closed=123)
```

```snapshot
error[invalid-argument-type]: Invalid argument to parameter `total` of `TypedDict()`
  --> src/mdtest_snippet.py:34:47
   |
34 | Bad3 = TypedDict("Bad3", {"name": str}, total="not a bool")
   |                                               ^^^^^^^^^^^^ Expected either `True` or `False`, got object of type `Literal["not a bool"]`

error[invalid-argument-type]: Invalid argument to parameter `closed` of `TypedDict()`
  --> src/mdtest_snippet.py:37:48
   |
37 | Bad4 = TypedDict("Bad4", {"name": str}, closed=123)
   |                                                ^^^ Expected either `True` or `False`, got object of type `Literal[123]`
```

```py
tup = ("foo", "bar")
kw = {"name": str}

# snapshot: invalid-argument-type
Bad5 = TypedDict(*tup)

# snapshot: invalid-argument-type
Bad6 = TypedDict("Bad6", {"name": str}, **kw)
```

```snapshot
error[invalid-argument-type]: Variadic positional arguments are not supported in `TypedDict()` calls
  --> src/mdtest_snippet.py:42:18
   |
42 | Bad5 = TypedDict(*tup)
   |                  ^^^^

error[invalid-argument-type]: Variadic keyword arguments are not supported in `TypedDict()` calls
  --> src/mdtest_snippet.py:45:41
   |
45 | Bad6 = TypedDict("Bad6", {"name": str}, **kw)
   |                                         ^^^^
```

```py
# snapshot: invalid-argument-type
Bad7 = TypedDict(*tup, "foo", "bar", **kw)

# snapshot: invalid-argument-type
# snapshot: unknown-argument
Bad7b = TypedDict("Bad7b", **kw, random_other_arg=56)
```

```snapshot
error[invalid-argument-type]: Variadic positional and keyword arguments are not supported in `TypedDict()` calls
  --> src/mdtest_snippet.py:47:18
   |
47 | Bad7 = TypedDict(*tup, "foo", "bar", **kw)
   |                  ^^^^                ----

error[invalid-argument-type]: Variadic keyword arguments are not supported in `TypedDict()` calls
  --> src/mdtest_snippet.py:51:28
   |
51 | Bad7b = TypedDict("Bad7b", **kw, random_other_arg=56)
   |                            ^^^^

error[unknown-argument]: Argument `random_other_arg` does not match any known parameter of function `TypedDict`
  --> src/mdtest_snippet.py:51:34
   |
51 | Bad7b = TypedDict("Bad7b", **kw, random_other_arg=56)
   |                                  ^^^^^^^^^^^^^^^^^^^
```

```py
kwargs = {"x": int}

# snapshot: invalid-argument-type
Bad8 = TypedDict("Bad8", {**kwargs})
# snapshot: invalid-argument-type
TypedDict("Bad8", {**kwargs})
```

```snapshot
error[invalid-argument-type]: Keyword splats are not allowed in the `fields` parameter to `TypedDict()`
  --> src/mdtest_snippet.py:55:29
   |
55 | Bad8 = TypedDict("Bad8", {**kwargs})
   |                             ^^^^^^

error[invalid-argument-type]: Keyword splats are not allowed in the `fields` parameter to `TypedDict()`
  --> src/mdtest_snippet.py:57:22
   |
57 | TypedDict("Bad8", {**kwargs})
   |                      ^^^^^^
```

```py
# snapshot: invalid-argument-type
# snapshot: invalid-argument-type
Bad81 = TypedDict("Bad81", {**kwargs, **kwargs})
# snapshot: invalid-argument-type
# snapshot: invalid-argument-type
TypedDict("Bad81", {**kwargs, **kwargs})
```

```snapshot
error[invalid-argument-type]: Keyword splats are not allowed in the `fields` parameter to `TypedDict()`
  --> src/mdtest_snippet.py:60:31
   |
60 | Bad81 = TypedDict("Bad81", {**kwargs, **kwargs})
   |                               ^^^^^^

error[invalid-argument-type]: Keyword splats are not allowed in the `fields` parameter to `TypedDict()`
  --> src/mdtest_snippet.py:60:41
   |
60 | Bad81 = TypedDict("Bad81", {**kwargs, **kwargs})
   |                                         ^^^^^^

error[invalid-argument-type]: Keyword splats are not allowed in the `fields` parameter to `TypedDict()`
  --> src/mdtest_snippet.py:63:23
   |
63 | TypedDict("Bad81", {**kwargs, **kwargs})
   |                       ^^^^^^

error[invalid-argument-type]: Keyword splats are not allowed in the `fields` parameter to `TypedDict()`
  --> src/mdtest_snippet.py:63:33
   |
63 | TypedDict("Bad81", {**kwargs, **kwargs})
   |                                 ^^^^^^
```

```py
# snapshot: invalid-argument-type
# snapshot: invalid-type-form
Bad82 = TypedDict("Bad82", {**kwargs, "foo": []})
# snapshot: invalid-argument-type
# snapshot: invalid-type-form
TypedDict("Bad82", {**kwargs, "foo": []})
```

```snapshot
error[invalid-argument-type]: Keyword splats are not allowed in the `fields` parameter to `TypedDict()`
  --> src/mdtest_snippet.py:66:31
   |
66 | Bad82 = TypedDict("Bad82", {**kwargs, "foo": []})
   |                               ^^^^^^

error[invalid-type-form]: List literals are not allowed in this context in a type expression
  --> src/mdtest_snippet.py:66:46
   |
66 | Bad82 = TypedDict("Bad82", {**kwargs, "foo": []})
   |                                              ^^
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions

error[invalid-argument-type]: Keyword splats are not allowed in the `fields` parameter to `TypedDict()`
  --> src/mdtest_snippet.py:69:23
   |
69 | TypedDict("Bad82", {**kwargs, "foo": []})
   |                       ^^^^^^

error[invalid-type-form]: List literals are not allowed in this context in a type expression
  --> src/mdtest_snippet.py:69:38
   |
69 | TypedDict("Bad82", {**kwargs, "foo": []})
   |                                      ^^
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

```py
def get_name() -> str:
    return "x"

name = get_name()

# snapshot: invalid-argument-type
Bad9 = TypedDict("Bad9", {name: int})

# snapshot: invalid-argument-type
# snapshot: invalid-type-form
Bad10 = TypedDict("Bad10", {name: 42})

# snapshot: invalid-argument-type
# snapshot: invalid-type-form
class Bad11(TypedDict("Bad11", {name: 42})): ...

# snapshot: invalid-argument-type
class Bad12(TypedDict(123, {"field": int})): ...
```

```snapshot
error[invalid-argument-type]: Expected a string-literal key in the `fields` dict of `TypedDict()`
  --> src/mdtest_snippet.py:76:27
   |
76 | Bad9 = TypedDict("Bad9", {name: int})
   |                           ^^^^ Found `str`

error[invalid-argument-type]: Expected a string-literal key in the `fields` dict of `TypedDict()`
  --> src/mdtest_snippet.py:80:29
   |
80 | Bad10 = TypedDict("Bad10", {name: 42})
   |                             ^^^^ Found `str`

error[invalid-type-form]: Int literals are not allowed in this context in a type expression
  --> src/mdtest_snippet.py:80:35
   |
80 | Bad10 = TypedDict("Bad10", {name: 42})
   |                                   ^^ Did you mean `typing.Literal[42]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Wrap in `Literal[...]`
   |
1  + from typing import Literal
2  | from typing_extensions import TypedDict
--------------------------------------------------------------------------------
80 | # snapshot: invalid-type-form
   - Bad10 = TypedDict("Bad10", {name: 42})
81 + Bad10 = TypedDict("Bad10", {name: Literal[42]})
82 |
   |
note: This is an unsafe fix and may change runtime behavior

error[invalid-argument-type]: Expected a string-literal key in the `fields` dict of `TypedDict()`
  --> src/mdtest_snippet.py:84:33
   |
84 | class Bad11(TypedDict("Bad11", {name: 42})): ...
   |                                 ^^^^ Found `str`

error[invalid-type-form]: Int literals are not allowed in this context in a type expression
  --> src/mdtest_snippet.py:84:39
   |
84 | class Bad11(TypedDict("Bad11", {name: 42})): ...
   |                                       ^^ Did you mean `typing.Literal[42]`?
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
help: Wrap in `Literal[...]`
   |
1  + from typing import Literal
2  | from typing_extensions import TypedDict
--------------------------------------------------------------------------------
84 | # snapshot: invalid-type-form
   - class Bad11(TypedDict("Bad11", {name: 42})): ...
85 + class Bad11(TypedDict("Bad11", {name: Literal[42]})): ...
86 |
   |
note: This is an unsafe fix and may change runtime behavior

error[invalid-argument-type]: Invalid argument to parameter `typename` of `TypedDict()`
  --> src/mdtest_snippet.py:87:23
   |
87 | class Bad12(TypedDict(123, {"field": int})): ...
   |                       ^^^ Expected `str`, found `Literal[123]`
```

## Functional `TypedDict` with unknown fields

When a functional `TypedDict` has unparseable fields (e.g., non-literal keys), the resulting type
behaves like a `TypedDict` with no known fields. This is consistent with pyright and mypy:

```py
from typing import TypedDict

def get_name() -> str:
    return "x"

key = get_name()

# error: [invalid-argument-type] "Expected a string-literal key in the `fields` dict of `TypedDict()`"
Bad = TypedDict("Bad", {key: int})

# No known fields, so keyword arguments are rejected
# error: [unknown-typed-dict-constructor-key]
b = Bad(x=1)
reveal_type(b)  # revealed: Bad

# Field access reports unknown keys
# error: [invalid-typed-dict-key]
reveal_type(b["x"])  # revealed: Unknown
```

## Equivalence between functional and class-based `TypedDict`

Functional and class-based `TypedDict`s with the same fields are structurally equivalent:

```py
from typing import TypedDict
from typing_extensions import assert_type
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_equivalent_to

class ClassBased(TypedDict):
    name: str
    age: int

Functional = TypedDict("Functional", {"name": str, "age": int})

static_assert(is_equivalent_to(ClassBased, Functional))
static_assert(is_assignable_to(ClassBased, Functional))
static_assert(is_assignable_to(Functional, ClassBased))

cb: ClassBased = {"name": "Alice", "age": 30}
assert_type(cb, Functional)

fn: Functional = {"name": "Bob", "age": 25}
assert_type(fn, ClassBased)
```

## Subtyping between functional and class-based `TypedDict`

A functional `TypedDict` is not a subtype of a class-based one when the field types differ:

```py
from typing import TypedDict
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to

class StrFields(TypedDict):
    x: str

IntFields = TypedDict("IntFields", {"x": int})

static_assert(not is_assignable_to(IntFields, StrFields))
static_assert(not is_assignable_to(StrFields, IntFields))
```

## Methods on functional `TypedDict`

Functional `TypedDict`s support the same synthesized methods as class-based ones:

```py
from typing import TypedDict

Person = TypedDict("Person", {"name": str, "age": int})

def _(p: Person) -> None:
    # __getitem__
    reveal_type(p["name"])  # revealed: str
    reveal_type(p["age"])  # revealed: int

    # get()
    reveal_type(p.get("name"))  # revealed: str
    reveal_type(p.get("name", "default"))  # revealed: str
    reveal_type(p.get("unknown"))  # revealed: Unknown | None

    # setdefault()
    reveal_type(p.setdefault("name", "Alice"))  # revealed: str

    # __contains__
    reveal_type("name" in p)  # revealed: Literal[True]

    # __setitem__
    p["name"] = "Alice"
    # error: [invalid-assignment]
    p["name"] = 42

    # __delitem__ on required fields is an error
    # error: [invalid-argument-type]
    del p["name"]
```

Functional `TypedDict`s with `total=False` have optional fields that support `pop` and `del`:

```py
from typing import TypedDict

Partial = TypedDict("Partial", {"name": str, "extra": int}, total=False)

def _(p: Partial) -> None:
    reveal_type(p.get("name"))  # revealed: str | None
    reveal_type(p.get("name", "default"))  # revealed: str
    reveal_type(p.pop("name"))  # revealed: str
    reveal_type(p.pop("name", "fallback"))  # revealed: str
    reveal_type(p.copy())  # revealed: Partial
    del p["extra"]
```

## Merge operators on functional `TypedDict`

```py
from typing import TypedDict

Foo = TypedDict("Foo", {"x": int, "y": str})

def _(a: Foo, b: Foo) -> None:
    reveal_type(a | b)  # revealed: Foo
    reveal_type(a | {"x": 1})  # revealed: Foo
    reveal_type(a | {"x": 1, "y": "a", "z": True})  # revealed: dict[str, object]
```

## Error cases

### `typing.TypedDict` is not allowed in type expressions

```py
from typing import TypedDict

# snapshot: invalid-type-form
x: TypedDict = {"name": "Alice"}
```

```snapshot
error[invalid-type-form]: The special form `typing.TypedDict` is not allowed in type expressions
 --> src/mdtest_snippet.py:4:4
  |
4 | x: TypedDict = {"name": "Alice"}
  |    ^^^^^^^^^
help: You might have meant to use a concrete TypedDict or `collections.abc.Mapping[str, object]`
```

### `ReadOnly`, `Required` and `NotRequired` not allowed in parameter annotations or return annotations

```pyi
from typing_extensions import Required, NotRequired, ReadOnly

def bad(
    # error: [invalid-type-form] "Type qualifier `typing.Required` is not allowed in parameter annotations"
    a: Required[int],
    # error: [invalid-type-form] "Type qualifier `typing.NotRequired` is not allowed in parameter annotations"
    b: NotRequired[int],
    # error: [invalid-type-form] "Type qualifier `typing.ReadOnly` is not allowed in parameter annotations"
    c: ReadOnly[int],
): ...

# error: [invalid-type-form] "Type qualifier `typing.Required` is not allowed in return type annotations"
def bad2() -> Required[int]: ...

# error: [invalid-type-form] "Type qualifier `typing.NotRequired` is not allowed in return type annotations"
def bad2() -> NotRequired[int]: ...

# error: [invalid-type-form] "Type qualifier `typing.ReadOnly` is not allowed in return type annotations"
def bad2() -> ReadOnly[int]: ...
```

### `Required`, `NotRequired` and `ReadOnly` require exactly one argument

```py
from typing_extensions import TypedDict, ReadOnly, Required, NotRequired

class Foo(TypedDict):
    a: Required  # error: [invalid-type-form] "`Required` may not be used without a type argument"
    b: Required[()]  # error: [invalid-type-form] "Type qualifier `typing.Required` expected exactly 1 argument, got 0"
    c: Required[int, str]  # error: [invalid-type-form] "Type qualifier `typing.Required` expected exactly 1 argument, got 2"
    d: NotRequired  # error: [invalid-type-form] "`NotRequired` may not be used without a type argument"
    e: NotRequired[()]  # error: [invalid-type-form] "Type qualifier `typing.NotRequired` expected exactly 1 argument, got 0"
    # error: [invalid-type-form] "Type qualifier `typing.NotRequired` expected exactly 1 argument, got 2"
    f: NotRequired[int, str]
    g: ReadOnly  # error: [invalid-type-form] "`ReadOnly` may not be used without a type argument"
    h: ReadOnly[()]  # error: [invalid-type-form] "Type qualifier `typing.ReadOnly` expected exactly 1 argument, got 0"
    i: ReadOnly[int, str]  # error: [invalid-type-form] "Type qualifier `typing.ReadOnly` expected exactly 1 argument, got 2"
```

### `Required`, `NotRequired` and `ReadOnly` are not allowed outside `TypedDict`

```py
from typing_extensions import Required, NotRequired, TypedDict, ReadOnly

# error: [invalid-type-form] "`Required` is only allowed in TypedDict fields"
x: Required[int]
# error: [invalid-type-form] "`NotRequired` is only allowed in TypedDict fields"
y: NotRequired[str]
# error: [invalid-type-form] "`ReadOnly` is only allowed in TypedDict fields"
z: ReadOnly[str]

class MyClass:
    # error: [invalid-type-form] "`Required` is only allowed in TypedDict fields"
    x: Required[int]
    # error: [invalid-type-form] "`NotRequired` is only allowed in TypedDict fields"
    y: NotRequired[str]
    # error: [invalid-type-form] "`ReadOnly` is only allowed in TypedDict fields"
    z: ReadOnly[str]

def f():
    # error: [invalid-type-form] "`Required` is only allowed in TypedDict fields"
    x: Required[int] = 1
    # error: [invalid-type-form] "`NotRequired` is only allowed in TypedDict fields"
    y: NotRequired[str] = ""
    # error: [invalid-type-form] "`ReadOnly` is only allowed in TypedDict fields"
    z: ReadOnly[str]

# fine
MyFunctionalTypedDict = TypedDict("MyFunctionalTypedDict", {"not-an-identifier": Required[int]})

class FunctionalTypedDictSubclass(MyFunctionalTypedDict):
    y: NotRequired[int]  # fine
```

### Nested `Required` and `NotRequired`

`Required` and `NotRequired` cannot be nested inside each other:

```py
from typing_extensions import TypedDict, Required, NotRequired

class TD(TypedDict):
    # error: [invalid-type-form] "`typing.Required` cannot be nested inside `Required` or `NotRequired`"
    a: Required[Required[int]]
    # error: [invalid-type-form] "`typing.NotRequired` cannot be nested inside `Required` or `NotRequired`"
    b: NotRequired[NotRequired[int]]
    # error: [invalid-type-form] "`typing.Required` cannot be nested inside `Required` or `NotRequired`"
    c: Required[NotRequired[int]]
    # error: [invalid-type-form] "`typing.NotRequired` cannot be nested inside `Required` or `NotRequired`"
    d: NotRequired[Required[int]]
```

### `dict`-subclass inhabitants

Values that inhabit a `TypedDict` type must be instances of `dict` itself, not a subclass:

```py
from typing import Any, TypedDict

class MyDict(dict[Any, Any]):
    pass

class Person(TypedDict):
    name: str
    age: int | None

# error: [invalid-assignment] "Object of type `MyDict` is not assignable to `Person`"
x: Person = MyDict({"name": "Alice", "age": 30})
```

### Cannot be used in `isinstance` tests or `issubclass` tests

```py
from typing import TypedDict

class Person(TypedDict):
    name: str
    age: int | None

def _(obj: object, obj2: type):
    # error: [isinstance-against-typed-dict] "`TypedDict` class `Person` cannot be used as the second argument to `isinstance`"
    isinstance(obj, Person)
    # error: [isinstance-against-typed-dict] "`TypedDict` class `Person` cannot be used as the second argument to `issubclass`"
    issubclass(obj2, Person)
```

The same applies when a `TypedDict` class appears inside a tuple, including non-literal tuples:

```py
def _(obj: object, obj2: type):
    isinstance(obj, (int, Person))  # error: [isinstance-against-typed-dict]
    issubclass(obj2, (int, Person))  # error: [isinstance-against-typed-dict]
    isinstance(obj, (int, (str, Person)))  # error: [isinstance-against-typed-dict]

classes = (int, Person)

def _(obj: object):
    isinstance(obj, classes)  # error: [isinstance-against-typed-dict]
```

They also cannot be used in class patterns for `match` statements:

```py
def f(x: object):
    match x:
        # error: [isinstance-against-typed-dict] "`TypedDict` class `Person` cannot be used in a class pattern"
        case Person():
            pass
        # error: [isinstance-against-typed-dict] "`TypedDict` class `Person` cannot be used in a class pattern"
        case object(parent=Person()):
            pass
```

## Diagnostics

Snapshot tests for diagnostic messages including suggestions:

```py
from typing import TypedDict, Final

class Person(TypedDict):
    name: str
    age: int | None

def access_invalid_literal_string_key(person: Person):
    person["nane"]  # snapshot: invalid-typed-dict-key

NAME_KEY: Final = "nane"

def access_invalid_key(person: Person):
    person[NAME_KEY]  # snapshot: invalid-typed-dict-key
```

```snapshot
error[invalid-typed-dict-key]: Unknown key "nane" for TypedDict `Person`
 --> src/mdtest_snippet.py:8:12
  |
8 |     person["nane"]  # snapshot: invalid-typed-dict-key
  |     ------ ^^^^^^ Did you mean "name"?
  |     |
  |     TypedDict `Person`
help: Replace with "name"
  |
7 | def access_invalid_literal_string_key(person: Person):
  -     person["nane"]  # snapshot: invalid-typed-dict-key
8 +     person["name"]  # snapshot: invalid-typed-dict-key
9 |
  |
note: This is an unsafe fix and may change runtime behavior

error[invalid-typed-dict-key]: Unknown key "nane" for TypedDict `Person`
  --> src/mdtest_snippet.py:13:12
   |
13 |     person[NAME_KEY]  # snapshot: invalid-typed-dict-key
   |     ------ ^^^^^^^^ Unknown key "nane" - did you mean "name"?
   |     |
   |     TypedDict `Person`
```

```py
def access_with_str_key(person: Person, str_key: str):
    person[str_key]  # snapshot: non-literal-typed-dict-key
```

```snapshot
error[non-literal-typed-dict-key]: TypedDict `Person` can only be subscripted with a string literal key, got key of type `str`
  --> src/mdtest_snippet.py:15:12
   |
15 |     person[str_key]  # snapshot: non-literal-typed-dict-key
   |            ^^^^^^^
```

```py
def write_to_key_with_wrong_type(person: Person):
    person["age"] = "42"  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Invalid assignment to key "age" with declared type `int | None` on TypedDict `Person`
  --> src/mdtest_snippet.py:17:21
   |
17 |     person["age"] = "42"  # snapshot: invalid-assignment
   |     ------ -----    ^^^^ value of type `Literal["42"]`
   |     |      |
   |     |      key has declared type `int | None`
   |     TypedDict `Person`
info: Item declaration
 --> src/mdtest_snippet.py:5:5
  |
5 |     age: int | None
  |     --------------- Item declared here
```

```py
def write_to_non_existing_key(person: Person):
    person["nane"] = "Alice"  # snapshot: invalid-typed-dict-key

def write_to_non_literal_string_key(person: Person, str_key: str):
    person[str_key] = "Alice"  # snapshot: non-literal-typed-dict-key
```

```snapshot
error[invalid-typed-dict-key]: Unknown key "nane" for TypedDict `Person`
  --> src/mdtest_snippet.py:19:12
   |
19 |     person["nane"] = "Alice"  # snapshot: invalid-typed-dict-key
   |     ------ ^^^^^^ Did you mean "name"?
   |     |
   |     TypedDict `Person`
help: Replace with "name"
   |
18 | def write_to_non_existing_key(person: Person):
   -     person["nane"] = "Alice"  # snapshot: invalid-typed-dict-key
19 +     person["name"] = "Alice"  # snapshot: invalid-typed-dict-key
20 |
   |
note: This is an unsafe fix and may change runtime behavior

error[non-literal-typed-dict-key]: TypedDict `Person` can only be subscripted with a string literal key, got key of type `str`.
  --> src/mdtest_snippet.py:22:12
   |
22 |     person[str_key] = "Alice"  # snapshot: non-literal-typed-dict-key
   |            ^^^^^^^
```

```py
def create_with_invalid_string_key():
    # snapshot: unknown-typed-dict-constructor-key
    alice: Person = {"name": "Alice", "age": 30, "unknown": "Foo"}

    # snapshot: unknown-typed-dict-constructor-key
    bob = Person(name="Bob", age=25, unknown="Bar")
```

```snapshot
error[unknown-typed-dict-constructor-key]: Unknown key "unknown" for TypedDict `Person`
  --> src/mdtest_snippet.py:25:50
   |
25 |     alice: Person = {"name": "Alice", "age": 30, "unknown": "Foo"}
   |                     -----------------------------^^^^^^^^^--------
   |                     |                            |
   |                     |                            Unknown key "unknown"
   |                     TypedDict `Person`

error[unknown-typed-dict-constructor-key]: Unknown key "unknown" for TypedDict `Person`
  --> src/mdtest_snippet.py:28:38
   |
28 |     bob = Person(name="Bob", age=25, unknown="Bar")
   |           ------ TypedDict `Person`  ^^^^^^^^^^^^^ Unknown key "unknown"
```

Assignment to `ReadOnly` keys:

```py
from typing_extensions import ReadOnly

class Employee(TypedDict):
    id: ReadOnly[int]
    name: str

def write_to_readonly_key(employee: Employee):
    employee["id"] = 42  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Cannot assign to key "id" on TypedDict `Employee`
  --> src/mdtest_snippet.py:36:14
   |
36 |     employee["id"] = 42  # snapshot: invalid-assignment
   |     -------- ^^^^ key is marked read-only
   |     |
   |     TypedDict `Employee`
info: Item declaration
  --> src/mdtest_snippet.py:32:5
   |
32 |     id: ReadOnly[int]
   |     ----------------- Read-only item declared here
```

If the key uses single quotes, the autofix preserves that quoting style:

```py
def write_to_non_existing_key_single_quotes(person: Person):
    # snapshot: invalid-typed-dict-key
    person['nane'] = "Alice"  # fmt: skip
```

```snapshot
error[invalid-typed-dict-key]: Unknown key "nane" for TypedDict `Person`
  --> src/mdtest_snippet.py:39:12
   |
39 |     person['nane'] = "Alice"  # fmt: skip
   |     ------ ^^^^^^ Did you mean 'name'?
   |     |
   |     TypedDict `Person`
help: Replace with 'name'
   |
38 |     # snapshot: invalid-typed-dict-key
   -     person['nane'] = "Alice"  # fmt: skip
39 +     person['name'] = "Alice"  # fmt: skip
40 | class MovieBase(TypedDict):
   |
note: This is an unsafe fix and may change runtime behavior
```

Field override diagnostics should point at the incompatible child declaration and show inherited
declarations as separate notes:

```py
class MovieBase(TypedDict):
    name: str

class BadMovie(MovieBase):
    name: int  # snapshot: invalid-typed-dict-field

class LeftBase(TypedDict):
    value: int

class RightBase(TypedDict):
    value: str

class BadMerge(LeftBase, RightBase):  # snapshot: invalid-typed-dict-field
    pass
```

```snapshot
error[invalid-typed-dict-field]: Cannot overwrite TypedDict field `name`
  --> src/mdtest_snippet.py:44:5
   |
44 |     name: int  # snapshot: invalid-typed-dict-field
   |     ^^^^^^^^^ Inherited mutable field type `str` is incompatible with `int`
info: Field declaration
  --> src/mdtest_snippet.py:41:5
   |
41 |     name: str
   |     --------- Inherited field `name` declared here on base `MovieBase`

error[invalid-typed-dict-field]: Cannot overwrite TypedDict field `value` while merging base classes
  --> src/mdtest_snippet.py:52:7
   |
52 | class BadMerge(LeftBase, RightBase):  # snapshot: invalid-typed-dict-field
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Inherited mutable field type `str` is incompatible with `int`
info: Field declaration
  --> src/mdtest_snippet.py:47:5
   |
47 |     value: int
   |     ---------- Field `value` already inherited from another base here
info: Field declaration
  --> src/mdtest_snippet.py:50:5
   |
50 |     value: str
   |     ---------- Inherited field `value` declared here on base `RightBase`
```

## Import aliases

`TypedDict` can be imported with aliases and should work correctly:

```py
from typing import TypedDict as TD
from typing_extensions import Required

class UserWithAlias(TD, total=False):
    name: Required[str]
    age: int

user_empty = UserWithAlias(name="Alice")  # name is required
user_partial = UserWithAlias(name="Alice", age=30)

# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `UserWithAlias` constructor"
user_invalid = UserWithAlias(age=30)

reveal_type(user_empty["name"])  # revealed: str
reveal_type(user_partial["age"])  # revealed: int
```

Compatibility imports that fall back to `typing_extensions.TypedDict` should also preserve
`TypedDict` semantics:

```toml
[environment]
python-version = "3.12"
```

```py
try:
    from typing import TypedDict as CompatTypedDict
except ImportError:
    from typing_extensions import TypedDict as CompatTypedDict

class FormattedError(CompatTypedDict, total=False):
    message: str

class ErrorMessage(CompatTypedDict):
    payload: FormattedError

# `__closed__` is only available on the `typing_extensions` branch for Python 3.12.
FormattedError.__closed__  # error: [missing-attribute]

error = ErrorMessage(payload={"message": "Subscription limit reached"})
reveal_type(error["payload"])  # revealed: FormattedError

FunctionalError = CompatTypedDict("FunctionalError", {"message": str}, total=False)
functional_error: FunctionalError = {"message": "Subscription limit reached"}
```

## Shadowing behavior

When a local class shadows the `TypedDict` import, only the actual `TypedDict` import should be
treated as a `TypedDict`:

```py
from typing import TypedDict as TD

class TypedDict:
    def __init__(self):
        pass

class NotActualTypedDict(TypedDict, total=True):
    name: str

class ActualTypedDict(TD, total=True):
    name: str

not_td = NotActualTypedDict()
reveal_type(not_td)  # revealed: NotActualTypedDict

# error: [missing-typed-dict-key] "Missing required key 'name' in TypedDict `ActualTypedDict` constructor"
actual_td = ActualTypedDict()
actual_td = ActualTypedDict(name="Alice")
reveal_type(actual_td)  # revealed: ActualTypedDict
reveal_type(actual_td["name"])  # revealed: str
```

## Disjointness with other `TypedDict`s

Two `TypedDict` types are disjoint if it's impossible to come up with a third (fully-static)
`TypedDict` that's assignable to both. The simplest way to establish this is if both sides have
fields with the same name but disjoint types:

```py
from typing import TypedDict, final
from typing_extensions import ReadOnly
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

# Two simple disjoint types, to avoid relying on `@disjoint_base` special cases for built-ins like
# `int` and `str`.
@final
class Final1: ...

@final
class Final2: ...

static_assert(is_disjoint_from(Final1, Final2))

class DisjointTD1(TypedDict):
    # Make this example `ReadOnly` because that actually ends up checking the field types for
    # disjointness in practice. Mutable fields are stricter. We'll get to that below.
    disjoint: ReadOnly[Final1]
    # While we're here: It doesn't matter how many other compatible fields there are. Just the one
    # incompatible field above establishes disjointness.
    common1: object
    common2: object

class DisjointTD2(TypedDict):
    disjoint: ReadOnly[Final2]
    common1: object
    common2: object

static_assert(is_disjoint_from(DisjointTD1, DisjointTD2))
```

However, note that most pairs of non-final classes are _not_ disjoint from each other, even if
neither inherits from the other, because we could define a third class that multiply-inherits from
both. `TypedDict` disjointness takes this into account. For example:

```py
from ty_extensions._internal import is_assignable_to

class NonFinal1: ...
class NonFinal2: ...
class CommonSub(NonFinal1, NonFinal2): ...

static_assert(not is_disjoint_from(NonFinal1, NonFinal2))
static_assert(not is_assignable_to(NonFinal1, NonFinal2))
static_assert(is_assignable_to(CommonSub, NonFinal1))
static_assert(is_assignable_to(CommonSub, NonFinal2))

class NonDisjointTD1(TypedDict):
    non_disjoint: ReadOnly[NonFinal1]
    # While we're here: It doesn't matter how many "extra" fields there are, or what order the
    # fields are in. Only shared field names can establish disjointness.
    extra1: int

class NonDisjointTD2(TypedDict):
    extra2: str
    non_disjoint: ReadOnly[NonFinal2]

class CommonSubTD(TypedDict):
    extra2: str
    extra1: int
    non_disjoint: ReadOnly[CommonSub]

# The first two TDs above are not assignable in either direction...
static_assert(not is_assignable_to(NonDisjointTD1, NonDisjointTD2))
static_assert(not is_assignable_to(NonDisjointTD2, NonDisjointTD1))
# ...but they're still not disjoint...
static_assert(not is_disjoint_from(NonDisjointTD1, NonDisjointTD2))
# ...because the third TD above is assignable to both of them.
static_assert(is_assignable_to(CommonSubTD, NonDisjointTD1))
static_assert(is_assignable_to(CommonSubTD, NonDisjointTD2))
static_assert(not is_disjoint_from(CommonSubTD, NonDisjointTD1))
static_assert(not is_disjoint_from(CommonSubTD, NonDisjointTD2))
```

We made the important fields `ReadOnly` above, because those only establish disjointness when
they're disjoint themselves. However, the rules for mutable fields are stricter. Mutable fields in
common need to have _compatible_ types (in the fully-static case, equivalent types):

```py
from typing import Any, Generic, TypeVar

class IntTD(TypedDict):
    x: int

class BoolTD(TypedDict):
    x: bool

# `bool` is assignable to `int`, but `int` is not assignable to `bool`. If `x` was `ReadOnly` (even,
# as we'll see below, only on the `int` side), then these two TDs would not be disjoint, but in this
# mutable case they are.

static_assert(is_disjoint_from(IntTD, BoolTD))
static_assert(is_disjoint_from(BoolTD, IntTD))

# Gradual types: `int` is compatible with `bool | Any`, because that could materialize to
# `bool | int`, which is just `int`. (And `int | Any` and `bool | Any` are compatible with each
# other for the same reason.) However, `bool` is *not* compatible with `int | Any`, because there's
# no materialization that's equivalent to `bool`.

class IntOrAnyTD(TypedDict):
    x: int | Any

class BoolOrAnyTD(TypedDict):
    x: bool | Any

static_assert(not is_disjoint_from(IntTD, IntOrAnyTD))
static_assert(not is_disjoint_from(IntOrAnyTD, IntTD))
static_assert(not is_disjoint_from(IntTD, BoolOrAnyTD))
static_assert(not is_disjoint_from(BoolOrAnyTD, IntTD))

static_assert(not is_disjoint_from(IntOrAnyTD, BoolOrAnyTD))
static_assert(not is_disjoint_from(BoolOrAnyTD, IntOrAnyTD))

static_assert(is_disjoint_from(BoolTD, IntOrAnyTD))
static_assert(is_disjoint_from(IntOrAnyTD, BoolTD))
static_assert(not is_disjoint_from(BoolTD, BoolOrAnyTD))
static_assert(not is_disjoint_from(BoolOrAnyTD, BoolTD))

# `Any` is compatible with everything.

class AnyTD(TypedDict):
    x: Any

static_assert(not is_disjoint_from(IntTD, AnyTD))
static_assert(not is_disjoint_from(AnyTD, IntTD))
static_assert(not is_disjoint_from(BoolTD, AnyTD))
static_assert(not is_disjoint_from(AnyTD, BoolTD))
static_assert(not is_disjoint_from(IntOrAnyTD, AnyTD))
static_assert(not is_disjoint_from(AnyTD, IntOrAnyTD))
static_assert(not is_disjoint_from(BoolOrAnyTD, AnyTD))
static_assert(not is_disjoint_from(AnyTD, BoolOrAnyTD))
static_assert(not is_disjoint_from(AnyTD, AnyTD))

# This works with generic `TypedDict`s too.

class TwoIntsTD(TypedDict):
    x: int
    y: int

class TwoBoolsTD(TypedDict):
    x: bool
    y: bool

class IntBoolTD(TypedDict):
    x: int
    y: bool

T = TypeVar("T")

class TwoGenericTD(TypedDict, Generic[T]):
    x: T
    y: T

static_assert(not is_disjoint_from(TwoGenericTD[Any], TwoIntsTD))
static_assert(not is_disjoint_from(TwoGenericTD[int], TwoIntsTD))
static_assert(is_disjoint_from(TwoGenericTD[bool], TwoIntsTD))
static_assert(not is_disjoint_from(TwoGenericTD[Any], TwoBoolsTD))
static_assert(is_disjoint_from(TwoGenericTD[int], TwoBoolsTD))
static_assert(not is_disjoint_from(TwoGenericTD[bool], TwoBoolsTD))
# TODO: T can't be compatible with both `int` and `bool` at the same time, so these types should be
# disjoint, regardless of the materialization of `T`.
static_assert(not is_disjoint_from(TwoGenericTD[Any], IntBoolTD))
```

If one side is mutable but the other is not, then a "third `TypedDict` that's assignable to both"
would have to have the same type as the mutable side, so we establish disjointness if that type
isn't assignable to the immutable side:

```py
class ReadOnlyIntTD(TypedDict):
    x: ReadOnly[int]

class ReadOnlyBoolTD(TypedDict):
    x: ReadOnly[bool]

static_assert(not is_disjoint_from(ReadOnlyIntTD, ReadOnlyBoolTD))
static_assert(not is_disjoint_from(ReadOnlyBoolTD, ReadOnlyIntTD))
static_assert(not is_disjoint_from(BoolTD, ReadOnlyIntTD))
static_assert(not is_disjoint_from(ReadOnlyIntTD, BoolTD))
static_assert(is_disjoint_from(IntTD, ReadOnlyBoolTD))
static_assert(is_disjoint_from(ReadOnlyBoolTD, IntTD))
```

With mutability above we were able to make the simplifying assumption that the "third `TypedDict`
that's assignable to both" has only mutable fields, because a mutable field is always assignable to
its immutable counterpart. However, `Required` vs `NotRequired` are more complicated, because a a
`Required` field is _not_ necessarily assignable to its `NotRequired` counterpart. In particular, if
a `NotRequired` field is also mutable (intuitively, if we're allowed to `del` it), then no
`Required` field is ever assignable to it. So, if either side is `NotRequired` and mutable, and the
other side is `Required` (regardless of mutability), then that's sufficient to establish
disjointness:

```py
from typing_extensions import NotRequired

class NotRequiredIntTD(TypedDict):
    x: NotRequired[int]

class NotRequiredReadOnlyIntTD(TypedDict):
    x: NotRequired[ReadOnly[int]]

static_assert(is_disjoint_from(NotRequiredIntTD, IntTD))
static_assert(is_disjoint_from(IntTD, NotRequiredIntTD))
static_assert(is_disjoint_from(NotRequiredIntTD, ReadOnlyIntTD))
static_assert(is_disjoint_from(ReadOnlyIntTD, NotRequiredIntTD))
static_assert(not is_disjoint_from(NotRequiredIntTD, NotRequiredReadOnlyIntTD))
static_assert(not is_disjoint_from(NotRequiredReadOnlyIntTD, NotRequiredIntTD))
```

All those rules put together give us the "full disjointness table". We've pretty well tested above
that disjointness is symmetrical, so here we won't worry about asserting both directions for each
check:

```py
class NotRequiredBoolTD(TypedDict):
    x: NotRequired[bool]

class NotRequiredReadOnlyBoolTD(TypedDict):
    x: NotRequired[ReadOnly[bool]]

static_assert(not is_disjoint_from(IntTD, IntTD))
static_assert(is_disjoint_from(IntTD, BoolTD))
static_assert(not is_disjoint_from(IntTD, ReadOnlyIntTD))
static_assert(is_disjoint_from(IntTD, ReadOnlyBoolTD))
static_assert(is_disjoint_from(IntTD, NotRequiredIntTD))
static_assert(is_disjoint_from(IntTD, NotRequiredBoolTD))
static_assert(not is_disjoint_from(IntTD, NotRequiredReadOnlyIntTD))
static_assert(is_disjoint_from(IntTD, NotRequiredReadOnlyBoolTD))
static_assert(not is_disjoint_from(ReadOnlyIntTD, BoolTD))
static_assert(not is_disjoint_from(ReadOnlyIntTD, ReadOnlyIntTD))
static_assert(not is_disjoint_from(ReadOnlyIntTD, ReadOnlyBoolTD))
static_assert(is_disjoint_from(ReadOnlyIntTD, NotRequiredIntTD))
static_assert(is_disjoint_from(ReadOnlyIntTD, NotRequiredBoolTD))
static_assert(not is_disjoint_from(ReadOnlyIntTD, NotRequiredReadOnlyIntTD))
static_assert(not is_disjoint_from(ReadOnlyIntTD, NotRequiredReadOnlyBoolTD))
static_assert(is_disjoint_from(NotRequiredIntTD, BoolTD))
static_assert(is_disjoint_from(NotRequiredIntTD, ReadOnlyBoolTD))
static_assert(not is_disjoint_from(NotRequiredIntTD, NotRequiredIntTD))
static_assert(is_disjoint_from(NotRequiredIntTD, NotRequiredBoolTD))
static_assert(not is_disjoint_from(NotRequiredIntTD, NotRequiredReadOnlyIntTD))
static_assert(is_disjoint_from(NotRequiredIntTD, NotRequiredReadOnlyBoolTD))
static_assert(not is_disjoint_from(NotRequiredReadOnlyIntTD, BoolTD))
static_assert(not is_disjoint_from(NotRequiredReadOnlyIntTD, ReadOnlyBoolTD))
static_assert(not is_disjoint_from(NotRequiredReadOnlyIntTD, NotRequiredBoolTD))
static_assert(not is_disjoint_from(NotRequiredReadOnlyIntTD, NotRequiredReadOnlyIntTD))
static_assert(not is_disjoint_from(NotRequiredReadOnlyIntTD, NotRequiredReadOnlyBoolTD))
static_assert(not is_disjoint_from(BoolTD, BoolTD))
static_assert(not is_disjoint_from(BoolTD, ReadOnlyBoolTD))
static_assert(is_disjoint_from(BoolTD, NotRequiredBoolTD))
static_assert(not is_disjoint_from(BoolTD, NotRequiredReadOnlyBoolTD))
static_assert(not is_disjoint_from(ReadOnlyBoolTD, ReadOnlyBoolTD))
static_assert(is_disjoint_from(ReadOnlyBoolTD, NotRequiredBoolTD))
static_assert(not is_disjoint_from(ReadOnlyBoolTD, NotRequiredReadOnlyBoolTD))
static_assert(not is_disjoint_from(NotRequiredBoolTD, NotRequiredBoolTD))
static_assert(not is_disjoint_from(NotRequiredBoolTD, NotRequiredReadOnlyBoolTD))
static_assert(not is_disjoint_from(NotRequiredReadOnlyBoolTD, NotRequiredReadOnlyBoolTD))
```

## Disjointness with other types

```py
from typing import TypedDict, Mapping
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

class TD(TypedDict):
    x: int

class RegularNonTD: ...

static_assert(not is_disjoint_from(TD, object))
static_assert(not is_disjoint_from(TD, Mapping[str, object]))
static_assert(is_disjoint_from(TD, Mapping[int, object]))
static_assert(is_disjoint_from(TD, RegularNonTD))

# TODO: We approximate disjointness with other types `T` by asking whether `dict[str, Any]` is
# assignable to `T`. That covers common cases like the ones above, but does it have some false
# negatives with `dict` types. A `TypedDict` is almost never assignable to a `dict` (or vice versa),
# even when all of the `TypedDict`'s field types match the `dict`'s value type (and are mutable).
# The problem is that the `TypedDict` could have been assigned to from *another* `TypedDict` with
# additional fields, and we don't usually know anything about the types or mutability of those. On
# the other hand, the assignment to `dict` can be allowed if the `TypedDict` has mutable
# `extra_items` of a compatible type. See: https://typing.python.org/en/latest/spec/typeddict.html#subtyping-with-dict
static_assert(is_disjoint_from(TD, dict[str, int]))  # error: [static-assert-error]
static_assert(is_disjoint_from(TD, dict[str, str]))  # error: [static-assert-error]
```

## Narrowing tagged unions of `TypedDict`s

In a tagged union of `TypedDict`s, a common field in each member (often `"type"` or `"tag"`) is
given a distinct `Literal` type/value. We can narrow the union by constraining this field:

```py
from typing import TypedDict, Literal

class Foo(TypedDict):
    tag: Literal["foo"]

class Bar(TypedDict):
    tag: Literal[42]

class Baz(TypedDict):
    tag: Literal[b"baz"]  # `BytesLiteral` is supported.

class Bing(TypedDict):
    tag: Literal["bing"]

def _(u: Foo | Bar | Baz | Bing):
    if u["tag"] == "foo":
        reveal_type(u)  # revealed: Foo
    elif 42 == u["tag"]:
        reveal_type(u)  # revealed: Bar
    elif u["tag"] == b"baz":
        reveal_type(u)  # revealed: Baz
    else:
        reveal_type(u)  # revealed: Bing

def _(u: Foo | Bar):
    if (tag := u["tag"]) == "foo":
        reveal_type(tag)  # revealed: Literal["foo"]
        reveal_type(u)  # revealed: Foo
    else:
        reveal_type(tag)  # revealed: Literal[42]
        reveal_type(u)  # revealed: Bar
```

A union member can have several possible tags. Comparing against a different member's tag removes
the multi-tag member from the matching branch, including in unions with more than two members:

```py
class MultiTag(TypedDict):
    tag: Literal["bar", "baz"]

def two_members(u: Foo | MultiTag):
    if u["tag"] == "foo":
        reveal_type(u)  # revealed: Foo
    else:
        reveal_type(u)  # revealed: MultiTag

def three_members(u: Foo | MultiTag | Bar):
    if u["tag"] != "foo":
        reveal_type(u)  # revealed: MultiTag | Bar
    else:
        reveal_type(u)  # revealed: Foo
```

Matching one of several tags selects that member, but excluding just one of its tags does not remove
it from the union:

```py
def match_one_tag(u: Foo | MultiTag):
    if u["tag"] == "bar":
        reveal_type(u)  # revealed: MultiTag
    else:
        reveal_type(u)  # revealed: Foo | MultiTag
```

A comparison value can itself be a union of literals. Only `Foo` has a tag that can match here, but
either dictionary can fail to match when the comparison value is `"other"`:

```py
def union_comparator(u: Foo | Bing, other: Literal["foo", "other"]):
    if u["tag"] == other:
        reveal_type(u)  # revealed: Foo
    else:
        reveal_type(u)  # revealed: Foo | Bing

    if other != u["tag"]:
        reveal_type(u)  # revealed: Foo | Bing
    else:
        reveal_type(u)  # revealed: Foo
```

Boolean tags can be narrowed by truthiness, including through a generic `TypedDict` and a type
alias:

```py
import json
from typing import Generic, TypeAlias, TypeVar

T = TypeVar("T")

class Success(TypedDict, Generic[T]):
    success: Literal[True]
    result: T

class Failure(TypedDict):
    success: Literal[False]
    errors: list[str]

Response: TypeAlias = Success[int] | Failure

def _(response: Response):
    if response["success"]:
        reveal_type(response)  # revealed: Success[int]
        reveal_type(response["result"])  # revealed: int
    else:
        reveal_type(response)  # revealed: Failure
        reveal_type(response["errors"])  # revealed: list[str]

response: Response = json.loads("{}")

if not response["success"]:
    reveal_type(response)  # revealed: Failure
    reveal_type(response["errors"])  # revealed: list[str]
else:
    reveal_type(response)  # revealed: Success[int]
    reveal_type(response["result"])  # revealed: int

class TruthyIntTag(TypedDict):
    success: Literal[1]

class FalsyIntTag(TypedDict):
    success: Literal[0]

def _(response: Response | TruthyIntTag | FalsyIntTag):
    if response["success"]:
        reveal_type(response)  # revealed: Success[int] | TruthyIntTag
    else:
        reveal_type(response)  # revealed: Failure | FalsyIntTag
```

Boolean literals can also be compared explicitly. Since `True == 1`, both matching boolean and
integer tags remain in the positive branch:

```py
def boolean_comparator(response: Response | TruthyIntTag | FalsyIntTag):
    if response["success"] == True:
        reveal_type(response)  # revealed: Success[int] | TruthyIntTag
    else:
        reveal_type(response)  # revealed: Failure | FalsyIntTag
```

Enum literals are also supported as tags:

```py
from enum import Enum

class Tag(Enum):
    A = 1
    B = 2
    C = 3

class WithEnumTagA(TypedDict):
    tag: Literal[Tag.A]

class WithEnumTagB(TypedDict):
    tag: Literal[Tag.B]

class WithEnumTagC(TypedDict):
    tag: Literal[Tag.C]

def _(u: WithEnumTagA | WithEnumTagB | WithEnumTagC):
    if u["tag"] == Tag.A:
        reveal_type(u)  # revealed: WithEnumTagA
    elif u["tag"] == Tag.B:
        reveal_type(u)  # revealed: WithEnumTagB
    else:
        reveal_type(u)  # revealed: WithEnumTagC
```

Explicit enum aliases resolve to their canonical member:

```py
class AliasTag(Enum):
    A = 1
    ALSO_A = A
    B = 2

class WithAliasTagA(TypedDict):
    tag: Literal[AliasTag.A]
    a: int

class WithAliasTagAlsoA(TypedDict):
    tag: Literal[AliasTag.ALSO_A]
    also_a: int

class WithAliasTagB(TypedDict):
    tag: Literal[AliasTag.B]

def _(u: WithAliasTagA | WithAliasTagAlsoA | WithAliasTagB):
    if u["tag"] == AliasTag.A:
        reveal_type(u)  # revealed: WithAliasTagA | WithAliasTagAlsoA
    else:
        reveal_type(u)  # revealed: WithAliasTagB
```

An `IntEnum` member compares equal to its integer value without having the same literal type. The
enum and integer tags both match, so fields unique to one dictionary are not safe to access. The
dictionary with the enum tag remains possible when equality is false because it also permits
`"other"`:

```py
from enum import IntEnum

class Number(IntEnum):
    ONE = 1
    TWO = 2

class EnumTag(TypedDict):
    tag: Literal[Number.ONE, "other"]

class IntegerTag(TypedDict):
    tag: Literal[1]
    integer_only: int

def enum_tag(u: EnumTag | IntegerTag | Foo):
    if u["tag"] == 1:
        reveal_type(u)  # revealed: EnumTag | IntegerTag
        u["integer_only"]  # error: [invalid-typed-dict-key]
    else:
        reveal_type(u)  # revealed: EnumTag | Foo
```

Integer tags can also match an enum member used as the comparison value:

```py
def enum_comparator(u: EnumTag | IntegerTag | Foo):
    if u["tag"] == Number.ONE:
        reveal_type(u)  # revealed: EnumTag | IntegerTag
    else:
        reveal_type(u)  # revealed: EnumTag | Foo
```

An enum can customize `__ne__` independently of `__eq__`. An ambiguous inequality keeps the
dictionary with that enum tag in both branches, including the branch where the inequality is false:

```py
class NeverUnequal(Enum):
    A = 1
    B = 2

    def __ne__(self, other: object) -> bool:
        return False

class UnequalTag(TypedDict):
    tag: Literal[NeverUnequal.A]

def custom_inequality(u: UnequalTag | Foo | Bar):
    if u["tag"] != "foo":
        reveal_type(u)  # revealed: UnequalTag | Bar
    else:
        reveal_type(u)  # revealed: UnequalTag | Foo
```

We can descend into intersections to discover `TypedDict` types that need narrowing:

```py
from collections.abc import Mapping
from ty_extensions import Intersection

def _(u: Foo | Intersection[Bar, Mapping[str, int]]):
    if u["tag"] == "foo":
        reveal_type(u)  # revealed: Foo
    else:
        reveal_type(u)  # revealed: Bar & Mapping[str, int]
```

We can also narrow a single `TypedDict` type to `Never`:

```py
def _(u: Foo):
    if u["tag"] == "foo":
        reveal_type(u)  # revealed: Foo
    else:
        reveal_type(u)  # revealed: Never
```

An `int` tag can contain subclasses that compare equal to unrelated values, so that dictionary
remains possible in the equality branch:

```py
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to

class NonLiteralTD(TypedDict):
    tag: int

def _(u: Foo | NonLiteralTD):
    if u["tag"] == "foo":
        # We can't narrow the union here...
        reveal_type(u)  # revealed: Foo | NonLiteralTD
    else:
        # ...(even though we can here)...
        reveal_type(u)  # revealed: NonLiteralTD

# ...because `NonLiteralTD["tag"]` could be assigned to with one of these, which would make the
# first condition above true at runtime!
class WackyInt(int):
    def __eq__(self, other):
        return True

_: NonLiteralTD = {"tag": WackyInt(99)}  # allowed
```

The same reasoning applies to a tag union containing a non-literal type. The `int` alternative can
still hold a `WackyInt` that compares equal to `"foo"`:

```py
class MixedTag(TypedDict):
    tag: Literal["bar"] | int

def mixed_tag(u: Foo | MixedTag):
    if u["tag"] == "foo":
        reveal_type(u)  # revealed: Foo | MixedTag
    else:
        reveal_type(u)  # revealed: MixedTag

_: MixedTag = {"tag": WackyInt(99)}
```

Intersections containing a TypedDict with literal fields can be narrowed with equality checks. Since
`Foo` requires `tag == "foo"`, the else branch is `Never`:

```py
from ty_extensions import Intersection
from typing import Any

def _(x: Intersection[Foo, Any]):
    if x["tag"] == "foo":
        reveal_type(x)  # revealed: Foo & Any
    else:
        reveal_type(x)  # revealed: Never
```

Intersections with an `int` field remain possible in both branches:

```py
from ty_extensions import Intersection
from typing import Any

def _(x: Intersection[NonLiteralTD, Any]):
    if x["tag"] == 42:
        reveal_type(x)  # revealed: NonLiteralTD & Any
    else:
        reveal_type(x)  # revealed: NonLiteralTD & Any
```

This is especially important when the field type is disjoint from the comparison literal. Even
though a `str` subclass could override `__eq__` to return `True`, by default we assume it does not.
Since `str` and `int` are disjoint, the positive branch narrows to `Never`:

```py
from ty_extensions import Intersection
from typing import Any

class StrTagTD(TypedDict):
    tag: str

def _(x: Intersection[StrTagTD, Any]):
    if x["tag"] == 42:
        reveal_type(x)  # revealed: Never
    else:
        reveal_type(x)  # revealed: StrTagTD & Any
```

A broad tag does not prevent other dictionaries from being excluded. Although `str` contains both
literal tag types, comparing each dictionary's field separately rules out `Bing` when equality is
true and `Foo` when it is false:

```py
def mixed_string_tags(u: Foo | Bing | StrTagTD):
    if u["tag"] == "foo":
        reveal_type(u)  # revealed: Foo | StrTagTD
    else:
        reveal_type(u)  # revealed: Bing | StrTagTD
```

A broad string tag might also contain a subclass that compares equal to an integer. The comparison
does not establish that a field unique to the integer-tagged dictionary exists:

```py
class MatchesInteger(str):
    def __eq__(self, other: object) -> bool:
        return True

_: StrTagTD = {"tag": MatchesInteger("other")}

def broad_string_tag(u: StrTagTD | IntegerTag):
    if u["tag"] == 1:
        reveal_type(u)  # revealed: StrTagTD | IntegerTag
        u["integer_only"]  # error: [invalid-typed-dict-key]
    else:
        reveal_type(u)  # revealed: StrTagTD
```

An `Any` tag remains possible in both branches, while a known literal tag can still be excluded:

```py
class DynamicTag(TypedDict):
    tag: Any

def dynamic_tag(u: Foo | Bing | DynamicTag):
    if u["tag"] == "foo":
        reveal_type(u)  # revealed: Foo | (DynamicTag & ~<TypedDict with items 'tag'>)
    else:
        reveal_type(u)  # revealed: Bing | (DynamicTag & ~<TypedDict with items 'tag'>)
```

An unknown or custom comparison value can match either literal tag, so it cannot exclude either
dictionary:

```py
def dynamic_comparator(u: Foo | Bing, other: Any):
    if u["tag"] == other:
        reveal_type(u)  # revealed: Foo | Bing
    else:
        reveal_type(u)  # revealed: Foo | Bing

def custom_comparator(u: Foo | Bing, other: MatchesInteger):
    if other == u["tag"]:
        reveal_type(u)  # revealed: Foo | Bing
    else:
        reveal_type(u)  # revealed: Foo | Bing
```

We can still narrow `Literal` tags even when non-`TypedDict` types are present in the union:

```py
def _(u: Foo | Bar | dict[Any, Any]):
    if u["tag"] == "foo":
        # TODO: `dict & ~<TypedDict ...>` should simplify to `dict` here, but that's currently a
        # false negative in `is_disjoint_impl`.
        reveal_type(u)  # revealed: Foo | (dict[Any, Any] & ~<TypedDict with items 'tag'>)

# The negation(s) will simplify out if we add something to the union that doesn't inherit from
# `dict`. It just needs to support indexing with a string key.
class NotADict:
    def __getitem__(self, key): ...

def _(u: Foo | Bar | NotADict):
    if u["tag"] == 42:
        reveal_type(u)  # revealed: Bar | NotADict
```

We can also narrow `TypedDict` unions by checking whether a key (which only shows up in a subset of
the union members) is present. We can't filter the union down to just the `TypedDict`s that declare
the key, because "extra items" are allowed by default. For example, even though `Bar` here doesn't
define a `"foo"` field, it could be _assigned to_ with another `TypedDict` that does:

```py
from typing_extensions import Literal

class Foo(TypedDict):
    foo: int

class Bar(TypedDict):
    bar: int

def disappointment(u: Foo | Bar, v: Literal["foo"]):
    if "foo" in u:
        # We don't narrow to just `Foo` here...
        reveal_type(u)  # revealed: Foo | (Bar & <TypedDict with items 'foo'>)
        reveal_type(u["foo"])  # revealed: object
    else:
        # ...(even though we *can* narrow it here)...
        reveal_type(u)  # revealed: Bar

    if v in u:
        reveal_type(u)  # revealed: Foo | (Bar & <TypedDict with items 'foo'>)
        reveal_type(u["foo"])  # revealed: object
    else:
        reveal_type(u)  # revealed: Bar

# ...because `u` could turn out to be one of these.
class FooBar(TypedDict):
    foo: int
    bar: int

static_assert(is_assignable_to(FooBar, Foo))
static_assert(is_assignable_to(FooBar, Bar))

def dictionary_union(u: Foo | dict[Literal["a", "b"], int]):
    if "c" in u:
        # TODO: This should stop erroring if we prove that the `dict` arm cannot contain `"c"`.
        # error: [invalid-argument-type]
        reveal_type(u["c"])  # revealed: object

def literal_union(u: Foo | Literal["abc"]):
    if "a" in u:
        # revealed: (Foo & <TypedDict with items 'a'>) | (Literal["abc"] & <Protocol with members '__contains__'>)
        reveal_type(u)

def literal_union_key_access(obj: Foo | Literal["a"]):
    if "a" in obj:
        # Membership in a string does not imply that the string supports subscripting with that key.
        # error: [invalid-argument-type]
        reveal_type(obj["a"])  # revealed: object
```

This still accepts guarded key access in the branch, without pretending that an open `TypedDict`
must be one of the union members that explicitly declares the key:

```py
from typing import TypedDict

class FileWithBytes(TypedDict):
    bytes: bytes

class FileWithUri(TypedDict):
    uri: str

def get_bytes(file_content: FileWithBytes | FileWithUri) -> object:
    if "bytes" in file_content:
        reveal_type(file_content["bytes"])  # revealed: object
        return file_content["bytes"]
    raise ValueError
```

`not in` works in the opposite way to `in`: we can narrow in the positive case, but we cannot narrow
in the negative case. The following snippet also tests our narrowing behaviour for intersections
that contain `TypedDict`s, and unions that contain intersections that contain `TypedDict`s:

```py
from typing_extensions import Literal, Any
from ty_extensions import Intersection, static_assert
from ty_extensions._internal import is_assignable_to

def _(t: Bar, u: Foo | Intersection[Bar, Any], v: Intersection[Bar, Any], w: Literal["bar"]):
    reveal_type(u)  # revealed: Foo | (Bar & Any)
    reveal_type(v)  # revealed: Bar & Any

    if "bar" not in t:
        reveal_type(t)  # revealed: Never
    else:
        reveal_type(t)  # revealed: Bar

    if "bar" not in u:
        reveal_type(u)  # revealed: Foo
    else:
        # TODO: This should simplify to `Foo | (Bar & Any)`, since `Foo` is a
        # subtype of the synthesized protocol.
        reveal_type(u)  # revealed: (Foo & <TypedDict with items 'bar'>) | (Bar & Any)

    if "bar" not in v:
        reveal_type(v)  # revealed: Never
    else:
        reveal_type(v)  # revealed: Bar & Any

    if w not in u:
        reveal_type(u)  # revealed: Foo
    else:
        reveal_type(u)  # revealed: (Foo & <TypedDict with items 'bar'>) | (Bar & Any)

    if "bar" not in (u2 := u):
        reveal_type(u2)  # revealed: Foo
    else:
        reveal_type(u2)  # revealed: (Foo & <TypedDict with items 'bar'>) | (Bar & Any)
```

With `closed=True`, the narrowing that we couldn't do above becomes possible, because a [closed]
TypedDict is guaranteed not to have extra keys:

```py
from typing_extensions import Literal, TypedDict

class ClosedFoo(TypedDict, closed=True):
    foo: int

class ClosedBar(TypedDict, closed=True):
    bar: int

def _(u: ClosedFoo | ClosedBar, v: Literal["foo"]):
    if "foo" in u:
        reveal_type(u)  # revealed: ClosedFoo
    else:
        reveal_type(u)  # revealed: ClosedBar

    if v in u:
        reveal_type(u)  # revealed: ClosedFoo
    else:
        reveal_type(u)  # revealed: ClosedBar
```

Similarly, for `not in`, we can now also narrow in the negative case:

```py
from typing_extensions import Literal, Any
from ty_extensions import Intersection

def _(
    t: ClosedBar,
    u: ClosedFoo | Intersection[ClosedBar, Any],
    v: Intersection[ClosedBar, Any],
    w: Literal["bar"],
):
    if "bar" not in u:
        reveal_type(u)  # revealed: ClosedFoo
    else:
        reveal_type(u)  # revealed: ClosedBar & Any

    if "bar" not in v:
        reveal_type(v)  # revealed: Never
    else:
        reveal_type(v)  # revealed: ClosedBar & Any

    if w not in u:
        reveal_type(u)  # revealed: ClosedFoo
    else:
        reveal_type(u)  # revealed: ClosedBar & Any
```

## Narrowing tagged unions of `TypedDict`s with `match` statements

Just like with `if` statements, we can narrow tagged unions of `TypedDict`s in `match` statements:

```toml
[environment]
python-version = "3.10"
```

```py
from typing import TypedDict, Literal

class Foo(TypedDict):
    tag: Literal["foo"]

class Bar(TypedDict):
    tag: Literal[42]

class Baz(TypedDict):
    tag: Literal[b"baz"]

class Bing(TypedDict):
    tag: Literal["bing"]

def match_statements(u: Foo | Bar | Baz | Bing):
    match u["tag"]:
        case "foo":
            reveal_type(u)  # revealed: Foo
        case 42:
            reveal_type(u)  # revealed: Bar
        case b"baz":
            reveal_type(u)  # revealed: Baz
        case _:
            reveal_type(u)  # revealed: Bing
```

A tag can contain multiple literal values. A literal pattern selects the matching dictionary;
failing one of its tags leaves the other tag possible in later cases:

```py
class MultiTag(TypedDict):
    tag: Literal["bar", "baz"]

def match_multiple_tags(u: Foo | MultiTag | Bar):
    match u["tag"]:
        case "foo":
            reveal_type(u)  # revealed: Foo
        case "bar":
            reveal_type(u)  # revealed: MultiTag
        case _:
            reveal_type(u)  # revealed: MultiTag | Bar
```

Enum literal tags are also supported in match statements:

```py
from enum import Enum

class Tag(Enum):
    A = 1
    B = 2
    C = 3

class WithEnumTagA(TypedDict):
    tag: Literal[Tag.A]

class WithEnumTagB(TypedDict):
    tag: Literal[Tag.B]

class WithEnumTagC(TypedDict):
    tag: Literal[Tag.C]

def match_enum_tags(u: WithEnumTagA | WithEnumTagB | WithEnumTagC):
    match u["tag"]:
        case Tag.A:
            reveal_type(u)  # revealed: WithEnumTagA
        case Tag.B:
            reveal_type(u)  # revealed: WithEnumTagB
        case _:
            reveal_type(u)  # revealed: WithEnumTagC
```

An integer pattern can match an `IntEnum` tag because matching uses runtime equality:

```py
from enum import IntEnum

class Number(IntEnum):
    ONE = 1
    TWO = 2

class EnumTag(TypedDict):
    tag: Literal[Number.ONE]

class IntegerTag(TypedDict):
    tag: Literal[1]

def match_enum_and_integer_tags(u: EnumTag | IntegerTag | Foo):
    match u["tag"]:
        case 1:
            reveal_type(u)  # revealed: EnumTag | IntegerTag
        case _:
            reveal_type(u)  # revealed: Foo
```

Conversely, an enum member used as a value pattern can match an integer tag:

```py
def match_integer_tags_with_enum(u: EnumTag | IntegerTag | Foo):
    match u["tag"]:
        case Number.ONE:
            reveal_type(u)  # revealed: EnumTag | IntegerTag
        case _:
            reveal_type(u)  # revealed: Foo
```

We can also narrow a single `TypedDict` type to `Never`:

```py
def match_single(u: Foo):
    match u["tag"]:
        case "foo":
            reveal_type(u)  # revealed: Foo
        case _:
            reveal_type(u)  # revealed: Never
```

A non-literal tag can match the pattern or fail to match it, so its dictionary remains possible in
both branches. Other dictionaries can still be excluded based on their literal tags:

```py
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to

class NonLiteralTD(TypedDict):
    tag: int

def match_non_literal(u: Foo | Bing | NonLiteralTD):
    match u["tag"]:
        case "foo":
            reveal_type(u)  # revealed: Foo | NonLiteralTD
        case _:
            reveal_type(u)  # revealed: Bing | NonLiteralTD
```

A broad value pattern can match either tag, so another alternative in the same OR pattern does not
rule out either dictionary:

```py
class Config:
    MODE: str = "default"

class Foo(TypedDict):
    tag: Literal["foo"]
    data: int

class Bar(TypedDict):
    tag: Literal["bar"]
    data: str

def test_or_pattern_with_non_literal(u: Foo | Bar):
    match u["tag"]:
        case Config.MODE | "foo":
            # Config.mode has type `str` (not a literal), which could match
            # any string value at runtime. We cannot narrow based on "foo" alone
            # because the actual match might have been against Config.mode.
            reveal_type(u)  # revealed: Foo | Bar
        case "bar":
            # Since the previous case could match any string, this case can
            # still narrow to `Bar` when tag equals "bar".
            reveal_type(u)  # revealed: Bar
```

We can still narrow `Literal` tags even when non-`TypedDict` types are present in the union:

```py
from typing import Any

def match_with_dict(u: Foo | Bar | dict[Any, Any]):
    match u["tag"]:
        case "foo":
            # TODO: `dict & ~<TypedDict ...>` should simplify to `dict` here, but that's currently a
            # false negative in `is_disjoint_impl`.
            reveal_type(u)  # revealed: Foo | (dict[Any, Any] & ~<TypedDict with items 'tag'>)
```

Loop variables over literal collections preserve literal key types for `TypedDict` subscripting:

```py
class EDict(TypedDict):
    path: str

def equality_key(example: EDict):
    for key in ["path"]:
        if key == "path":
            reveal_type(key)  # revealed: Literal["path"]
            reveal_type(example[key])  # revealed: str

def match_key(example: EDict):
    for key in ["path"]:
        match key:
            case "path":
                reveal_type(key)  # revealed: Literal["path"]
                reveal_type(example[key])  # revealed: str

def comprehension_key(example: EDict):
    values = [example[key] for key in ["path"]]
    reveal_type(values)  # revealed: list[str]
```

## Narrowing tagged unions of `TypedDict`s from PEP 695 type aliases

PEP 695 type aliases are transparently resolved when narrowing tagged unions:

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypedDict, Literal

class Foo(TypedDict):
    tag: Literal["foo"]

class Bar(TypedDict):
    tag: Literal["bar"]

type Thing = Foo | Bar

def test_if(x: Thing):
    if x["tag"] == "foo":
        reveal_type(x)  # revealed: Foo
    else:
        reveal_type(x)  # revealed: Bar
```

PEP 695 type aliases also work in `match` statements:

```py
def test_match(x: Thing):
    match x["tag"]:
        case "foo":
            reveal_type(x)  # revealed: Foo
        case "bar":
            reveal_type(x)  # revealed: Bar
```

PEP 695 type aliases also work with `in`/`not in` narrowing:

```py
class Baz(TypedDict):
    baz: int

type ThingWithBaz = Foo | Baz

def test_in(x: ThingWithBaz):
    if "baz" not in x:
        reveal_type(x)  # revealed: Foo
    else:
        reveal_type(x)  # revealed: (Foo & <TypedDict with items 'baz'>) | Baz
```

Nested PEP 695 type aliases (an alias referring to another alias) also work:

```py
type Inner = Foo | Bar
type Outer = Inner

def test_nested_if(x: Outer):
    if x["tag"] == "foo":
        reveal_type(x)  # revealed: Foo
    else:
        reveal_type(x)  # revealed: Bar

def test_nested_match(x: Outer):
    match x["tag"]:
        case "foo":
            reveal_type(x)  # revealed: Foo
        case "bar":
            reveal_type(x)  # revealed: Bar

type InnerWithBaz = Foo | Baz
type OuterWithBaz = InnerWithBaz

def test_nested_in(x: OuterWithBaz):
    if "baz" not in x:
        reveal_type(x)  # revealed: Foo
    else:
        reveal_type(x)  # revealed: (Foo & <TypedDict with items 'baz'>) | Baz
```

## Only annotated declarations are allowed in the class body

`TypedDict` class bodies are very restricted in what kinds of statements they can contain. Besides
annotated items, the only allowed statements are docstrings and `pass`. Annotated items are are also
not allowed to have a value.

```py
from typing import TypedDict

class Foo(TypedDict):
    """docstring"""

    annotated_item: int
    """attribute docstring"""

    pass

    # As a non-standard but common extension, we interpret `...` as equivalent to `pass`.
    ...

class Bar(TypedDict):
    a: int
    # snapshot: invalid-typed-dict-statement
    42
    # snapshot: invalid-typed-dict-statement
    b: str = "hello"
    # snapshot: invalid-typed-dict-statement
    def bar(self): ...
```

```snapshot
error[invalid-typed-dict-statement]: invalid statement in TypedDict class body
  --> src/mdtest_snippet.py:17:5
   |
17 |     42
   |     ^^
info: Only annotated declarations (`<name>: <type>`) are allowed.

error[invalid-typed-dict-statement]: TypedDict item cannot have a value
  --> src/mdtest_snippet.py:19:14
   |
19 |     b: str = "hello"
   |              ^^^^^^^

error[invalid-typed-dict-statement]: TypedDict class cannot have methods
  --> src/mdtest_snippet.py:21:5
   |
21 |     def bar(self): ...
   |     ^^^^^^^^^^^^^^^^^^
```

These rules are also enforced for `TypedDict` classes that don't directly inherit from `TypedDict`:

```py
class Baz(Bar):
    # snapshot: invalid-typed-dict-statement
    def baz(self):
        pass
```

```snapshot
error[invalid-typed-dict-statement]: TypedDict class cannot have methods
  --> src/mdtest_snippet.py:24:5
   |
24 | /     def baz(self):
25 | |         pass
   | |____________^
```

## Conditional fields in class body

Conditional branches in a `TypedDict` body can declare fields. Static reachability determines
whether those fields are part of the schema.

### Python 3.12 or later

```toml
[environment]
python-version = "3.12"
```

```py
import sys
from typing import TypedDict

class ConditionalField(TypedDict):
    x: int
    if sys.version_info >= (3, 12):
        y: str

ConditionalField(x=1, y="hello")
```

### Python before 3.12

```toml
[environment]
python-version = "3.11"
```

```py
import sys
from typing import TypedDict

class ConditionalField(TypedDict):
    x: int
    if sys.version_info >= (3, 12):
        y: str

# error: [unknown-typed-dict-constructor-key] "Unknown key "y" for TypedDict `ConditionalField`"
ConditionalField(x=1, y="hello")
```

## `TypedDict` with `@dataclass` decorator

Applying `@dataclass` to a `TypedDict` class is conceptually incoherent: `TypedDict` defines
abstract structural types where "instantiating" always gives you a plain `dict` at runtime, whereas
`@dataclass` is a tool for customising the creation of new nominal types. An exception may be raised
when instantiating the class at runtime:

```py
from dataclasses import dataclass
from typing import TypedDict

@dataclass
# error: [invalid-dataclass] "`TypedDict` class `Foo` cannot be decorated with `@dataclass`"
class Foo(TypedDict):
    x: int
    y: str
```

The same error occurs with `dataclasses.dataclass` used with parentheses:

```py
from dataclasses import dataclass
from typing import TypedDict

@dataclass()
# error: [invalid-dataclass]
class Bar(TypedDict):
    x: int
```

It also applies when using `frozen=True` or other dataclass parameters:

```py
from dataclasses import dataclass
from typing import TypedDict

@dataclass(frozen=True)
# error: [invalid-dataclass]
class Baz(TypedDict):
    x: int
```

Classes that inherit from a `TypedDict` subclass (indirectly inheriting from `TypedDict`) are also
TypedDict classes and cannot be decorated with `@dataclass`:

```py
from dataclasses import dataclass
from typing import TypedDict

class Base(TypedDict):
    x: int

@dataclass
# error: [invalid-dataclass]
class Child(Base):
    y: str
```

The functional `TypedDict` syntax also triggers this error:

```py
from dataclasses import dataclass
from typing import TypedDict

@dataclass
# error: [invalid-dataclass]
class Foo(TypedDict("Foo", {"x": int, "y": str})):
    pass
```

Other class decorators can replace the public TypedDict binding:

```py
from typing import TypedDict

class ReplacesClass:
    def __init__(self, cls: type[object]) -> None: ...

@ReplacesClass
class Decorated(TypedDict):
    name: str

reveal_type(Decorated)  # revealed: ReplacesClass
```

## Class header validation

```toml
[environment]
python-version = "3.15"
```

A `TypedDict` may not inherit from a non-`TypedDict`:

```py
from typing import TypedDict

class Foo(TypedDict, int): ...  # snapshot: invalid-typed-dict-header

# This even fails at runtime!
class Foo2(TypedDict, object): ...  # snapshot: invalid-typed-dict-header
```

```snapshot
error[invalid-typed-dict-header]: TypedDict class `Foo` can only inherit from TypedDict classes
   --> src/mdtest_snippet.py:3:22
    |
  3 | class Foo(TypedDict, int): ...  # snapshot: invalid-typed-dict-header
    |                      ^^^ `int` is not a `TypedDict` class
    |
   ::: stdlib/builtins.pyi:378:7
    |
378 | class int:
    |       --- `int` defined here

error[invalid-typed-dict-header]: TypedDict class `Foo2` can only inherit from TypedDict classes
   --> src/mdtest_snippet.py:6:23
    |
  6 | class Foo2(TypedDict, object): ...  # snapshot: invalid-typed-dict-header
    |                       ^^^^^^ `object` is not a `TypedDict` class
    |
   ::: stdlib/builtins.pyi:127:7
    |
127 | class object:
    |       ------ `object` defined here
```

It is invalid to pass non-`bool`s to the `total` and `closed` keyword arguments:

```py
class Bar(TypedDict, total=42): ...  # snapshot: invalid-argument-type
class Baz(TypedDict, closed=None): ...  # snapshot: invalid-argument-type
```

```snapshot
error[invalid-argument-type]: Invalid argument to parameter `total` in `TypedDict` definition
 --> src/mdtest_snippet.py:7:22
  |
7 | class Bar(TypedDict, total=42): ...  # snapshot: invalid-argument-type
  |                      ^^^^^^^^ Expected either `True` or `False`, got object of type `Literal[42]`

error[invalid-argument-type]: Invalid argument to parameter `closed` in `TypedDict` definition
 --> src/mdtest_snippet.py:8:22
  |
8 | class Baz(TypedDict, closed=None): ...  # snapshot: invalid-argument-type
  |                      ^^^^^^^^^^^ Expected either `True` or `False`, got object of type `None`
```

And it's also invalid to pass an object of type `bool` -- according to the spec:

> The value must be exactly `True` or `False`; other expressions are not allowed.

```py
def f(is_total: bool):
    class VeryDynamic(TypedDict, total=is_total): ...  # snapshot: invalid-argument-type
```

```snapshot
error[invalid-argument-type]: Invalid argument to parameter `total` in `TypedDict` definition
  --> src/mdtest_snippet.py:10:34
   |
10 |     class VeryDynamic(TypedDict, total=is_total): ...  # snapshot: invalid-argument-type
   |                                  ^^^^^^^^^^^^^^ Expected either `True` or `False`, got object of type `bool`
```

Unknown keyword arguments are detected:

```py
class Bazzzz(TypedDict, weird=56): ...  # snapshot: unknown-argument
```

```snapshot
error[unknown-argument]: Unknown keyword argument `weird` in `TypedDict` definition
  --> src/mdtest_snippet.py:11:25
   |
11 | class Bazzzz(TypedDict, weird=56): ...  # snapshot: unknown-argument
   |                         ^^^^^^^^
```

Specifying a custom metaclass is not permitted:

```py
from abc import ABCMeta

class Spam(TypedDict, metaclass=ABCMeta): ...  # snapshot: invalid-typed-dict-header

# This one works at runtime, but the metaclass is still `typing._TypedDictMeta`,
# so there doesn't seem to be any reason why you'd want to do this
class Ham(TypedDict, metaclass=type): ...  # snapshot: invalid-typed-dict-header
```

```snapshot
error[invalid-typed-dict-header]: Custom metaclasses are not supported in `TypedDict` definitions
  --> src/mdtest_snippet.py:14:23
   |
14 | class Spam(TypedDict, metaclass=ABCMeta): ...  # snapshot: invalid-typed-dict-header
   |                       ^^^^^^^^^^^^^^^^^

error[invalid-typed-dict-header]: Custom metaclasses are not supported in `TypedDict` definitions
  --> src/mdtest_snippet.py:18:22
   |
18 | class Ham(TypedDict, metaclass=type): ...  # snapshot: invalid-typed-dict-header
   |                      ^^^^^^^^^^^^^^
```

And variadic keywords are also banned:

```py
def f(kwargs: dict[str, object]):
    class Eggs(TypedDict, **kwargs): ...  # snapshot: invalid-typed-dict-header
```

```snapshot
error[invalid-typed-dict-header]: Keyword-variadic arguments are not supported in `TypedDict` definitions
  --> src/mdtest_snippet.py:20:27
   |
20 |     class Eggs(TypedDict, **kwargs): ...  # snapshot: invalid-typed-dict-header
   |                           ^^^^^^^^
```

Literal-valued expressions are not literal arguments:

```py
class Qux(TypedDict, total=1 == 1): ...  # snapshot: invalid-argument-type
class Quux(TypedDict, closed=1 == 1): ...  # snapshot: invalid-argument-type
```

```snapshot
error[invalid-argument-type]: Invalid argument to parameter `total` in `TypedDict` definition
  --> src/mdtest_snippet.py:21:22
   |
21 | class Qux(TypedDict, total=1 == 1): ...  # snapshot: invalid-argument-type
   |                      ^^^^^^^^^^^^ Expected either `True` or `False`, got object of type `Literal[True]`

error[invalid-argument-type]: Invalid argument to parameter `closed` in `TypedDict` definition
  --> src/mdtest_snippet.py:22:23
   |
22 | class Quux(TypedDict, closed=1 == 1): ...  # snapshot: invalid-argument-type
   |                       ^^^^^^^^^^^^^ Expected either `True` or `False`, got object of type `Literal[True]`
```

## PEP 728 (`closed` and `extra_items`)

### Python-version support for `closed` and `extra_items`

The PEP 728 keyword arguments are only available on the standard-library `TypedDict` starting in
Python 3.15. On older Python versions, they can be used with `typing_extensions.TypedDict` or in
stub files.

```toml
[environment]
python-version = "3.14"
```

`runtime.py`:

```py
from typing import TypedDict
from typing_extensions import TypedDict as ExtensionsTypedDict

# error: [unknown-argument] "The `closed` parameter of `typing.TypedDict` was added in Python 3.15"
class Closed(TypedDict, closed=True): ...

# error: [unknown-argument] "The `closed` parameter of `typing.TypedDict` was added in Python 3.15"
class Open(TypedDict, closed=False): ...

# error: [unknown-argument] "The `extra_items` parameter of `typing.TypedDict` was added in Python 3.15"
class Extra(TypedDict, extra_items=int): ...

# error: [unknown-argument] "The `closed` parameter of `typing.TypedDict` was added in Python 3.15"
FunctionalClosed = TypedDict("FunctionalClosed", {}, closed=True)

# error: [unknown-argument] "The `extra_items` parameter of `typing.TypedDict` was added in Python 3.15"
FunctionalExtra = TypedDict("FunctionalExtra", {}, extra_items=int)

class ExtensionsClosed(ExtensionsTypedDict, closed=True): ...
class ExtensionsExtra(ExtensionsTypedDict, extra_items=int): ...

FunctionalExtensionsClosed = ExtensionsTypedDict("FunctionalExtensionsClosed", {}, closed=True)
FunctionalExtensionsExtra = ExtensionsTypedDict("FunctionalExtensionsExtra", {}, extra_items=int)
```

`stub.pyi`:

```pyi
from typing import TypedDict

class StubClosed(TypedDict, closed=True): ...
class StubExtra(TypedDict, extra_items=int): ...

FunctionalStubClosed = TypedDict("FunctionalStubClosed", {}, closed=True)
FunctionalStubExtra = TypedDict("FunctionalStubExtra", {}, extra_items=int)
```

### Python 3.15 support for `closed` and `extra_items`

```toml
[environment]
python-version = "3.15"
```

```py
from typing import TypedDict

class Closed(TypedDict, closed=True): ...
class Extra(TypedDict, extra_items=int): ...

FunctionalClosed = TypedDict("FunctionalClosed", {}, closed=True)
FunctionalExtra = TypedDict("FunctionalExtra", {}, extra_items=int)
```

### Iterating keys, values and items of a `closed=True` `TypedDict`

Iterating over the keys produces a `Literal` type; iterating the values produces a union of all the
value types.

```py
from typing_extensions import Never, NotRequired, TypedDict

class Closed(TypedDict, closed=True):
    name: str
    age: int
    absent: NotRequired[Never]

def _(closed: Closed) -> None:
    reveal_type(closed.keys())  # revealed: dict_keys[Literal["age", "name"], int | str]

    reveal_type(closed.values())  # revealed: dict_values[Literal["age", "name"], int | str]

    reveal_type(closed.items())  # revealed: dict_items[Literal["age", "name"], int | str]

    # iterating over the keys gives `Literal` types
    for key in closed:
        reveal_type(key)  # revealed: Literal["age", "name"]

    for key in closed.keys():
        reveal_type(key)  # revealed: Literal["age", "name"]

    for value in closed.values():
        reveal_type(value)  # revealed: int | str

    for item in closed.items():
        # TODO: should be `tuple[Literal["name"], str] | tuple[Literal["age"], int]`
        reveal_type(item)  # revealed: tuple[Literal["age", "name"], int | str]
```

### Iterating keys, values and items of an extra-items TypedDict

For an extra-items `TypedDict`, iterating over the keys only gives you a `str`, because there may be
arbitrary additional keys in the mapping. Iterating over the values gives you a union of all known
value types and the `extra_items` type.

```py
from typing_extensions import TypedDict

class Extra(TypedDict, extra_items=int):
    name: str

def _(extra: Extra) -> None:
    reveal_type(extra.keys())  # revealed: dict_keys[str, str | int]

    reveal_type(extra.values())  # revealed: dict_values[str, str | int]

    reveal_type(extra.items())  # revealed: dict_items[str, str | int]

    # iterating over the keys gives `str` types
    for key in extra:
        reveal_type(key)  # revealed: str

    for key in extra.keys():
        reveal_type(key)  # revealed: str

    for value in extra.values():
        reveal_type(value)  # revealed: str | int

    for item in extra.items():
        reveal_type(item)  # revealed: tuple[str, str | int]
```

### A closed `TypedDict` is equivalent to `extra_items=Never`

```toml
[environment]
python-version = "3.12"
```

```py
from typing_extensions import TypedDict, Never
from ty_extensions import static_assert
from ty_extensions._internal import is_equivalent_to, is_subtype_of

class Extra(TypedDict, extra_items=Never):
    x: int

class Closed(TypedDict, closed=True):
    x: int

type Bottom = Never

class AliasedExtra(TypedDict, extra_items=Bottom):
    x: int

static_assert(is_equivalent_to(Extra, Closed))
static_assert(is_subtype_of(Extra, Closed))
static_assert(is_subtype_of(Closed, Extra))
static_assert(is_equivalent_to(AliasedExtra, Closed))
```

This also applies to `get`: an undeclared key returns only `None` or the supplied default, whether
`extra_items` is `Never` or an alias of `Never`:

```py
def _(extra: Extra, aliased: AliasedExtra) -> None:
    reveal_type(extra.get("missing"))  # revealed: None
    reveal_type(aliased.get("missing", False))  # revealed: Literal[False]
```

### Empty closed TypedDict truthiness

An empty `closed=True` TypedDict cannot contain any keys, so it is always empty and always falsy.
The same is true if all of its fields are `NotRequired[Never]`.

```py
from typing_extensions import Never, NotRequired, TypedDict

class Empty(TypedDict, closed=True): ...
class EmptyByNever(TypedDict, extra_items=Never): ...

class OptionalClosed(TypedDict, closed=True):
    value: NotRequired[int]

class ImpossibleOptionalClosed(TypedDict, closed=True):
    value: NotRequired[Never]

class EmptyOpen(TypedDict): ...

def _(
    empty: Empty,
    empty_by_never: EmptyByNever,
    optional_closed: OptionalClosed,
    impossible_optional_closed: ImpossibleOptionalClosed,
    empty_open: EmptyOpen,
) -> None:
    reveal_type(bool(empty))  # revealed: Literal[False]
    reveal_type(bool(empty_by_never))  # revealed: Literal[False]
    reveal_type(bool(optional_closed))  # revealed: bool
    reveal_type(bool(impossible_optional_closed))  # revealed: Literal[False]
    reveal_type(bool(empty_open))  # revealed: bool
```

### Closed TypedDict is structurally final but not nominally final

A [closed] TypedDict can be subclassed. However, subclasses cannot add new keys, so any subclasses
are equivalent in terms of the type they define. `closed=True` TypedDicts can therefore be thought
of as "structurally final" even if they are not nominally final.

```py
from typing_extensions import TypedDict
from ty_extensions import static_assert
from ty_extensions._internal import is_equivalent_to

class Closed(TypedDict, closed=True):
    name: str

# OK: no new keys
class ClosedChild(Closed): ...

static_assert(is_equivalent_to(ClosedChild, Closed))

# error: [invalid-typed-dict-header] "Cannot add item `age` to closed TypedDict base `Closed`"
class BadChild(Closed):
    age: int
```

### Indexing into extra-items TypedDict with `str` key is allowed and returns extra-items type

For an open (non-closed, non-extra-items) TypedDict, indexing with a non-literal `str` is an error.
But for extra-items TypedDicts, the value type is known for arbitrary string keys.

```py
from typing_extensions import TypedDict

class Extra(TypedDict, extra_items=int):
    name: str

def _(extra: Extra, key: str) -> None:
    reveal_type(extra["name"])  # revealed: str
    reveal_type(extra["anything"])  # revealed: int
    reveal_type(extra[key])  # revealed: str | int
```

For closed TypedDicts, indexing into the dictionary with a non-literal `str` is an error, just like
with an open TypedDict. Nonetheless, unlike with an open TypedDict, the revealed type can safely be
inferred as the union of all the value types:

```py
class Closed(TypedDict, closed=True):
    name: str
    age: int

def _(td: Closed, key: str) -> None:
    # error: [non-literal-typed-dict-key]
    reveal_type(td[key])  # revealed: int | str
```

### Subclass of extra-items TypedDict has the same extra-items type as its base

```py
from typing_extensions import TypedDict, NotRequired

class Base(TypedDict, extra_items=int):
    name: str

class Child(Base):
    age: NotRequired[int]

# Child inherits extra_items=int from Base
def _(child: Child) -> None:
    reveal_type(child["name"])  # revealed: str
    reveal_type(child["age"])  # revealed: int
    reveal_type(child["other"])  # revealed: int
```

Generic extra-items types are specialized and inherited:

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class GenericExtra(TypedDict, Generic[T], extra_items=T):
    value: T

class IntExtra(GenericExtra[int]): ...

def _(generic: GenericExtra[int], inherited: IntExtra) -> None:
    reveal_type(generic["other"])  # revealed: int
    generic["other"] = 1
    generic["other"] = "not an int"  # error: [invalid-assignment]

    reveal_type(inherited["other"])  # revealed: int
```

PEP 695 type parameters are also supported:

```toml
[environment]
python-version = "3.12"
```

```py
from typing_extensions import ReadOnly, TypedDict
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of

class NativeGenericExtra[T](TypedDict, extra_items=T): ...
class NativeReadOnlyExtra[T](TypedDict, extra_items=ReadOnly[T]): ...

def _(extra: NativeGenericExtra[int], read_only: NativeReadOnlyExtra[int]) -> None:
    reveal_type(extra["other"])  # revealed: int
    read_only["other"] = 1  # error: [invalid-assignment]

static_assert(not is_subtype_of(NativeGenericExtra[int], NativeGenericExtra[object]))
static_assert(not is_subtype_of(NativeGenericExtra[object], NativeGenericExtra[int]))
static_assert(is_subtype_of(NativeReadOnlyExtra[int], NativeReadOnlyExtra[object]))
static_assert(not is_subtype_of(NativeReadOnlyExtra[object], NativeReadOnlyExtra[int]))
```

### `closed=False` TypedDict cannot inherit from an `extra_items` TypedDict

Explicitly setting `closed=False` on a subclass of an `extra_items` TypedDict (or a `closed=True`
TypedDict) is an error:

```py
from typing_extensions import TypedDict

class ExtraBase(TypedDict, extra_items=int):
    name: str

# error: [invalid-typed-dict-header]
class BadChild1(ExtraBase, closed=False): ...

class ClosedBase(TypedDict, closed=True):
    name: str

# error: [invalid-typed-dict-header]
class BadChild2(ClosedBase, closed=False): ...
```

But `closed=False` on a subclass of an open TypedDict is fine (it's the default):

```py
class OpenBase(TypedDict, closed=False):
    name: str

class OkChild(OpenBase):
    age: int

class ExplicitOkChild(OpenBase, closed=False):
    age: int
```

and `closed=True` on a subclass of an open TypedDict is also fine:

```py
class ClosedChild(OpenBase, closed=True): ...
class ClosedChild2(ExplicitOkChild, closed=True): ...
```

### Extra-items TypedDict can be initialized with additional keys (via literal or constructor), but values must be of the correct type

```py
from typing_extensions import TypedDict

class Movie(TypedDict, extra_items=bool):
    name: str

a: Movie = {"name": "Blade Runner", "novel_adaptation": True}
Movie(name="Blade Runner", novel_adaptation=True)

# error: [invalid-argument-type]
b: Movie = {"name": "Blade Runner", "year": 1982}

# error: [invalid-argument-type]
Movie(name="Blade Runner", year=1982)

# Closed TypedDicts reject extra keys entirely
class ClosedMovie(TypedDict, closed=True):
    name: str

# error: [unknown-typed-dict-constructor-key] "Unknown key "year" for TypedDict `ClosedMovie`"
c: ClosedMovie = {"name": "Blade Runner", "year": 1982}

# error: [unknown-typed-dict-constructor-key]
ClosedMovie(name="Blade Runner", year=1982)
```

TypedDicts reject non-string keys regardless of their openness:

```py
from typing_extensions import TypedDict

class ExtraOnly(TypedDict, extra_items=int): ...
class ClosedEmpty(TypedDict, closed=True): ...

class OpenSource(TypedDict):
    name: str

# error: [unknown-typed-dict-constructor-key] "TypedDict `ExtraOnly` requires string keys, got key of type `Literal[1]`"
extra: ExtraOnly = {1: 1}

# error: [unknown-typed-dict-constructor-key] "TypedDict `ClosedEmpty` requires string keys, got key of type `Literal[1]`"
closed: ClosedEmpty = {1: 1}

# error: [unknown-typed-dict-constructor-key] "TypedDict `ExtraOnly` requires string keys, got key of type `Literal[1]`"
ExtraOnly({1: 1})

# error: [unknown-typed-dict-constructor-key] "TypedDict `ClosedEmpty` requires string keys, got key of type `Literal[1]`"
ClosedEmpty({1: 1})

# error: [unknown-typed-dict-constructor-key] "TypedDict `OpenSource` requires string keys, got key of type `Literal[1]`"
open_source: OpenSource = {"name": "x", 1: 1}

# error: [unknown-typed-dict-constructor-key] "TypedDict `OpenSource` requires string keys, got key of type `Literal[1]`"
OpenSource({"name": "x", 1: 1})

def _(int_keys: dict[int, int]) -> None:
    merged: OpenSource = {"name": "x", **int_keys}  # error: [invalid-argument-type]
    OpenSource({"name": "x", **int_keys})  # error: [invalid-argument-type]
```

The functional syntax also supports `extra_items`:

```py
MovieFunctional = TypedDict("MovieFunctional", {"name": str}, extra_items=bool)
FunctionalIntDict = TypedDict(
    "FunctionalIntDict",
    {"count": int},
    total=False,
    extra_items=int,
)
NonIdentifierFunctional = TypedDict(
    "NonIdentifierFunctional",
    {"x-y": str},
    extra_items=int,
)

d: MovieFunctional = {"name": "Blade Runner", "novel_adaptation": True}
functional_int_dict: FunctionalIntDict = {}
reveal_type(functional_int_dict.copy())  # revealed: FunctionalIntDict
NonIdentifierFunctional(**{"x-y": "ok", "other": 1})

# error: [invalid-argument-type]
e: MovieFunctional = {"name": "Blade Runner", "year": 1982}

# error: [invalid-argument-type]
NonIdentifierFunctional(**{"x-y": 1})
```

### `extra_items` parameter must be a valid annotation expression; the only legal type qualifier is `ReadOnly`

`Required` and `NotRequired` are not valid qualifiers for `extra_items`, since extra items are
always implicitly non-required.

```py
from typing_extensions import TypedDict, ReadOnly, Required, NotRequired, ClassVar, Final
from dataclasses import InitVar

# OK
class A(TypedDict, extra_items=int):
    name: str

# OK: ReadOnly is allowed
class B(TypedDict, extra_items=ReadOnly[int]):
    name: str

# error: [invalid-type-form] "Type qualifier `typing.Required` is not valid in a TypedDict `extra_items` argument"
class C(TypedDict, extra_items=Required[int]):
    name: str

# error: [invalid-type-form] "Type qualifier `typing.NotRequired` is not valid in a TypedDict `extra_items` argument"
class D(TypedDict, extra_items=NotRequired[int]):
    name: str

# error: [invalid-type-form] "Type qualifier `typing.ClassVar` is not valid in a TypedDict `extra_items` argument"
class D(TypedDict, extra_items=ClassVar[int]):
    name: str

# error: [invalid-type-form] "Type qualifier `typing.Final` is not valid in a TypedDict `extra_items` argument"
class D(TypedDict, extra_items=Final[int]):
    name: str

# error: [invalid-type-form] "Type qualifier `dataclasses.InitVar` is not valid in a TypedDict `extra_items` argument"
class D(TypedDict, extra_items=InitVar[int]):
    name: str
```

It is an error to specify both `closed` and `extra_items`:

```py
# error: [invalid-typed-dict-header]
class E(TypedDict, closed=True, extra_items=int):
    name: str
```

The same restriction applies to functional TypedDicts:

```py
# error: [invalid-argument-type]
FunctionalE = TypedDict("FunctionalE", {"name": str}, closed=True, extra_items=int)
```

### Forward references in `extra_items`

Stringified forward references are understood:

`a.py`:

```py
from typing_extensions import TypedDict

class F(TypedDict, extra_items="F | None"): ...
```

While invalid syntax in forward annotations is rejected:

`b.py`:

```py
from typing_extensions import TypedDict

# error: [invalid-syntax-in-forward-annotation]
class G(TypedDict, extra_items="not a type expression"): ...
```

In non-stub files, forward references in `extra_items` must be stringified:

`c.py`:

```py
from typing_extensions import TypedDict

# error: [unresolved-reference] "Name `H` used when not defined"
class H(TypedDict, extra_items=H | None): ...
```

but stringification is unnecessary in stubs:

`stub.pyi`:

```pyi
from typing import TypedDict

class I(TypedDict, extra_items=I | None): ...
```

The `extra_items` keyword is not parsed as an annotation expression for non-TypedDict classes:

`d.py`:

```py
class TypedDict:  # not typing.TypedDict!
    def __init_subclass__(cls, extra_items: int): ...

class Foo(TypedDict, extra_items=42): ...  # fine
class Bar(TypedDict, extra_items=int): ...  # error: [invalid-argument-type]
```

### Writing to an undeclared literal key of an `extra_items` TypedDict is allowed, if the type is assignable

```py
from typing_extensions import TypedDict

class Extra(TypedDict, extra_items=int):
    name: str

def _(extra: Extra) -> None:
    extra["year"] = 1982
    extra["name"] = "Alien"  # OK: str is assignable to str

    extra["year"] = "not an int"  # error: [invalid-assignment]
```

### If `extra_items` is `ReadOnly`, you can't write to an undeclared literal string key

```py
from typing_extensions import TypedDict, ReadOnly

class ReadOnlyExtra(TypedDict, extra_items=ReadOnly[int]):
    name: str

def _(read_only_extra: ReadOnlyExtra) -> None:
    read_only_extra["name"] = "Alien"  # OK: name is a declared mutable field

    # error: [invalid-assignment] "Cannot assign to key "year" on TypedDict `ReadOnlyExtra`: key is marked read-only"
    read_only_extra["year"] = 1982
```

### Writing to a `str` key on an `extra_items` TypedDict is only allowed if the type is assignable to all TypedDict items

```py
from typing_extensions import TypedDict

class Super: ...
class Sub(Super): ...

class Extra1(TypedDict, extra_items=Sub):
    field: Super

class Extra2(TypedDict, extra_items=Super):
    field: Sub

def _(extra1: Extra1, extra2: Extra2, key: str) -> None:
    # `Super` is assignable to the value type of `field`, but not to `extra_items`.
    # error: [invalid-assignment] "Expected value assignable to `Sub`"
    extra1[key] = Super()

    # `Super` is assignable to `extra_items`, but not to the value type of `field`.
    # error: [invalid-assignment] "Expected value assignable to `Sub`"
    extra2[key] = Super()

    extra1[key] = Sub()
    extra2[key] = Sub()
```

### If `extra_items` is `ReadOnly`, subclasses can override the type covariantly, and/or have mutable `extra_items`

When a base has `ReadOnly` extra items, a subclass may narrow the extra-items type covariantly or
switch to mutable extra items (as long as the mutable type is assignable to the base's read-only
type).

```py
from typing_extensions import TypedDict, ReadOnly

class ReadOnlyBase(TypedDict, extra_items=ReadOnly[int | str]):
    name: str

# OK: narrow ReadOnly extra_items covariantly
class NarrowerChild(ReadOnlyBase, extra_items=ReadOnly[int]): ...

# OK: switch from read-only to mutable, with assignable type
class MutableChild(ReadOnlyBase, extra_items=int): ...

# OK: close the subclass (only allowed when base extra_items is read-only)
class ClosedChild(ReadOnlyBase, closed=True): ...

# error: [invalid-typed-dict-header] "Extra items type `list[str]` is not assignable to `int | str` from base `ReadOnlyBase`"
class BadChild(ReadOnlyBase, extra_items=list[str]): ...
```

When the base has _mutable_ extra items, the child cannot change the extra-items type:

```py
class MutableBase(TypedDict, extra_items=int):
    name: str

# error: [invalid-typed-dict-header]
class BadNarrow(MutableBase, extra_items=bool): ...

# error: [invalid-typed-dict-header]
class BadClose(MutableBase, closed=True): ...
```

### A subclass of a TypedDict with mutable `extra_items: T` may only add non-required items consistent with `T`

```py
from typing_extensions import TypedDict, NotRequired

class Base(TypedDict, extra_items=int | None):
    name: str

# OK: non-required, type consistent with int | None
class GoodChild(Base):
    year: NotRequired[int | None]

# error: [invalid-typed-dict-header]
class ChildWithBadRequiredItem(Base):
    year: int | None

# error: [invalid-typed-dict-header]
class ChildWithBadValueType(Base):
    year: NotRequired[int]
```

Recursive items are subject to the same consistency requirement. A recursive `TypedDict` is not
consistent with the base's `bool` extra items:

```py
class RecursiveBase(TypedDict, extra_items=bool): ...

# error: [invalid-typed-dict-header]
class RecursiveChild(RecursiveBase):
    child: NotRequired["RecursiveChild"]
```

### A subclass of a TypedDict with read-only `extra_items: T` may add required or non-required items assignable to `T`

```py
from typing_extensions import TypedDict, ReadOnly, NotRequired

class Base(TypedDict, extra_items=ReadOnly[int | str]):
    name: str

# OK: required key with type assignable to int | str
class WithYear(Base):
    year: int

# OK: non-required key with type assignable to int | str
class WithTag(Base):
    tag: NotRequired[str]

# error: [invalid-typed-dict-header]
class BadChild(Base):
    tags: list[str]
```

### Deleting extra items is permitted

Extra items are implicitly non-required, so deletion is allowed for unknown keys if they have
literal types. Deletion of declared required keys and keys of type `str` is still an error.

```py
from typing import Literal

from typing_extensions import TypedDict

class Extra(TypedDict, extra_items=int):
    name: str

def _(
    extra: Extra,
    key: str,
    extra_keys: Literal["year", "rating"],
    declared_key_union: Literal["year", "name"],
    mixed_type_key: Literal["year"] | int,
) -> None:
    del extra["year"]
    del extra[extra_keys]

    del extra[declared_key_union]  # error: [invalid-argument-type]
    del extra[mixed_type_key]  # error: [invalid-argument-type]

    # error: [invalid-argument-type] "Cannot delete required key "name" from TypedDict `Extra`"
    del extra["name"]

    # TODO: not the best error message...
    #
    # error: [invalid-argument-type] "Method `__delitem__` of type `(key: Never, /) -> None` cannot be called with key of type `str` on object of type `Extra`"
    del extra[key]
```

### Deleting optional items from closed TypedDicts is permitted

A closed TypedDict with only non-required, mutable items can safely support operations that may
delete any item:

```py
from typing_extensions import ReadOnly, TypedDict

class ClosedPartial(TypedDict, total=False, closed=True):
    name: str
    year: int

FunctionalClosedPartial = TypedDict(
    "FunctionalClosedPartial",
    {"name": str, "year": int},
    total=False,
    closed=True,
)

class ClosedRequired(TypedDict, closed=True):
    name: str

class ClosedReadOnly(TypedDict, total=False, closed=True):
    name: ReadOnly[str]

def _(
    partial: ClosedPartial,
    functional: FunctionalClosedPartial,
    required: ClosedRequired,
    read_only: ClosedReadOnly,
    key: str,
) -> None:
    partial.clear()
    reveal_type(partial.popitem())  # revealed: tuple[str, str | int]
    reveal_type(partial.pop(key))  # revealed: str | int
    del partial[key]

    functional.clear()
    reveal_type(functional.popitem())  # revealed: tuple[str, str | int]
    del functional[key]

    required.clear()  # error: [missing-attribute]
    read_only.clear()  # error: [missing-attribute]
```

### `get` on closed TypedDicts

A closed `TypedDict` cannot contain keys beyond those in its definition. Here, `Person` cannot
contain an `"email"` key, so `get` returns only `None` or the supplied default:

```py
from typing_extensions import TypedDict

class Person(TypedDict, closed=True):
    name: str
    age: int

def _(person: Person) -> None:
    reveal_type(person.get("email"))  # revealed: None
    reveal_type(person.get("email", False))  # revealed: Literal[False]
```

A key of type `str` could be `"name"`, `"age"`, or an absent key, so the result includes both field
types and the default:

```py
def _(person: Person, key: str) -> None:
    reveal_type(person.get(key))  # revealed: int | str | None
    reveal_type(person.get(key, b"missing"))  # revealed: int | str | Literal[b"missing"]
```

If every key in a union of string literals is absent, only the default can be returned:

```py
from typing import Literal

def _(person: Person, key: Literal["email", "phone"]) -> None:
    reveal_type(person.get(key, False))  # revealed: Literal[False]
```

### `get` on closed TypedDicts defined with functional syntax

The functional syntax has the same behavior: an arbitrary string may name a declared field, but an
undeclared literal key always returns the default.

```py
from typing_extensions import TypedDict

Person = TypedDict("Person", {"name": str}, closed=True)

def _(person: Person, key: str) -> None:
    reveal_type(person.get(key))  # revealed: str | None
    reveal_type(person.get("email", False))  # revealed: Literal[False]
```

### `get` on an empty closed TypedDict

An empty closed `TypedDict` cannot contain any key, so even a lookup with an arbitrary string
returns `None`:

```py
from typing_extensions import TypedDict

class Empty(TypedDict, closed=True): ...

def _(empty: Empty, key: str) -> None:
    reveal_type(empty.get(key))  # revealed: None
```

### `get` through a saved method reference

Saving `get` in a variable preserves its return types for absent keys:

```py
from typing_extensions import TypedDict

class Person(TypedDict, closed=True):
    name: str

def _(person: Person) -> None:
    get = person.get
    reveal_type(get("email"))  # revealed: None
    reveal_type(get("email", False))  # revealed: Literal[False]
```

### `get` default types for absent keys

When a key is absent, the annotation on the result gives the element type for an empty list passed
as the default. This also works through a saved method reference:

```py
from typing_extensions import TypedDict

class Closed(TypedDict, closed=True):
    name: str

def _(closed: Closed) -> None:
    values: list[int] = closed.get("missing", reveal_type([]))  # revealed: list[int]
    get = closed.get
    saved_values: list[int] = get("missing", reveal_type([]))  # revealed: list[int]
```

An annotation does not make an incompatible default valid:

```py
def _(closed: Closed) -> None:
    wrong: int = closed.get("missing", "wrong")  # error: [invalid-assignment]
```

### `get` default types for non-required items

For a declared non-required item, we infer the type of an empty list from the item's type, even when
the result has no annotation:

```py
from typing_extensions import TypedDict

class ClosedPartial(TypedDict, total=False, closed=True):
    values: list[int]

def _(partial: ClosedPartial) -> None:
    reveal_type(partial.get("values", []))  # revealed: list[int]
    get = partial.get
    reveal_type(get("values", []))  # revealed: list[int]
```

### `pop` and `setdefault` support literal extra-item keys

Extra items behave like non-required items for methods that mutate a specific literal key.

```py
from typing import Literal
from typing_extensions import ReadOnly, TypedDict

class Extra(TypedDict, extra_items=int):
    name: str

class ListExtra(TypedDict, extra_items=list[int]):
    name: str

class ArbitraryPop(TypedDict, total=False, extra_items=int):
    label: str

class ReadOnlyExtra(TypedDict, extra_items=ReadOnly[int]):
    name: str

def _(
    extra: Extra,
    list_extra: ListExtra,
    arbitrary: ArbitraryPop,
    read_only: ReadOnlyExtra,
    literal_key: Literal["values"],
    key: str,
) -> None:
    reveal_type(extra.get("year"))  # revealed: int | None
    reveal_type(extra.get("year", "missing"))  # revealed: int | Literal["missing"]
    reveal_type(extra.pop("year"))  # revealed: int
    reveal_type(extra.pop("year", "missing"))  # revealed: int | Literal["missing"]
    reveal_type(extra.setdefault("year", 1982))  # revealed: int

    reveal_type(list_extra.get(literal_key))  # revealed: list[int] | None
    reveal_type(list_extra.get(literal_key, []))  # revealed: list[int]
    reveal_type(list_extra.pop(literal_key))  # revealed: list[int]
    reveal_type(list_extra.pop(literal_key, []))  # revealed: list[int]
    reveal_type(list_extra.setdefault(literal_key, []))  # revealed: list[int]

    reveal_type(arbitrary.pop(key))  # revealed: str | int
    reveal_type(arbitrary.pop(key, 0))  # revealed: str | int
    reveal_type(arbitrary.pop(key, None))  # revealed: str | int | None

    reveal_type(read_only.get("other"))  # revealed: int | None
    reveal_type(read_only.get("other", "missing"))  # revealed: int | Literal["missing"]

    # error: [invalid-argument-type] "Cannot pop read-only extra item "other" from TypedDict `ReadOnlyExtra`"
    read_only.pop("other")
    # error: [invalid-argument-type] "Cannot pop read-only extra item "other" from TypedDict `ReadOnlyExtra`"
    read_only.pop("other", 0)
    # error: [invalid-argument-type] "Cannot set default for read-only extra item "other" on TypedDict `ReadOnlyExtra`"
    read_only.setdefault("other", 0)
    # error: [invalid-argument-type] "Cannot delete read-only extra item "other" from TypedDict `ReadOnlyExtra`"
    del read_only["other"]

    # error: [invalid-argument-type]
    extra.setdefault("year", "not an int")
```

### `update` accounts for extra items

Mutable extra items can be updated, while read-only extra items cannot:

```py
from collections.abc import Mapping

from typing_extensions import NotRequired, ReadOnly, TypedDict

class MutableExtra(TypedDict, extra_items=int):
    name: str

class ReadOnlyExtra(TypedDict, extra_items=ReadOnly[int]):
    name: str

class ReadOnlyExtraOnly(TypedDict, extra_items=ReadOnly[int]): ...

class AllIntItems(TypedDict, extra_items=int):
    year: int

class IntPatch(TypedDict, extra_items=int):
    name: NotRequired[str]

class StrPatch(TypedDict, extra_items=str):
    name: NotRequired[str]

class OpenPatch(TypedDict): ...
class MutableExtraOnly(TypedDict, extra_items=int): ...

class OpenWithName(TypedDict):
    name: str

def _(
    mutable: MutableExtra,
    mutable_extra_only: MutableExtraOnly,
    all_int_items: AllIntItems,
    open_with_name: OpenWithName,
    read_only: ReadOnlyExtra,
    read_only_extra_only: ReadOnlyExtraOnly,
    ints: IntPatch,
    strings: StrPatch,
    open_patch: OpenPatch,
    int_dict: dict[str, int],
    int_mapping: Mapping[str, int],
    str_mapping: Mapping[str, str],
) -> None:
    mutable.update(year=1982)
    mutable.update(ints)
    mutable.update(year="not an int")  # error: [invalid-argument-type]
    mutable.update(strings)  # error: [invalid-argument-type]
    mutable_extra_only.update(open_patch)  # error: [invalid-argument-type]
    mutable_extra_only.update([("year", 1982)])
    mutable_extra_only.update([("year", "not an int")])  # error: [invalid-argument-type]
    mutable_extra_only.update(int_dict)
    mutable_extra_only.update(int_mapping)
    mutable_extra_only.update(str_mapping)  # error: [invalid-argument-type]
    all_int_items.update([("other", 1982)])

    # An arbitrary key may refer to either the declared `name` item or an extra item.
    mutable.update([("year", 1982)])  # error: [invalid-argument-type]

    # The source's extra items may contain the target's declared `name` key with an incompatible type.
    open_with_name.update(mutable_extra_only)  # error: [invalid-argument-type]

    read_only.update(year=1982)  # error: [unknown-argument]
    read_only.update(ints)  # error: [invalid-argument-type]
    read_only.update([("year", 1982)])  # error: [invalid-argument-type]
    read_only_extra_only.update([("year", 1982)])  # error: [invalid-argument-type]
```

### Unpacking accounts for extra items

An unpacked extra-items TypedDict can supply arbitrary additional keyword arguments. Its extra-items
type must therefore be compatible with the target's extra-items policy:

```py
from collections.abc import Mapping
from typing_extensions import NotRequired, TypedDict

class IntSource(TypedDict, extra_items=int):
    name: str

class StrSource(TypedDict, extra_items=str):
    name: str

class OpenSource(TypedDict):
    name: str

class OpenTarget(TypedDict):
    name: str

class IntTarget(TypedDict, extra_items=int):
    name: str

class ClosedTarget(TypedDict, closed=True):
    name: str

class ClosedOnly(TypedDict, closed=True): ...

class OptionalTarget(TypedDict, extra_items=int):
    label: NotRequired[str]

class ExtraOnly(TypedDict, extra_items=int): ...

def accepts_ints(name: str, **kwargs: int) -> None: ...
def accepts_name(name: str) -> None: ...
def accepts_optional_int_label(name: str, *, label: int = 0) -> None: ...
def accepts_optional_label(*, label: str = "", **kwargs: int) -> None: ...
def _(
    ints: IntSource,
    strings: StrSource,
    open_source: OpenSource,
    extra_only: ExtraOnly,
    int_mapping: dict[str, int],
    str_mapping: dict[str, str],
    int_key_dict: dict[int, int],
    int_key_mapping: Mapping[int, int],
) -> None:
    accepts_ints(**ints)
    accepts_ints(**strings)  # error: [invalid-argument-type]
    accepts_ints(**open_source)  # error: [invalid-argument-type]
    accepts_name(**ints)  # error: [unknown-argument]

    # For backwards compatibility, implicit extra items on an ordinary open TypedDict are ignored
    # when checking whether unpacking may supply unexpected arguments. Explicit extra items are not.
    accepts_name(**open_source)

    # TODO: This should arguably be rejected because `open_source` may contain a hidden `label`
    # whose value is not assignable to `int`, but no other type checker rejects it.
    accepts_optional_int_label(**open_source)
    accepts_optional_label(**extra_only)  # error: [invalid-argument-type]

    OpenTarget(name="ok", **extra_only)  # error: [unknown-typed-dict-constructor-key]
    copied_into_open: OpenTarget = {"name": "ok", **extra_only}  # error: [unknown-typed-dict-constructor-key]

    IntTarget(**ints)
    IntTarget(**strings)  # error: [invalid-argument-type]
    IntTarget(**open_source)  # error: [invalid-argument-type]
    ClosedTarget(**ints)  # error: [unknown-typed-dict-constructor-key]

    copied: IntTarget = {**open_source}  # error: [invalid-argument-type]

    ExtraOnly(**str_mapping)  # error: [invalid-argument-type]
    copied_from_mapping: ExtraOnly = {**str_mapping}  # error: [invalid-argument-type]
    copied_from_int_key_dict: ExtraOnly = {**int_key_dict}  # error: [invalid-argument-type]
    copied_from_int_key_mapping: ExtraOnly = {**int_key_mapping}  # error: [invalid-argument-type]

    ClosedOnly(**int_mapping)  # error: [unknown-typed-dict-constructor-key]
    copied_into_closed: ClosedOnly = {**int_mapping}  # error: [unknown-typed-dict-constructor-key]

    # An arbitrary mapping key may collide with the target's declared `label` item.
    OptionalTarget(**int_mapping)  # error: [invalid-argument-type]

    # The source's extra items may contain the target's optional `label` key with an incompatible type.
    OptionalTarget(**extra_only)  # error: [invalid-argument-type]
    optional: OptionalTarget = {**extra_only}  # error: [invalid-argument-type]

    # A later value for `label` shadows the potentially incompatible extra-item value.
    OptionalTarget(**{**extra_only, "label": "ok"})
    shadowed: OptionalTarget = {**extra_only, "label": "ok"}
    OptionalTarget(extra_only, label="ok")

    # In the reverse order, the source's extra items may overwrite `label`.
    OptionalTarget(**{"label": "ok", **extra_only})  # error: [invalid-argument-type]
```

### Non-literal keys in an `extra_items` TypedDict constructor must be safe for every possible key

```py
from typing_extensions import NotRequired, TypedDict

class ExtraIntOnly(TypedDict, extra_items=int): ...

class WithDeclaredItem(TypedDict, extra_items=int):
    label: NotRequired[str]

def _(key: str) -> None:
    bad_literal: ExtraIntOnly = {key: "bad"}  # error: [invalid-argument-type]
    ExtraIntOnly({key: "bad"})  # error: [invalid-argument-type]

    # The runtime key may be `label`, so the value must also be assignable to `str`.
    bad_declared_item: WithDeclaredItem = {key: 1}  # error: [invalid-argument-type]

    # A later literal value overrides the arbitrary key if it resolves to `label`.
    shadowed_declared_item: WithDeclaredItem = {key: 1, "label": "ok"}

    # In the reverse order, the arbitrary key may overwrite `label`.
    bad_shadowing_declared_item: WithDeclaredItem = {
        "label": "ok",
        key: 1,  # error: [invalid-argument-type]
    }
```

### Non-literal strings and unions of literal keys in a closed TypedDict

```py
from typing_extensions import Literal, TypedDict

class Closed(TypedDict, closed=True, total=False):
    name: int

def _(key: str) -> None:
    assigned: Closed = {key: 1}  # error: [unknown-typed-dict-constructor-key]
    Closed({key: 1})  # error: [unknown-typed-dict-constructor-key]
```

Reads and writes through a union of literal keys report `invalid-typed-dict-key` if one of the
possible keys is undeclared.

```py
def _(record: Closed, key: Literal["name", "typo"]) -> None:
    record[key]  # error: [invalid-typed-dict-key]
    record[key] = 1  # error: [invalid-typed-dict-key]
```

### Constructing a closed TypedDict with a union of declared keys

A single entry is sufficient when both possible fields are optional and accept the supplied value.

```py
from typing_extensions import Literal, TypedDict

class Dimensions(TypedDict, closed=True, total=False):
    width: int
    height: int

def _(key: Literal["width", "height"]) -> None:
    # TODO: Accept this constructor by checking each literal key in the union.
    # error: [unknown-typed-dict-constructor-key] "Non-literal string key may be unknown for TypedDict `Dimensions`"
    Dimensions({key: 1})
```

### Mixed constructors validate source-only keys against `extra_items`

```py
from typing_extensions import TypedDict

class Target(TypedDict, extra_items=int): ...

class GoodSource(TypedDict, extra_items=int):
    source_only: int

class BadSource(TypedDict, extra_items=int):
    source_only: str

class ClosedTarget(TypedDict, closed=True):
    keyword: int

class ClosedSource(TypedDict, closed=True):
    source_only: str

class AllKeywordsTarget(TypedDict, extra_items=int):
    keyword: int

def _(
    good: GoodSource,
    bad: BadSource,
    closed: ClosedSource,
    bad_mapping: dict[str, str],
) -> None:
    Target(good, keyword=1)
    Target(bad, keyword=1)  # error: [invalid-argument-type]
    ClosedTarget(closed, keyword=1)  # error: [unknown-typed-dict-constructor-key]
    AllKeywordsTarget(bad_mapping, keyword=1)  # error: [invalid-argument-type]

    # An explicit keyword shadows the source key.
    Target(bad, source_only=1)
```

### Assignability between TypedDicts accounts for the type of extra items

```py
from typing_extensions import TypedDict, ReadOnly, NotRequired
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_subtype_of

class ExtraInt(TypedDict, extra_items=int):
    name: str

class ExtraStr(TypedDict, extra_items=str):
    name: str

class ExtraBool(TypedDict, extra_items=bool):
    name: str

# Mutable extra items must be equivalent, not just assignable.
static_assert(not is_assignable_to(ExtraInt, ExtraStr))
static_assert(not is_assignable_to(ExtraStr, ExtraInt))
static_assert(not is_assignable_to(ExtraBool, ExtraInt))
static_assert(not is_assignable_to(ExtraInt, ExtraBool))

class ReadOnlyExtraInt(TypedDict, extra_items=ReadOnly[int]):
    name: str

class ReadOnlyExtraIntStr(TypedDict, extra_items=ReadOnly[int | str]):
    name: str

class ReadOnlyExtraBool(TypedDict, extra_items=ReadOnly[bool]):
    name: str

# Read-only extra items are covariant, so narrower is assignable to wider.
static_assert(is_subtype_of(ReadOnlyExtraInt, ReadOnlyExtraIntStr))
static_assert(not is_assignable_to(ReadOnlyExtraIntStr, ReadOnlyExtraInt))
static_assert(is_assignable_to(ReadOnlyExtraBool, ReadOnlyExtraInt))
static_assert(not is_assignable_to(ReadOnlyExtraInt, ReadOnlyExtraBool))

# A closed TypedDict is assignable to an open one (open implicitly has ReadOnly[object] extras)
class Closed(TypedDict, closed=True):
    name: str

class Open(TypedDict):
    name: str

static_assert(is_assignable_to(Closed, Open))

# An open TypedDict is not assignable to a closed one (might have extra keys)
#
static_assert(not is_assignable_to(Open, Closed))

# An extra-items TypedDict is assignable to an open one
static_assert(is_assignable_to(ExtraInt, Open))

# But not vice versa
#
static_assert(not is_assignable_to(Open, ExtraInt))

class ClosedWithBool(TypedDict, closed=True):
    name: str
    source_only: bool

class ClosedWithInt(TypedDict, closed=True):
    name: str
    source_only: int

# A closed target rejects source-only items.
static_assert(not is_assignable_to(ClosedWithInt, Closed))

# Read-only extra items accept source-only fields covariantly.
static_assert(is_assignable_to(ClosedWithBool, ReadOnlyExtraInt))
static_assert(not is_assignable_to(ClosedWithInt, ReadOnlyExtraBool))

class MutableSourceValid(TypedDict, extra_items=int):
    name: str
    source_only: NotRequired[int]

class MutableSourceReadOnly(TypedDict, extra_items=int):
    name: str
    source_only: NotRequired[ReadOnly[int]]

class MutableSourceRequired(TypedDict, extra_items=int):
    name: str
    source_only: int

class MutableSourceBool(TypedDict, extra_items=int):
    name: str
    source_only: NotRequired[bool]

# Mutable extra items require source-only fields to be mutable, non-required, and equivalent.
static_assert(is_assignable_to(MutableSourceValid, ExtraInt))
static_assert(not is_assignable_to(MutableSourceReadOnly, ExtraInt))
static_assert(not is_assignable_to(MutableSourceRequired, ExtraInt))
static_assert(not is_assignable_to(MutableSourceBool, ExtraInt))
```

Non-required items in the target that are absent in the source must be accounted for by the source's
extra-items type:

```py
class Target(TypedDict):
    name: str
    age: NotRequired[ReadOnly[int]]

class SourceWithIntExtra(TypedDict, extra_items=int):
    name: str

# SourceExtra can satisfy `Target`'s non-required `ReadOnly` `age` via its `extra_items=int`
#
static_assert(is_assignable_to(SourceWithIntExtra, Target))

class SourceWithStrExtra(TypedDict, extra_items=str):
    name: str

# `str` extra items can't satisfy `age: int`
static_assert(not is_assignable_to(SourceWithStrExtra, Target))
```

### Disjointness accounts for openness

A required item on one side can conflict with the other side's closed or extra-items policy. An
optional mutable item can also conflict with a closed or explicit extra-items policy.

```py
from typing_extensions import NotRequired, ReadOnly, TypedDict
from ty_extensions import static_assert
from ty_extensions._internal import is_disjoint_from

class RequiredInt(TypedDict, closed=True):
    value: int

class RequiredStr(TypedDict, closed=True):
    value: str

class ClosedEmpty(TypedDict, closed=True): ...
class OpenEmpty(TypedDict): ...
class ReadOnlyIntExtras(TypedDict, extra_items=ReadOnly[int]): ...
class ReadOnlyStrExtras(TypedDict, extra_items=ReadOnly[str]): ...
class ReadOnlyObjectExtras(TypedDict, extra_items=ReadOnly[object]): ...
class MutableIntExtras(TypedDict, extra_items=int): ...
class MutableStrExtras(TypedDict, extra_items=str): ...
class MutableObjectExtras(TypedDict, extra_items=object): ...

class OptionalInt(TypedDict):
    value: NotRequired[int]

class OptionalObject(TypedDict):
    value: NotRequired[object]

class OptionalReadOnlyInt(TypedDict):
    value: NotRequired[ReadOnly[int]]

class OptionalReadOnlyObject(TypedDict):
    value: NotRequired[ReadOnly[object]]

class ClosedOptionalInt(TypedDict, closed=True):
    value: NotRequired[int]

class ClosedOptionalReadOnlyInt(TypedDict, closed=True):
    value: NotRequired[ReadOnly[int]]

static_assert(is_disjoint_from(RequiredInt, ClosedEmpty))
static_assert(not is_disjoint_from(RequiredInt, ReadOnlyIntExtras))
static_assert(is_disjoint_from(RequiredStr, ReadOnlyIntExtras))
static_assert(is_disjoint_from(RequiredInt, MutableIntExtras))
static_assert(is_disjoint_from(ClosedEmpty, MutableIntExtras))
static_assert(is_disjoint_from(MutableIntExtras, MutableStrExtras))
static_assert(is_disjoint_from(MutableIntExtras, ReadOnlyStrExtras))
static_assert(not is_disjoint_from(MutableIntExtras, ReadOnlyIntExtras))
static_assert(not is_disjoint_from(ClosedEmpty, ReadOnlyIntExtras))
static_assert(not is_disjoint_from(OpenEmpty, MutableIntExtras))
static_assert(is_disjoint_from(OptionalInt, MutableStrExtras))
static_assert(is_disjoint_from(MutableStrExtras, OptionalInt))
static_assert(not is_disjoint_from(OptionalInt, MutableIntExtras))
static_assert(is_disjoint_from(OptionalInt, ReadOnlyStrExtras))
static_assert(is_disjoint_from(ReadOnlyStrExtras, OptionalInt))
static_assert(not is_disjoint_from(OptionalInt, ReadOnlyIntExtras))
static_assert(not is_disjoint_from(OptionalInt, ReadOnlyObjectExtras))
static_assert(is_disjoint_from(OptionalObject, ReadOnlyIntExtras))
static_assert(is_disjoint_from(ReadOnlyIntExtras, OptionalObject))
static_assert(is_disjoint_from(OptionalReadOnlyInt, MutableStrExtras))
static_assert(is_disjoint_from(MutableStrExtras, OptionalReadOnlyInt))
static_assert(not is_disjoint_from(OptionalReadOnlyInt, MutableIntExtras))
static_assert(is_disjoint_from(OptionalReadOnlyInt, MutableObjectExtras))
static_assert(not is_disjoint_from(OptionalReadOnlyObject, MutableIntExtras))
static_assert(not is_disjoint_from(OptionalReadOnlyInt, OpenEmpty))
static_assert(not is_disjoint_from(OpenEmpty, OptionalReadOnlyInt))
static_assert(is_disjoint_from(ClosedOptionalInt, ClosedEmpty))
static_assert(is_disjoint_from(ClosedEmpty, ClosedOptionalInt))
static_assert(not is_disjoint_from(ClosedOptionalInt, OpenEmpty))
static_assert(not is_disjoint_from(OpenEmpty, ClosedOptionalInt))
static_assert(not is_disjoint_from(ClosedOptionalReadOnlyInt, ClosedEmpty))
static_assert(not is_disjoint_from(ClosedEmpty, ClosedOptionalReadOnlyInt))
static_assert(not is_disjoint_from(ClosedOptionalReadOnlyInt, ReadOnlyStrExtras))
static_assert(not is_disjoint_from(ReadOnlyStrExtras, ClosedOptionalReadOnlyInt))
```

### A `TypedDict` with `extra_items: T` is a subtype of `Mapping[str, T1]`, where `T1` is the union of `T` and all declared item types

```py
from collections.abc import Mapping
from typing_extensions import TypedDict
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to

class ExtraStr(TypedDict, extra_items=str):
    name: str

# All value types (str, str) are subtypes of str
static_assert(is_assignable_to(ExtraStr, Mapping[str, str]))

class ExtraInt(TypedDict, extra_items=int):
    name: str

# Value types are str | int, so it's assignable to Mapping[str, str | int] but not Mapping[str, int]
static_assert(is_assignable_to(ExtraInt, Mapping[str, str | int]))
static_assert(not is_assignable_to(ExtraInt, Mapping[str, int]))

# Closed TypedDicts also have a known set of value types
class Closed(TypedDict, closed=True):
    name: str
    age: int

static_assert(is_assignable_to(Closed, Mapping[str, str | int]))
static_assert(not is_assignable_to(Closed, Mapping[str, str]))
```

### A `TypedDict` with all not-required and not-readonly items is a subtype of `dict[str, VT]` if all keys are equivalent to `VT`

A call to the `.clear()` method is allowed on such a `TypedDict` type, as is arbitrary deletion of
keys. The reverse is not true, however. `dict[str, VT]` is not assignable to such a `TypedDict`
type, as an inhabitant of this type might be an instance of a subclass of `dict`.

```py
from typing import Any
from typing_extensions import TypedDict, NotRequired
from ty_extensions import static_assert
from ty_extensions._internal import is_subtype_of, is_assignable_to, is_equivalent_to

class IntDict(TypedDict, extra_items=int): ...

class IntDictWithNum(IntDict):
    num: NotRequired[int]

# All items non-required + mutable + extra_items=int → assignable to dict[str, int]
static_assert(is_subtype_of(IntDict, dict[str, int]))
static_assert(is_subtype_of(IntDictWithNum, dict[str, int]))

# But dict[str, int] is not assignable to the TypedDict (could be a dict subclass)
static_assert(not is_assignable_to(dict[str, int], IntDict))
static_assert(not is_equivalent_to(dict[str, int], IntDict))

def _(int_dict_with_num: IntDictWithNum, key: str) -> None:
    v: dict[str, int] = int_dict_with_num
    reveal_type(int_dict_with_num.copy())  # revealed: IntDictWithNum
    int_dict_with_num.clear()
    reveal_type(int_dict_with_num.popitem())  # revealed: tuple[str, int]
    int_dict_with_num[key] = 42
    del int_dict_with_num[key]

class BoolDictWithNum(TypedDict, extra_items=int):
    condition: NotRequired[bool]

# All keys must be equivalent to the value-type of the dict in order for
# assignability to hold:
static_assert(not is_assignable_to(BoolDictWithNum, dict[str, int]))
static_assert(not is_subtype_of(BoolDictWithNum, dict[str, int]))
static_assert(not is_equivalent_to(BoolDictWithNum, dict[str, int]))

def _(bool_dict_with_num: BoolDictWithNum) -> None:
    bool_dict_with_num.clear()
    reveal_type(bool_dict_with_num.popitem())  # revealed: tuple[str, int]

class GradualIntDict(TypedDict, extra_items=int):
    value: NotRequired[Any]

# Assignability uses consistency for gradual item types, while subtyping remains strict.
static_assert(is_assignable_to(GradualIntDict, dict[str, int]))
static_assert(not is_subtype_of(GradualIntDict, dict[str, int]))
```

A TypedDict with a required key is not assignable to `dict[str, VT]`:

```py
class HasRequired(TypedDict, extra_items=int):
    name: str

static_assert(not is_assignable_to(HasRequired, dict[str, int]))
static_assert(not is_assignable_to(HasRequired, dict[str, str | int]))
```

A TypedDict with a read-only item is not assignable to `dict[str, VT]`:

```py
from typing_extensions import ReadOnly

class HasReadOnly(TypedDict, extra_items=int):
    x: NotRequired[ReadOnly[int]]

static_assert(not is_assignable_to(HasReadOnly, dict[str, int]))
```

### Recursive fields with mutable extra items

A declared item can have a different type from the extra items, including a reference to the
`TypedDict` itself. Such a type is compatible with `Mapping[str, object]`, but not with a mutable
dictionary whose values must all be `bool`:

```py
from collections.abc import Mapping
from typing_extensions import TypedDict
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_subtype_of

class Recursive(TypedDict, total=False, extra_items=bool):
    child: "Recursive"

static_assert(is_assignable_to(Recursive, Mapping[str, object]))
static_assert(not is_assignable_to(Recursive, dict[str, bool]))
static_assert(not is_subtype_of(Recursive, dict[str, bool]))
```

### Mutually recursive fields with dictionary-valued extra items

Recursive items can also refer to another `TypedDict`. Even when the extra items are themselves
dictionaries, the declared items need not be consistent with them:

```py
from collections.abc import Mapping
from typing_extensions import TypedDict
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to, is_subtype_of

class Left(TypedDict, total=False, extra_items=dict[str, object]):
    child: "Right"

class Right(TypedDict, total=False, extra_items=dict[str, object]):
    child: Left

static_assert(is_assignable_to(Left, Mapping[str, object]))
static_assert(not is_assignable_to(Left, dict[str, dict[str, object]]))
static_assert(not is_subtype_of(Right, dict[str, dict[str, object]]))
```

### Recursive functional TypedDicts with mutable extra items

The functional syntax has the same dictionary compatibility rules as the class syntax:

```py
from collections.abc import Mapping
from typing_extensions import NotRequired, TypedDict

Recursive = TypedDict("Recursive", {"child": "NotRequired[Recursive]"}, extra_items=bool)

def as_mapping(value: Recursive) -> Mapping[str, object]:
    return value

def as_dict(value: Recursive) -> dict[str, bool]:
    return value  # error: [invalid-explicit-return]

def update(value: Recursive) -> None:
    value.update({"child": value})
```

[closed]: https://peps.python.org/pep-0728/#disallowing-extra-items-explicitly
[subtyping section]: https://typing.python.org/en/latest/spec/typeddict.html#subtyping-between-typeddict-types
[`typeddict`]: https://typing.python.org/en/latest/spec/typeddict.html
