# Cycles in implicit instance attributes

## Unpacking

See: <https://github.com/astral-sh/ty/issues/364>

```py
class Point:
    def __init__(self, x: int = 0, y: int = 0) -> None:
        self.x = x
        self.y = y

    def replace_with(self, other: "Point") -> None:
        self.x, self.y = other.x, other.y

p = Point()
reveal_type(p.x)  # revealed: int
reveal_type(p.y)  # revealed: int
```

## Self-referential implicit attributes

```py
class Cyclic:
    def __init__(self, data: str | dict):  # error: [missing-type-argument]
        self.data = data

    def update(self):
        if isinstance(self.data, str):
            self.data = {"url": self.data}

# revealed: str | dict[Unknown, Unknown] | dict[str, str]
reveal_type(Cyclic("").data)
```

## Updating an implicit attribute across methods

```py
class Cursor:
    def __init__(self):
        self.position = 0
        reveal_type(self.position)  # revealed: Literal[0]

    def advance(self):
        self.position += 1
        self.position &= 0xFFFF

reveal_type(Cursor().position)  # revealed: int
```

## Self-referential slot values

Rebuilding a dictionary from its own contents preserves the dictionary type of a slotted attribute.

```py
class Slotted:
    __slots__ = ("data",)

    def __init__(self, **data):
        self.data = data

    def update(self):
        self.data = {"a": self.data["a"]}

# not a great type, but we do know that it's a dictionary with string keys!
reveal_type(Slotted().data)  # revealed: dict[str, Unknown] | dict[str, Divergent]
```

## Slots storing their own descriptors

Inference converges when a slot contains its own class descriptor, preserving the descriptor type.

```py
class Slotted:
    __slots__ = ("value",)

    def __init__(self):
        self.value = Slotted.value

reveal_type(Slotted().value)  # revealed: MemberDescriptorType
```

## Assigning a bound method in a loop

Loop narrowing preserves a bound method's receiver type when inferring an implicit attribute,
without introducing `Divergent` into the attribute's type.

```py
class C:
    def __init__(self):
        self.value = 0
        while isinstance(self.value, int):
            self.value = [self.value].copy

reveal_type(C().value)  # revealed: int | (() -> list[int])
```

## Wrapping an attribute in a loop

Recursive container assignments converge even when a loop predicate narrows the attribute.

```py
class C:
    def __init__(self):
        self.value = [0]
        while isinstance(self.value, list):
            self.value = [self.value]

reveal_type(C().value)  # revealed: list[int] | list[Divergent]
```

## Wrapping list elements in tuples

The element type can contain arbitrarily nested tuples. The attribute is still a list both inside
`update` and at the call site.

```py
class Items:
    def update(self, values) -> None:
        self.items = [*values]
        self.items = [(x,) for x in self.items]
        reveal_type(self.items.reverse())  # revealed: None

def _(items: Items):
    items.update(items.items)
    items.items.missing  # error: [missing-attribute]
```

## Reading an attribute with a growing type argument

Reading `value` before checking `advance` starts inference at the member lookup. Each update nests
the type argument one level deeper, but every possible value is still a `Box`.

```toml
[environment]
python-version = "3.14"
```

```py
class Box[T]:
    next: Box[tuple[T]]

def read(c: C):
    c.value.missing  # error: [missing-attribute]

class C:
    def __init__(self):
        self.value = Box[int]()

    def advance(self, other: C):
        self.value = other.value.next
```

## A type argument that gets deeper only once

Following `next` always gives a `Box[Deep]`. Even when we start inference by reading `x`, we retain
the initial `Box[Shallow]` as a possible value.

```toml
[environment]
python-version = "3.14"
```

```py
Shallow = list[list[list[list[int] | None] | None] | None] | None
Deep = list[Shallow] | None

class Box[T]:
    next: Box[Deep]

def read(c: C):
    only_deep: Box[Deep] = c.x  # error: [invalid-assignment]

class C:
    def __init__(self, start: Box[Shallow]):
        self.x = start

    def update(self, other: C):
        self.x = other.y
        self.y = other.x.next
```

## A fixed type beside a growing tuple element

Each iteration wraps `values` in another list. When we store the result alongside `data`, widening
preserves the integers inside the nested optional lists.

```py
Data = list[list[list[list[int] | None] | None] | None] | None

class Row:
    def __init__(self, n: int, data: Data):
        values = (0,)
        for _ in range(n):
            values = (list(values),)
        self.pair = values, data

def read(row: Row):
    reveal_type(row.pair[1])  # revealed: list[list[list[list[int] | None] | None] | None] | None
```

## Unwrapping a finite nest of tuples

Each update removes one layer until indexing a string yields another string. The inferred type
preserves enough information to report a missing attribute even after many updates.

```toml
[environment]
python-version = "3.14"
```

```py
type FiveLayers[T] = tuple[tuple[tuple[tuple[tuple[T]]]]]

class C:
    def __init__(self, value: FiveLayers[FiveLayers[FiveLayers[str]]]):
        self.value = value

    def advance(self):
        self.value = self.value[0]

def read(c: C):
    c.value.missing  # error: [missing-attribute]
```

## Concatenating recursively growing tuples

Repeatedly appending or prepending elements to an inferred attribute can produce tuples of arbitrary
length. Inference converges to a variable-length tuple while preserving its element type.

```py
class Tuples:
    def __init__(self) -> None:
        self.appended = ()
        self.prepended = ()

    def update(self, value: int) -> None:
        self.appended += (value,)
        self.prepended = (value,) + self.prepended

reveal_type(Tuples().appended)  # revealed: tuple[int, ...]
reveal_type(Tuples().prepended)  # revealed: tuple[int, ...]
```

## Cycle normalization preserves non-gradual variadic parameters

Normalizing a recursive implicit-attribute type does not reinterpret specialized variadic parameters
as gradual:

```py
from typing import Any, Callable, Generic, TypeVar
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

T = TypeVar("T")
flag: bool

class C(Generic[T]):
    def method(self, *args: T, **kwargs: T) -> None: ...

c = C[Any]()

class Recursive:
    def __init__(self, other: "Recursive"):
        self.callback = c.method if flag else other.callback

def check(value: Recursive):
    reveal_type(value.callback)  # revealed: (*args: Any, **kwargs: Any) -> None
    static_assert(is_subtype_of(TypeOf[value.callback], Callable[[], None]))
```

## Guarded instance attributes when the base is checked first

A guarded bound-method initializer remains valid, including when its receiver is explicitly
annotated, while another initializer still reports an attribute that is missing from the base class.
Calling the initialized method returns `str`. This reproduces
<https://github.com/astral-sh/ty/issues/4076>.

`base.py`:

```py
class Base:
    def __init__(self):
        if not hasattr(self, "x"):
            self.x = self.__str__
        if not hasattr(self, "z"):
            self.z = self.y  # error: [missing-attribute]

reveal_type(Base().x())  # revealed: str

class Annotated:
    def __init__(self: "Annotated"):
        if not hasattr(self, "value"):
            self.value = self.__str__
            self.missing  # error: [missing-attribute]
```

`child.py`:

```py
from base import Annotated, Base

class Child(Base):
    x = Base.__str__

    def z(self): ...
    def y(self): ...

class AnnotatedChild(Annotated):
    value = Annotated.__str__
```

## Guarded instance attributes when the subclass is checked first

Checking the subclass first preserves the valid initializer, its inferred return type, and the
missing-attribute diagnostic.

`child.py`:

```py
from base import Annotated, Base

class Child(Base):
    x = Base.__str__

    def z(self): ...
    def y(self): ...

class AnnotatedChild(Annotated):
    value = Annotated.__str__
```

`base.py`:

```py
class Base:
    def __init__(self):
        if not hasattr(self, "x"):
            self.x = self.__str__
        if not hasattr(self, "z"):
            self.z = self.y  # error: [missing-attribute]

reveal_type(Base().x())  # revealed: str

class Annotated:
    def __init__(self: "Annotated"):
        if not hasattr(self, "value"):
            self.value = self.__str__
            self.missing  # error: [missing-attribute]
```

## Named protocol guards when the base is checked first

Here, a runtime-checkable protocol with a read-only `x` property checks the same member presence as
`hasattr(self, "x")`. Whether the protocol is named does not change the initializer's reachability.
The initialized instance also satisfies the protocol outside the initializer.

`base.py`:

```py
from typing import Protocol, runtime_checkable

@runtime_checkable
class HasX(Protocol):
    @property
    def x(self) -> object: ...

class Base:
    def __init__(self):
        if not isinstance(self, HasX):
            self.x = self.__str__
            self.missing  # error: [missing-attribute]

def accepts_x(value: HasX) -> None: ...

accepts_x(Base())
reveal_type(Base().x())  # revealed: str
```

`child.py`:

```py
from base import Base

class Child(Base):
    x = Base.__str__
```

## Named protocol guards when the subclass is checked first

Checking the subclass first preserves the reachable initializer and its missing-attribute error.

`child.py`:

```py
from base import Base

class Child(Base):
    x = Base.__str__
```

`base.py`:

```py
from typing import Protocol, runtime_checkable

@runtime_checkable
class HasX(Protocol):
    @property
    def x(self) -> object: ...

class Base:
    def __init__(self):
        if not isinstance(self, HasX):
            self.x = self.__str__
            self.missing  # error: [missing-attribute]

def accepts_x(value: HasX) -> None: ...

accepts_x(Base())
reveal_type(Base().x())  # revealed: str
```

## Narrowing a sized iterator while inferring its header type

Checking whether `DecodedHeader` satisfies `RawHeader` depends on the type of `self.header` inferred
later in the constructor. Narrowing `rows` to an `Iterator` replaces `Iterable` and moves
`DecodedHeader` ahead of `RawHeader` in the intersection. The subsequent `Sized` check should
recognize that the two header types, `str` and `bytes`, are disjoint.

```py
from collections.abc import Iterable, Iterator, Sized
from typing import Protocol, assert_never
from ty_extensions import Intersection

class RawHeader(Protocol):
    header: bytes

class DecodedHeader:
    def __init__(self, rows: Intersection[Iterable[bytes], RawHeader]):
        if isinstance(rows, DecodedHeader) and isinstance(rows, Iterator) and isinstance(rows, Sized):
            assert_never(rows)
        self.header = rows.header.decode()
```

## Nested and compound attribute guards when the base is checked first

An unrelated condition can appear outside an attribute guard, inside it, or on either side of a
compound condition without making a guarded initializer invalid. Previous narrowing of the receiver
must also preserve real diagnostics in the guarded branch.

`base.py`:

```py
class Marker: ...

class Base:
    def __init__(self, enabled: bool):
        if enabled:
            if not hasattr(self, "outer"):
                self.outer = self.__str__
        if not hasattr(self, "inner"):
            if enabled:
                self.inner = self.__str__
        if enabled and not hasattr(self, "leading"):
            self.leading = self.__str__
        if not hasattr(self, "trailing") and enabled:
            self.trailing = self.__str__
        if self is not None:
            if not hasattr(self, "nonnull"):
                self.nonnull = self.__str__
                self.nonnull_missing  # error: [missing-attribute]
        if not hasattr(self, "other"):
            if not hasattr(self, "unrelated"):
                self.unrelated = self.__str__
                self.unrelated_missing  # error: [missing-attribute]
        if isinstance(self, Marker):
            if not hasattr(self, "narrowed"):
                self.narrowed = self.__str__
                self.narrowed_missing  # error: [missing-attribute]
```

`child.py`:

```py
from base import Base, Marker

class Child(Base, Marker):
    outer = Base.__str__
    inner = Base.__str__
    leading = Base.__str__
    trailing = Base.__str__
    nonnull = Base.__str__
    unrelated = Base.__str__
    narrowed = Base.__str__
```

## Nested and compound attribute guards when the subclass is checked first

Checking the subclass first must preserve the same nested and compound guarded initializers.

`child.py`:

```py
from base import Base, Marker

class Child(Base, Marker):
    outer = Base.__str__
    inner = Base.__str__
    leading = Base.__str__
    trailing = Base.__str__
    nonnull = Base.__str__
    unrelated = Base.__str__
    narrowed = Base.__str__
```

`base.py`:

```py
class Marker: ...

class Base:
    def __init__(self, enabled: bool):
        if enabled:
            if not hasattr(self, "outer"):
                self.outer = self.__str__
        if not hasattr(self, "inner"):
            if enabled:
                self.inner = self.__str__
        if enabled and not hasattr(self, "leading"):
            self.leading = self.__str__
        if not hasattr(self, "trailing") and enabled:
            self.trailing = self.__str__
        if self is not None:
            if not hasattr(self, "nonnull"):
                self.nonnull = self.__str__
                self.nonnull_missing  # error: [missing-attribute]
        if not hasattr(self, "other"):
            if not hasattr(self, "unrelated"):
                self.unrelated = self.__str__
                self.unrelated_missing  # error: [missing-attribute]
        if isinstance(self, Marker):
            if not hasattr(self, "narrowed"):
                self.narrowed = self.__str__
                self.narrowed_missing  # error: [missing-attribute]
```

## Class attributes independently establish presence

A class attribute is present before an initializer runs, including when it is inherited. Assigning
to the same name inside a negative guard does not make that branch reachable. This applies to both
`hasattr` and named protocols with a read-only `object` property.

```py
from typing import Protocol, runtime_checkable

@runtime_checkable
class HasX(Protocol):
    @property
    def x(self) -> object: ...

class Base:
    x = 1

    def __init__(self):
        if not hasattr(self, "x"):
            self.x = self.__str__
            self.missing
        if not isinstance(self, HasX):
            self.x = self.__str__
            self.missing

class Child(Base):
    def initialize(self):
        if not hasattr(self, "x"):
            self.x = self.__str__
            self.missing
```

## Class attributes establish presence through aliased protocol members

A read-only protocol property typed as an alias of `object` imposes the same presence requirement as
`object` itself. The class attribute makes the negative guard unreachable, even when that branch
assigns to the same attribute.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Protocol, runtime_checkable

type Top = object

@runtime_checkable
class HasX(Protocol):
    @property
    def x(self) -> Top: ...

class C:
    x = 1

    def __init__(self):
        if not isinstance(self, HasX):
            self.x = self.__str__
            self.missing
```

## Unreachable and deleted class attributes do not prevent guarded initialization

A class attribute that was never assigned or was deleted cannot make a later instance initializer
unreachable.

`base.py`:

```py
class Base:
    if False:
        unreachable = 1

    deleted = 1
    del deleted

    def __init__(self):
        if not hasattr(self, "unreachable"):
            self.unreachable = self.__str__
        if not hasattr(self, "deleted"):
            self.deleted = self.__str__
```

`child.py`:

```py
from base import Base

class Child(Base):
    unreachable = Base.__str__
    deleted = Base.__str__
```

## Guarded instance attributes after a call when the base is checked first

A call before a guarded initializer must not make its validity or later diagnostics depend on file
order.

`base.py`:

```py
def prepare() -> None: ...

class Base:
    def __init__(self):
        if not hasattr(self, "x"):
            prepare()
            self.x = self.__str__
            self.missing  # error: [missing-attribute]
```

`child.py`:

```py
from base import Base

class Child(Base):
    x = Base.__str__
```

## Guarded instance attributes after a call when the subclass is checked first

Checking the subclass first must preserve the same guarded assignment and genuine missing-attribute
diagnostic after the intervening call.

`child.py`:

```py
from base import Base

class Child(Base):
    x = Base.__str__
```

`base.py`:

```py
def prepare() -> None: ...

class Base:
    def __init__(self):
        if not hasattr(self, "x"):
            prepare()
            self.x = self.__str__
            self.missing  # error: [missing-attribute]
```

## Non-returning initializers do not define instance attributes

An assignment whose initializer never returns cannot make its target attribute present.

```py
from typing import NoReturn

def fail() -> NoReturn:
    raise RuntimeError

class C:
    def initialize(self):
        if not hasattr(self, "x"):
            self.x = fail()  # error: [invalid-assignment]

C().x  # error: [missing-attribute]
```

## Assignments in the opposite guard branch do not initialize an attribute

Assigning an existing attribute when `hasattr` succeeds does not initialize it in the opposite
branch. That branch remains unreachable and cannot create another instance attribute.

```py
class C:
    def __init__(self):
        self.x = 1

    def update(self):
        if hasattr(self, "x"):
            self.x = 2
        else:
            self.y = self.missing

C().y  # error: [missing-attribute]
```

## Contradictory attribute guards do not initialize an attribute

An impossible inner `hasattr` branch cannot create an instance attribute.

```py
class C:
    def initialize(self):
        if hasattr(self, "x"):
            if not hasattr(self, "x"):
                self.x = self.missing

C().x  # error: [missing-attribute]
```

## Lazy cached property behind `hasattr`

This pattern used to panic with "too many cycle iterations".

```py
class Cached:
    def get(self) -> int:
        return 0

    @property
    def metadata(self) -> int:
        if not hasattr(self, "_metadata"):
            self._metadata = self.get()
        return self._metadata

reveal_type(Cached().metadata)  # revealed: int
```

## Lazy initialization in a classmethod

We widen an attribute initialized with `None` to `None | Unknown`, since it is unlikely to always
contain only `None`. A subclass can therefore replace this cache with an instance of its own type,
and the initialization branch is reachable.

```toml
[rules]
redundant-condition-strict = "error"
```

```py
class Context:
    current = None

reveal_type(Context.current)  # revealed: None | Unknown

class ChildContext(Context):
    @classmethod
    def get(cls):
        # TODO: This should include `None | Unknown`, not be `Never`.
        reveal_type(cls.current)  # revealed: Never
        if not isinstance(cls.current, ChildContext):  # ok
            cls.current = ChildContext()  # ok
```

## Incompatible initialization in a classmethod

An attribute initialized with an integer is inferred as `int`, without widening to include
`Unknown`. Assigning an instance of the subclass to it should be rejected.

```toml
[rules]
redundant-condition-strict = "error"
```

```py
class Context:
    current = 1

reveal_type(Context.current)  # revealed: int

class ChildContext(Context):
    @classmethod
    def get(cls):
        # TODO: This should be `int`, not `Never`.
        reveal_type(cls.current)  # revealed: Never
        if not isinstance(cls.current, ChildContext):
            # TODO: Report an invalid-assignment error for assigning `ChildContext` to `int`.
            cls.current = ChildContext()
```

## Lazy initialization in a class property

The metaclass initializes `_name` to `None`. Reading the class property can therefore enter the
branch that fills the cache, including on a class with multiple bases.

```toml
[rules]
redundant-condition-strict = "error"
```

```py
def module_name(module: str) -> str:
    return module

class ClassProperty:
    def __init__(self, getter):
        self.getter = getter

    def __get__(self, instance, owner):
        return self.getter(owner)

class Meta(type):
    def __new__(cls, name, bases, namespace):
        namespace["_name"] = None
        return super(Meta, cls).__new__(cls, name, bases, namespace)

class Left: ...
class Right: ...

class Package(Left, Right, metaclass=Meta):
    @ClassProperty
    def name(cls):
        if cls._name is None:  # ok
            cls._name = module_name(cls.__module__)
```
