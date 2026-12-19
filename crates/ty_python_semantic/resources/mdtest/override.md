# `typing.override`

## Basics

Decorating a method with `typing.override` decorator is an explicit indication to a type checker
that the method is intended to override a method on a superclass. If the decorated method does not
in fact override anything, a type checker should report a diagnostic on that method.

```pyi
from typing_extensions import Any, Callable, TypeVar, override

# Decorator intentionally erases the wrapped signature.
def lossy_decorator(fn: Callable[..., Any]) -> Callable[..., Any]: ...

class A:
    @override
    def __repr__(self): ...  # fine: overrides `object.__repr__`

class Parent:
    def foo(self): ...
    @property
    def my_property1(self) -> int: ...
    @property
    def my_property2(self) -> int: ...

    baz = None

    @classmethod
    def class_method1(cls) -> int: ...
    @staticmethod
    def static_method1() -> int: ...
    @classmethod
    def class_method2(cls) -> int: ...
    @staticmethod
    def static_method2() -> int: ...
    @lossy_decorator
    def decorated_1(self): ...
    @lossy_decorator
    def decorated_2(self): ...
    @lossy_decorator
    def decorated_3(self): ...

class Child(Parent):
    @override
    def foo(self): ...  # fine: overrides `Parent.foo`
    @property
    @override
    def my_property1(self) -> int: ...  # fine: overrides `Parent.my_property1`
    @override
    @property
    def my_property2(self) -> int: ...  # fine: overrides `Parent.my_property2`
    @override
    def baz(self): ...  # fine: overrides `Parent.baz`
    @classmethod
    @override
    def class_method1(cls) -> int: ...  # fine: overrides `Parent.class_method1`
    @staticmethod
    @override
    def static_method1() -> int: ...  # fine: overrides `Parent.static_method1`
    @override
    @classmethod
    def class_method2(cls) -> int: ...  # fine: overrides `Parent.class_method2`
    @override
    @staticmethod
    def static_method2() -> int: ...  # fine: overrides `Parent.static_method2`
    @override
    def decorated_1(self): ...  # fine: overrides `Parent.decorated_1`
    @override
    @lossy_decorator
    def decorated_2(self): ...  # fine: overrides `Parent.decorated_2`
    @lossy_decorator
    @override
    def decorated_3(self): ...  # fine: overrides `Parent.decorated_3`

class OtherChild(Parent): ...

class Grandchild(OtherChild):
    @override
    def foo(self): ...  # fine: overrides `Parent.foo`
    @override
    @property
    def my_property1(self) -> int: ...  # fine: overrides `Parent.my_property1`
    @override
    def baz(self): ...  # fine: overrides `Parent.baz`
    @classmethod
    @override
    def class_method1(cls) -> int: ...  # fine: overrides `Parent.class_method1`
    @staticmethod
    @override
    def static_method1() -> int: ...  # fine: overrides `Parent.static_method1`
    @override
    @classmethod
    def class_method2(cls) -> int: ...  # fine: overrides `Parent.class_method2`
    @override
    @staticmethod
    def static_method2() -> int: ...  # fine: overrides `Parent.static_method2`
    @override
    def decorated_1(self): ...  # fine: overrides `Parent.decorated_1`
    @override
    @lossy_decorator
    def decorated_2(self): ...  # fine: overrides `Parent.decorated_2`
    @lossy_decorator
    @override
    def decorated_3(self): ...  # fine: overrides `Parent.decorated_3`
```

```pyi
class Invalid:
    @override
    def ___reprrr__(self): ...  # snapshot: invalid-explicit-override
    @override
    @classmethod
    def foo(self): ...  # snapshot: invalid-explicit-override
    @classmethod
    @override
    def bar(self): ...  # snapshot: invalid-explicit-override
    @staticmethod
    @override
    def baz(): ...  # snapshot: invalid-explicit-override
    @override
    @staticmethod
    def eggs(): ...  # snapshot: invalid-explicit-override
    @property
    @override
    def bad_property1(self) -> int: ...  # snapshot: invalid-explicit-override
    @override
    @property
    def bad_property2(self) -> int: ...  # snapshot: invalid-explicit-override
    @property
    @override
    def bad_settable_property(self) -> int: ...  # snapshot: invalid-explicit-override
    @bad_settable_property.setter
    def bad_settable_property(self, x: int) -> None: ...
    @lossy_decorator
    @override
    def lossy(self): ...  # snapshot: invalid-explicit-override
    @override
    @lossy_decorator
    def lossy2(self): ...  # snapshot: invalid-explicit-override
```

```snapshot
error[invalid-explicit-override]: Method `___reprrr__` is decorated with `@override` but does not override anything
  --> src/mdtest_snippet.pyi:98:9
   |
97 |     @override
   |     ---------
98 |     def ___reprrr__(self): ...  # snapshot: invalid-explicit-override
   |         ^^^^^^^^^^^
info: No `___reprrr__` definitions were found on any superclasses of `Invalid`


error[invalid-explicit-override]: Method `foo` is decorated with `@override` but does not override anything
   --> src/mdtest_snippet.pyi:101:9
    |
 99 |     @override
    |     ---------
100 |     @classmethod
101 |     def foo(self): ...  # snapshot: invalid-explicit-override
    |         ^^^
info: No `foo` definitions were found on any superclasses of `Invalid`


error[invalid-explicit-override]: Method `bar` is decorated with `@override` but does not override anything
   --> src/mdtest_snippet.pyi:104:9
    |
103 |     @override
    |     ---------
104 |     def bar(self): ...  # snapshot: invalid-explicit-override
    |         ^^^
info: No `bar` definitions were found on any superclasses of `Invalid`


error[invalid-explicit-override]: Method `baz` is decorated with `@override` but does not override anything
   --> src/mdtest_snippet.pyi:107:9
    |
106 |     @override
    |     ---------
107 |     def baz(): ...  # snapshot: invalid-explicit-override
    |         ^^^
info: No `baz` definitions were found on any superclasses of `Invalid`


error[invalid-explicit-override]: Method `eggs` is decorated with `@override` but does not override anything
   --> src/mdtest_snippet.pyi:110:9
    |
108 |     @override
    |     ---------
109 |     @staticmethod
110 |     def eggs(): ...  # snapshot: invalid-explicit-override
    |         ^^^^
info: No `eggs` definitions were found on any superclasses of `Invalid`


error[invalid-explicit-override]: Method `bad_property1` is decorated with `@override` but does not override anything
   --> src/mdtest_snippet.pyi:113:9
    |
112 |     @override
    |     ---------
113 |     def bad_property1(self) -> int: ...  # snapshot: invalid-explicit-override
    |         ^^^^^^^^^^^^^
info: No `bad_property1` definitions were found on any superclasses of `Invalid`


error[invalid-explicit-override]: Method `bad_property2` is decorated with `@override` but does not override anything
   --> src/mdtest_snippet.pyi:116:9
    |
114 |     @override
    |     ---------
115 |     @property
116 |     def bad_property2(self) -> int: ...  # snapshot: invalid-explicit-override
    |         ^^^^^^^^^^^^^
info: No `bad_property2` definitions were found on any superclasses of `Invalid`


error[invalid-explicit-override]: Method `bad_settable_property` is decorated with `@override` but does not override anything
   --> src/mdtest_snippet.pyi:119:9
    |
118 |     @override
    |     ---------
119 |     def bad_settable_property(self) -> int: ...  # snapshot: invalid-explicit-override
    |         ^^^^^^^^^^^^^^^^^^^^^
info: No `bad_settable_property` definitions were found on any superclasses of `Invalid`


error[invalid-explicit-override]: Method `lossy` is decorated with `@override` but does not override anything
   --> src/mdtest_snippet.pyi:124:9
    |
123 |     @override
    |     ---------
124 |     def lossy(self): ...  # snapshot: invalid-explicit-override
    |         ^^^^^
info: No `lossy` definitions were found on any superclasses of `Invalid`


error[invalid-explicit-override]: Method `lossy2` is decorated with `@override` but does not override anything
   --> src/mdtest_snippet.pyi:127:9
    |
125 |     @override
    |     ---------
126 |     @lossy_decorator
127 |     def lossy2(self): ...  # snapshot: invalid-explicit-override
    |         ^^^^^^
info: No `lossy2` definitions were found on any superclasses of `Invalid`
```

```pyi
# These members override an inherited name,
# but violate its Liskov contract.
class LiskovViolatingButNotOverrideViolating(Parent):
    @override
    @property
    def foo(self) -> int: ...  # snapshot: incompatible-property-override
    @override
    def my_property1(self) -> int: ...  # snapshot: incompatible-property-override

    # Class and static methods can override each other when "bound" signatures match,
    # but here, we deliberately add a new parameter to introduce a Liskov violation
    @staticmethod
    @override
    def class_method1(x: int) -> int: ...  # snapshot: incompatible-method-override
    @classmethod
    @override
    def static_method1(cls, x: int) -> int: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-property-override]: Invalid override of attribute `foo`
   --> src/mdtest_snippet.pyi:133:9
    |
133 |     def foo(self) -> int: ...  # snapshot: incompatible-property-override
    |         ^^^ Read type `int` is not assignable to inherited read type `() -> Unknown`
    |
   ::: src/mdtest_snippet.pyi:11:9
    |
 11 |     def foo(self): ...
    |         --- `Parent.foo` declared here


error[incompatible-property-override]: Invalid override of attribute `my_property1`
   --> src/mdtest_snippet.pyi:135:9
    |
135 |     def my_property1(self) -> int: ...  # snapshot: incompatible-property-override
    |         ^^^^^^^^^^^^ Read type `() -> int` is not assignable to inherited read type `int`
    |
   ::: src/mdtest_snippet.pyi:13:9
    |
 13 |     def my_property1(self) -> int: ...
    |         ------------ `Parent.my_property1` declared here


error[incompatible-method-override]: Invalid override of method `class_method1`
   --> src/mdtest_snippet.pyi:141:9
    |
141 |     def class_method1(x: int) -> int: ...  # snapshot: incompatible-method-override
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Parent.class_method1`
    |
   ::: src/mdtest_snippet.pyi:20:9
    |
 20 |     def class_method1(cls) -> int: ...
    |         ------------------------- `Parent.class_method1` defined here
info: `LiskovViolatingButNotOverrideViolating.class_method1` is a staticmethod but `Parent.class_method1` is a classmethod
info: unexpected extra parameter `x`
help: Parameter `x` must have a default value
info: This violates the Liskov Substitution Principle


error[incompatible-method-override]: Invalid override of method `static_method1`
   --> src/mdtest_snippet.pyi:144:9
    |
144 |     def static_method1(cls, x: int) -> int: ...  # snapshot: incompatible-method-override
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Parent.static_method1`
    |
   ::: src/mdtest_snippet.pyi:22:9
    |
 22 |     def static_method1() -> int: ...
    |         ----------------------- `Parent.static_method1` defined here
info: `LiskovViolatingButNotOverrideViolating.static_method1` is a classmethod but `Parent.static_method1` is a staticmethod
info: unexpected extra parameter `x`
help: Parameter `x` must have a default value
info: This violates the Liskov Substitution Principle
```

```pyi
# Diagnostic edge case: `override` is very far away from the method definition in the source code:

T = TypeVar("T")

def identity(x: T) -> T: ...

class Foo:
    @override
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    @identity
    def bar(self): ...  # snapshot: invalid-explicit-override
```

```snapshot
error[invalid-explicit-override]: Method `bar` is decorated with `@override` but does not override anything
   --> src/mdtest_snippet.pyi:171:9
    |
171 |     def bar(self): ...  # snapshot: invalid-explicit-override
    |         ^^^
    |
   ::: src/mdtest_snippet.pyi:152:5
    |
152 |     @override
    |     ---------
info: No `bar` definitions were found on any superclasses of `Foo`
```

## Constructor signature compatibility

Constructors can have different signatures from those on their superclasses. Decorating a
constructor with `@override` opts into signature compatibility checks, so it must accept every
argument combination accepted by the superclass constructor.

```pyi
from typing_extensions import override

class Parent:
    def __init__(self, value: int) -> None: ...
    def __new__(cls, value: int) -> Parent: ...

class Compatible(Parent):
    @override
    def __init__(self, value: int) -> None: ...
    @override
    def __new__(cls, value: int) -> Compatible: ...
```

Adding an optional parameter also preserves every call accepted by the parent:

```pyi
class Wider(Parent):
    @override
    def __init__(self, value: int, extra: int = 0) -> None: ...
    @override
    def __new__(cls, value: int, extra: int = 0) -> Wider: ...
```

Changing the parameter type from `int` to `str` is incompatible when the constructor is explicitly
marked as an override:

```pyi
class Incompatible(Parent):
    @override
    def __init__(self, value: str) -> None: ...  # error: [incompatible-method-override]
    @override
    def __new__(cls, value: str) -> Incompatible: ...  # error: [incompatible-method-override]
```

The same signatures are allowed without `@override`:

```pyi
class Undecorated(Parent):
    def __init__(self, value: str) -> None: ...
    def __new__(cls, value: str) -> Undecorated: ...
```

## Constructor overrides with `Self` parameters

`Self` is a type variable bounded by the class that defines the method. The parent's constructor
accepts any subtype of `Parent`, while each subclass narrows `other` to its own subtypes. These
overrides violate the Liskov substitution principle, with either an implicit or explicit `self`
annotation.

```pyi
from typing_extensions import Self, override

class Parent:
    def __init__(self, other: Self) -> None: ...

class ImplicitReceiver(Parent):
    @override
    # TODO: This should report `incompatible-method-override`. We incorrectly bind inherited
    # `Self` to the subclass. See https://github.com/astral-sh/ty/issues/2255 and
    # https://github.com/astral-sh/ty/issues/4133 for the related generic method subtyping gap.
    def __init__(self, other: Self) -> None: ...

class ExplicitReceiver(Parent):
    @override
    # TODO: This should report `incompatible-method-override`.
    def __init__(self: Self, other: Self) -> None: ...
```

A constructor that instead accepts an unrelated type is incompatible:

```pyi
class Incompatible(Parent):
    @override
    def __init__(self, other: int) -> None: ...  # error: [incompatible-method-override]
```

## Generic constructor overrides

Constructor compatibility uses the superclass's specialized type parameters. Return types are
covariant, so returning `Self` from the subclass is compatible with the parent's `Self` return type:

```toml
[environment]
python-version = "3.12"
```

```pyi
from typing_extensions import Self, override

class Parent[T]:
    def __new__(cls, value: T) -> Self: ...

class Compatible(Parent[int]):
    @override
    def __new__(cls, value: int) -> Self: ...

class Incompatible(Parent[int]):
    @override
    def __new__(cls, value: str) -> Self: ...  # error: [incompatible-method-override]
```

## Constructor overloads with specialized receivers

Only `__new__` overloads whose `cls` annotation accepts the subclass constrain a constructor
override. A subclass of `Parent[int]` does not need to accept arguments required only for
`Parent[str]`:

```toml
[environment]
python-version = "3.12"
```

```pyi
from typing_extensions import overload, override

class Parent[T]:
    @overload
    def __new__(cls: type[Parent[int]], value: int) -> Parent[int]: ...
    @overload
    def __new__(cls: type[Parent[str]], value: str) -> Parent[str]: ...

class IntChild(Parent[int]):
    @override
    def __new__(cls, value: int) -> IntChild: ...

class StrChild(Parent[str]):
    @override
    def __new__(cls, value: str) -> StrChild: ...
```

The override must still accept the arguments of the applicable overload:

```pyi
class Incompatible(Parent[int]):
    @override
    def __new__(cls, value: str) -> Incompatible: ...  # error: [incompatible-method-override]
```

## Decorated constructor overrides

A decorator can expose `__new__` as a `Callable`. Construction still supplies its `cls` parameter,
so override checking compares the remaining parameters:

```toml
[environment]
python-version = "3.12"
```

```pyi
from typing_extensions import Callable, Self, override

def preserve_signature[**P, R](function: Callable[P, R]) -> Callable[P, R]: ...

class Parent:
    @preserve_signature
    def __new__(cls, value: int) -> Self: ...

class Compatible(Parent):
    @override
    def __new__(cls, value: int) -> Self: ...

class Incompatible(Parent):
    @override
    def __new__(cls, value: str) -> Self: ...  # error: [incompatible-method-override]
```

## Constructor overrides with signature-changing decorators

An override must accept the parameters exposed by a decorator, even when they differ from the
original `__new__` signature. Here, the decorator changes `value` from `int` to `str` while
preserving the implicit `cls` parameter:

```toml
[environment]
python-version = "3.12"
```

```pyi
from typing_extensions import Callable, Self, override

def replace_parameter[C, R](function: Callable[[C, int], R]) -> Callable[[C, str], R]: ...

class Parent:
    @replace_parameter
    def __new__(cls, value: int) -> Self: ...

class Compatible(Parent):
    @override
    def __new__(cls, value: str) -> Self: ...

class Incompatible(Parent):
    @override
    def __new__(cls, value: int) -> Self: ...  # error: [incompatible-method-override]
```

## Overrides of callable-instance constructors

When `__new__` is a callable instance, its `__call__` method receives both the callable instance and
the class being constructed. Both receivers are supplied implicitly during construction, so
compatibility depends on the remaining arguments:

```pyi
from typing_extensions import override

class Factory:
    def __call__(self, cls: type[Parent], value: int) -> Parent: ...

class Parent:
    __new__ = Factory()

class Compatible(Parent):
    @override
    def __new__(cls, value: int) -> Compatible: ...

class Incompatible(Parent):
    @override
    def __new__(cls, value: str) -> Incompatible: ...  # error: [incompatible-method-override]
```

## Constructor overrides with callback-protocol decorators

A decorator can expose `__new__` as a callback protocol. As with a callable instance, override
checking binds the protocol's `__call__` receiver before binding the constructor's `cls` parameter:

```toml
[environment]
python-version = "3.12"
```

```pyi
from typing_extensions import Callable, Protocol, Self, override

class Callback[**P, R](Protocol):
    def __call__(self, *args: P.args, **kwargs: P.kwargs) -> R: ...

def preserve_signature[**P, R](function: Callable[P, R]) -> Callback[P, R]: ...

class Parent:
    @preserve_signature
    def __new__(cls, value: int) -> Self: ...

class Compatible(Parent):
    @override
    def __new__(cls, value: int) -> Self: ...

class Incompatible(Parent):
    @override
    def __new__(cls, value: str) -> Self: ...  # error: [incompatible-method-override]
```

## Overrides of classmethod constructors

Unlike the usual static `__new__`, a classmethod `__new__` receives the class twice: once from
descriptor binding and once from construction. A plain `__new__` override has only one implicit
receiver, but must accept the same explicit arguments:

```pyi
from typing_extensions import Self, override

class Parent:
    @classmethod
    def __new__(cls, constructed_class: type[Self], value: int) -> Self: ...

class Compatible(Parent):
    @override
    def __new__(cls, value: int) -> Self: ...

class Incompatible(Parent):
    @override
    def __new__(cls, value: str) -> Self: ...  # error: [incompatible-method-override]
```

The overriding constructor can also be a classmethod, with both receivers supplied implicitly:

```pyi
class CompatibleClassMethod(Parent):
    @classmethod
    @override
    def __new__(cls, constructed_class: type[Self], value: int) -> Self: ...

class IncompatibleClassMethod(Parent):
    @classmethod
    @override
    def __new__(cls, constructed_class: type[Self], value: str) -> Self: ...  # error: [incompatible-method-override]
```

## Overrides of decorated classmethod constructors

A signature-preserving decorator on a classmethod `__new__` does not change which overrides are
compatible. Both implicit receivers are class objects; the descriptor's `cls` is not an instance of
the subclass:

```toml
[environment]
python-version = "3.12"
```

```pyi
from typing_extensions import Callable, Self, override

def preserve_signature[**P, R](function: Callable[P, R]) -> Callable[P, R]: ...

class Parent:
    @classmethod
    @preserve_signature
    def __new__(cls: type[Parent], constructed_class: type[Parent], value: int) -> Parent: ...

class Compatible(Parent):
    @override
    def __new__(cls, value: int) -> Compatible: ...

class Incompatible(Parent):
    @override
    def __new__(cls, value: str) -> Incompatible: ...  # error: [incompatible-method-override]
```

`type[Self]` annotates each implicit class receiver, while the return `Self` denotes an instance.
Returning a subclass instance is compatible with the parent's covariant return type:

```pyi
class SelfParent:
    @classmethod
    @preserve_signature
    def __new__(cls: type[Self], constructed_class: type[Self], value: int) -> Self: ...

class SelfCompatible(SelfParent):
    @override
    def __new__(cls, value: int) -> Self: ...
```

## Overrides of generated `NamedTuple` constructors

A subclass can explicitly override a generated `NamedTuple` constructor with a compatible signature.
The override must still accept the field types declared on the named tuple:

```pyi
from typing_extensions import NamedTuple, Self, override

class Parent(NamedTuple):
    value: int

class Compatible(Parent):
    @override
    def __new__(cls, value: int) -> Self: ...

class Incompatible(Parent):
    @override
    def __new__(cls, value: str) -> Self: ...  # error: [incompatible-method-override]
```

## Overrides on functional `NamedTuple` bases

The functional `NamedTuple` form also generates a constructor from its declared fields. A compatible
override accepts those fields rather than the iterable accepted by `tuple.__new__`:

```pyi
from typing_extensions import NamedTuple, Self, override

Parent = NamedTuple("Parent", [("value", int)])

class Compatible(Parent):
    @override
    def __new__(cls, value: int) -> Self: ...

class Incompatible(Parent):
    @override
    def __new__(cls, value: str) -> Self: ...  # error: [incompatible-method-override] "Parent.__new__"
```

The named tuple doesn't define `handle`, so we check the override against `Mixin.handle`.

```pyi
class Mixin:
    def handle(self) -> int: ...

class Child(Parent, Mixin):
    @override
    def handle(self) -> str: ...  # error: [incompatible-method-override] "Mixin.handle"
```

## Constructor overrides with inherited incompatibilities

An undecorated constructor can change the parameters accepted by its parent. An explicit override in
a further subclass can preserve that new signature without also satisfying the older one:

```pyi
from typing_extensions import Self, override

class Grandparent:
    def __new__(cls, value: int) -> Self: ...

class Parent(Grandparent):
    def __new__(cls, value: str) -> Self: ...

class Child(Parent):
    @override
    def __new__(cls, value: str) -> Self: ...
```

## Constructor overrides checked against a grandparent

The immediate parent can accept every call while the grandparent still imposes a narrower
constructor signature. The diagnostic for the child names `Grandparent`, whose `int` argument the
override does not accept:

```pyi
from typing import Any
from typing_extensions import override

class Grandparent:
    def __init__(self, x: int) -> None: ...

class Parent(Grandparent):
    def __init__(self, *args: Any, **kwargs: Any) -> None: ...

class Child(Parent):
    @override
    def __init__(self, x: str) -> None: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `__init__`
  --> src/mdtest_snippet.pyi:12:9
   |
12 |     def __init__(self, x: str) -> None: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Grandparent.__init__`
   |
  ::: src/mdtest_snippet.pyi:5:9
   |
 5 |     def __init__(self, x: int) -> None: ...
   |         ------------------------------ `Grandparent.__init__` defined here
info: parameter `x` has an incompatible type: `int` is not assignable to `str`
info: This violates the Liskov Substitution Principle
```

## Constructor overrides with inherited `Self` returns

Returning `Parent` satisfies the inherited `Self` return annotation when constructing `Parent`.
Returning `Parent` from `Child` violates that annotation: it promises an instance of `Child`. The
parent's valid override does not exempt the child from this check:

```pyi
from typing_extensions import Self, override

class Grandparent:
    def __new__(cls) -> Self: ...

class Parent(Grandparent):
    def __new__(cls) -> Parent: ...

class Child(Parent):
    @override
    def __new__(cls) -> Parent: ...  # error: [incompatible-method-override]
```

## Wrapped classmethods with inherited `Self` incompatibilities

In the below example, `Parent.make` already violates `Grandparent.make`'s return contract: `Self`
means `Parent` when accessed on `Parent`, but the wrapped factory returns `Grandparent`.
`Child.make` preserves the parent's return type, so we do not report the inherited incompatibility
on `Child`.

```pyi
from typing_extensions import Self

class Grandparent:
    @classmethod
    def make(cls) -> Self: ...

class Factory:
    def __call__(self, cls: type[Grandparent]) -> Grandparent: ...

class Parent(Grandparent):
    make = classmethod(Factory())  # error: [incompatible-attribute-override]

class Child(Parent):
    @classmethod
    def make(cls) -> Grandparent: ...
```

## Missing `@override` decorator

```toml
[rules]
missing-override-decorator = "error"
```

This rule requires the `@override` decorator on any method that overrides a superclass member, with
the exception of `__init__`, `__new__`, `__init_subclass__`, or `__post_init__`.

```py
from abc import ABC, abstractmethod
from dataclasses import dataclass
from typing_extensions import Any, Protocol, overload, override

class Parent:
    attr = None

    def method(self) -> int:
        return 1

    @property
    def prop(self) -> int:
        return 1

    @classmethod
    def class_method(cls) -> int:
        return 1

    @staticmethod
    def static_method() -> int:
        return 1

    @overload
    def overloaded(self, value: int) -> int: ...
    @overload
    def overloaded(self, value: str) -> str: ...
    def overloaded(self, value: int | str) -> int | str:
        return value

class Child(Parent):
    def method(self) -> int:  # error: [missing-override-decorator]
        return 2

    @property
    def prop(self) -> int:  # error: [missing-override-decorator]
        return 2

    @classmethod
    def class_method(cls) -> int:  # error: [missing-override-decorator]
        return 2

    @staticmethod
    def static_method() -> int:  # error: [missing-override-decorator]
        return 2

class AttributeChild(Parent):
    def attr(self) -> None:  # error: [missing-override-decorator]
        pass

class OverloadChild(Parent):
    @overload
    def overloaded(self, value: int) -> int: ...
    @overload
    def overloaded(self, value: str) -> str: ...
    def overloaded(self, value: int | str) -> int | str:  # error: [missing-override-decorator]
        return value

# Implementing an interface-only protocol member requires `@override`.
class ProtocolInterface(Protocol):
    def method(self) -> int: ...

class ProtocolImplementation(ProtocolInterface):
    def method(self) -> int:  # error: [missing-override-decorator]
        return 1

# Implementing an abstract interface method requires `@override`.
class AbstractInterface(ABC):
    @abstractmethod
    def method(self) -> int: ...

class AbstractImplementation(AbstractInterface):
    def method(self) -> int:  # error: [missing-override-decorator]
        return 1

class ExplicitChild(Parent):
    @override
    def method(self) -> int:
        return 2

    @property
    @override
    def prop(self) -> int:
        return 2

    @override
    def attr(self) -> None:
        pass

    @overload
    def overloaded(self, value: int) -> int: ...
    @overload
    def overloaded(self, value: str) -> str: ...
    @override
    def overloaded(self, value: int | str) -> int | str:
        return value

class OverrideOnOverload(Parent):
    @overload
    @override
    def overloaded(self, value: int) -> int: ...  # error: [misplaced-overload-decorator]
    @overload
    def overloaded(self, value: str) -> str: ...
    def overloaded(self, value: int | str) -> int | str:  # error: [missing-override-decorator]
        return value

class OverrideOnImplementation(Parent):
    @overload
    def overloaded(self, value: int) -> int: ...
    @overload
    def overloaded(self, value: str) -> str: ...
    @override
    def overloaded(self, value: int | str) -> int | str:
        return value

class ConstructorParent:
    def __init__(self, value: int) -> None:
        pass

    def __new__(cls, value: int) -> "ConstructorParent":
        raise NotImplementedError

    def __init_subclass__(cls, value: int = 0) -> None:
        pass

    def __post_init__(self) -> None:
        pass

class ConstructorChild(ConstructorParent):
    def __init__(self, value: str) -> None:
        pass

    def __new__(cls, value: str) -> "ConstructorChild":
        raise NotImplementedError

    def __init_subclass__(cls, value: str = "") -> None:
        pass

    def __post_init__(self) -> None:
        pass

# Overrides of ty-generated dataclass members require `@override`, except for constructor-like
# methods.
@dataclass(order=True)
class DataClassParent:
    field: int

class DataClassChild(DataClassParent):  # error: [subclass-of-dataclass-with-order]
    def __init__(self, field: str) -> None:
        self.field = 1

    def __lt__(self, other: DataClassParent) -> bool:  # error: [missing-override-decorator]
        return True

class DynamicParent(Any): ...

class DynamicChild(DynamicParent):
    def method(self) -> int:
        return 1

class SameFilePropertyParent:
    @property
    def prop(self) -> int:
        return 1

class SameFilePropertyChild(SameFilePropertyParent):
    @SameFilePropertyParent.prop.deleter
    def prop(self) -> None:  # error: [missing-override-decorator]
        pass
```

`base_property.py`:

```py
# This padding makes the inherited getter's AST index larger than the entire child module's AST,
# so attempting to resolve the getter in the (incorrect) context of the child module will induce a panic.
# This reproduces the bug reported in astral-sh/ty#3653.
_padding = (
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
)

class BaseProperty:
    @property
    def prop(self) -> int:
        return 1

    def method(self) -> int:
        return 1
```

`property_setter.py`:

```py
from typing_extensions import Callable, TypeVar, override

from base_property import BaseProperty

_T = TypeVar("_T")

def wrap(f: _T) -> Callable[[object], _T]:
    return lambda _: f

def coinflip() -> bool:
    return True

class MissingOverride(BaseProperty):
    @BaseProperty.prop.setter
    def prop(self, value: int) -> None:  # error: [missing-override-decorator]
        pass

class InvalidExplicitOverride:
    @BaseProperty.prop.setter
    @override
    def prop(self, value: int) -> None:  # error: [invalid-explicit-override]
        pass

class WrappedMethod(BaseProperty):
    @wrap(BaseProperty.method)
    def method(self) -> int:  # error: [missing-override-decorator]
        return 2

class WrappedInvalidExplicitOverride:
    @wrap(BaseProperty.method)
    @override
    def method(self) -> int:  # error: [invalid-explicit-override]
        return 2

class WrappedMethodWithOverrideBranch(BaseProperty):
    if coinflip():
        @wrap(BaseProperty.method)
        def method(self) -> int:  # error: [missing-override-decorator]
            return 2

    else:
        @override
        def method(self) -> int:
            return 3

class ConditionalMethods(BaseProperty):
    if coinflip():
        def method(self) -> int:  # error: [missing-override-decorator]
            return 2

    else:
        def method(self) -> int:  # error: [missing-override-decorator]
            return 3

class WrappedInvalidExplicitOverrideWithUndecoratedBranch:
    if coinflip():
        @wrap(BaseProperty.method)
        @override
        def method(self) -> int:  # error: [invalid-explicit-override]
            return 2

    else:
        def method(self) -> int:
            return 3
```

`stub.pyi`:

```pyi
from abc import ABC, abstractmethod
from typing_extensions import Protocol, overload, override

class StubParent:
    @overload
    def method(self, value: int) -> int: ...
    @overload
    def method(self, value: str) -> str: ...

class StubChild(StubParent):
    @overload
    def method(self, value: int) -> int: ...  # error: [missing-override-decorator]
    @overload
    def method(self, value: str) -> str: ...

class ExplicitStubChild(StubParent):
    @overload
    @override
    def method(self, value: int) -> int: ...
    @overload
    def method(self, value: str) -> str: ...

class OverrideOnSecondOverload(StubParent):
    @overload
    def method(self, value: int) -> int: ...  # error: [missing-override-decorator]
    @overload
    @override
    def method(self, value: str) -> str: ...  # error: [misplaced-overload-decorator]

class OverrideOnFirstOverload(StubParent):
    @overload
    @override
    def method(self, value: int) -> int: ...
    @overload
    def method(self, value: str) -> str: ...

# With an overload implementation, `@override` belongs on the implementation, including in stubs.
class OverrideOnStubImplementation(StubParent):
    @overload
    def method(self, value: int) -> int: ...
    @overload
    def method(self, value: str) -> str: ...
    @override
    def method(self, value: int | str) -> int | str: ...  # ok

class MissingOverrideOnStubImplementation(StubParent):
    @overload
    def method(self, value: int) -> int: ...
    @overload
    def method(self, value: str) -> str: ...
    def method(self, value: int | str) -> int | str: ...  # error: [missing-override-decorator]

class OverrideOnStubOverloadWithImplementation(StubParent):
    @overload
    @override
    def method(self, value: int) -> int: ...  # error: [misplaced-overload-decorator]
    @overload
    def method(self, value: str) -> str: ...
    def method(self, value: int | str) -> int | str: ...  # error: [missing-override-decorator]

class StubProtocolInterface(Protocol):
    def method(self) -> int: ...

class StubProtocolImplementation(StubProtocolInterface):
    def method(self) -> int: ...  # error: [missing-override-decorator]

class StubAbstractInterface(ABC):
    @abstractmethod
    def method(self) -> int: ...

class StubAbstractImplementation(StubAbstractInterface):
    def method(self) -> int: ...  # error: [missing-override-decorator]
```

## Missing `@override` decorator on property accessors

We report missing decorators on all property accessors together, even though the accessors share a
name.

```toml
[rules]
missing-override-decorator = "error"
```

```py
from typing_extensions import override

class Parent:
    attr: int

class Child(Parent):
    @property
    def attr(self) -> int:  # error: [missing-override-decorator]
        return 1

    @attr.setter
    def attr(self, value: int) -> None:  # error: [missing-override-decorator]
        pass

    @attr.deleter
    def attr(self) -> None:  # error: [missing-override-decorator]
        pass
```

Decorating or suppressing one accessor does not hide diagnostics on the others.

```py
class PartiallyDecorated(Parent):
    @property
    @override
    def attr(self) -> int:  # ok
        return 1

    @attr.setter
    def attr(self, value: int) -> None:  # error: [missing-override-decorator]
        pass

    @attr.deleter
    def attr(self) -> None:  # ty: ignore[missing-override-decorator]
        pass
```

## Missing `@override` decorator on Python 3.11

```toml
[environment]
python-version = "3.11"

[rules]
missing-override-decorator = "error"
```

```py
from typing_extensions import override

class Parent:
    def method(self) -> None: ...

class Child(Parent):
    def method(self) -> None: ...  # snapshot: missing-override-decorator

class ExplicitChild(Parent):
    @override
    def method(self) -> None: ...
```

```snapshot
error[missing-override-decorator]: Method `method` overrides `Parent.method` but is not decorated with `@override`
 --> src/mdtest_snippet.py:7:9
  |
4 |     def method(self) -> None: ...
  |         ------ `Parent.method` defined here
5 |
6 | class Child(Parent):
7 |     def method(self) -> None: ...  # snapshot: missing-override-decorator
  |         ^^^^^^
info: Decorate the method with `@typing_extensions.override` to make the override explicit
```

## Missing `@override` decorator on Python 3.12

```toml
[environment]
python-version = "3.12"

[rules]
missing-override-decorator = "error"
```

```py
from typing import override

class Parent:
    def method(self) -> None: ...

class Child(Parent):
    def method(self) -> None: ...  # snapshot: missing-override-decorator

class ExplicitChild(Parent):
    @override
    def method(self) -> None: ...
```

```snapshot
error[missing-override-decorator]: Method `method` overrides `Parent.method` but is not decorated with `@override`
 --> src/mdtest_snippet.py:7:9
  |
4 |     def method(self) -> None: ...
  |         ------ `Parent.method` defined here
5 |
6 | class Child(Parent):
7 |     def method(self) -> None: ...  # snapshot: missing-override-decorator
  |         ^^^^^^
info: Decorate the method with `@typing.override` to make the override explicit
```

## Possibly-unbound definitions

```py
from typing_extensions import override

def coinflip() -> bool:
    return False

class Parent:
    if coinflip():
        def method1(self) -> None: ...
        def method2(self) -> None: ...

    if coinflip():
        def method3(self) -> None: ...
        def method4(self) -> None: ...

    else:
        def method3(self) -> None: ...
        def method4(self) -> None: ...

    def method5(self) -> None: ...
    def method6(self) -> None: ...

class Child(Parent):
    @override
    def method1(self) -> None: ...
    @override
    def method2(self) -> None: ...

    if coinflip():
        @override
        def method3(self) -> None: ...

    if coinflip():
        @override
        def method4(self) -> None: ...

    else:
        @override
        def method4(self) -> None: ...

    if coinflip():
        @override
        def method5(self) -> None: ...

    if coinflip():
        @override
        def method6(self) -> None: ...

    else:
        @override
        def method6(self) -> None: ...

    if coinflip():
        @override
        def method7(self) -> None: ...  # error: [invalid-explicit-override]

    if coinflip():
        @override
        def method8(self) -> None: ...  # error: [invalid-explicit-override]

    else:
        @override
        def method8(self) -> None: ...
```

## Multiple reachable definitions, only one of which is decorated with `@override`

The diagnostic should point to the first definition decorated with `@override`, which may not
necessarily be the first definition of the symbol overall:

`runtime.py`:

```py
from typing_extensions import override, overload

def coinflip() -> bool:
    return True

class Foo:
    if coinflip():
        def method(self, x): ...

    elif coinflip():
        @overload
        def method(self, x: str) -> str: ...
        @overload
        def method(self, x: int) -> int: ...
        @override
        def method(self, x: str | int) -> str | int:  # error: [invalid-explicit-override]
            return x

    elif coinflip():
        @override
        def method(self, x): ...
```

stub.pyi\`:

```pyi
from typing_extensions import override, overload

def coinflip() -> bool:
    return True

class Foo:
    if coinflip():
        def method(self, x): ...

    elif coinflip():
        @overload
        @override
        def method(self, x: str) -> str: ...  # error: [invalid-explicit-override]
        @overload
        def method(self, x: int) -> int: ...

    if coinflip():
        def method2(self, x): ...

    elif coinflip():
        @overload
        @override
        def method2(self, x: str) -> str: ...  # error: [invalid-explicit-override]
        @overload
        def method2(self, x: int) -> int: ...

    else:
        @override
        def method2(self, x): ...
```

## Definitions in statically known branches

```toml
[environment]
python-version = "3.10"
```

```py
import sys
from typing_extensions import override, overload

class Parent:
    if sys.version_info >= (3, 10):
        def foo(self) -> None: ...
        def foooo(self) -> None: ...

    else:
        def bar(self) -> None: ...
        def baz(self) -> None: ...
        def spam(self) -> None: ...

class Child(Parent):
    @override
    def foo(self) -> None: ...

    # The declaration on `Parent` is not reachable,
    # so this is an error
    @override
    def bar(self) -> None: ...  # error: [invalid-explicit-override]

    if sys.version_info >= (3, 10):
        @override
        def foooo(self) -> None: ...
        @override
        def baz(self) -> None: ...  # error: [invalid-explicit-override]

    else:
        # This doesn't override any reachable definitions,
        # but the subclass definition also isn't a reachable definition
        # from the end of the scope with the given configuration,
        # so it's not flagged
        @override
        def foooo(self) -> None: ...
        @override
        def spam(self) -> None: ...
```

## Overloads

The typing spec states that for an overloaded method, `@override` should only be applied to the
implementation function. However, we nonetheless respect the decorator in this situation, even
though we may also emit `misplaced-overload-decorator` on these methods.

```py
from typing_extensions import Any, Callable, override, overload

def lossy_decorator(fn: Callable[..., Any]) -> Callable[..., Any]:
    return fn

class Spam:
    @overload
    def foo(self, x: str) -> str: ...
    @overload
    def foo(self, x: int) -> int: ...
    @override
    def foo(self, x: str | int) -> str | int:  # error: [invalid-explicit-override]
        return x

    @overload
    @override
    # error: [misplaced-overload-decorator] "`@override` decorator should be applied only to the overload implementation"
    def bar(self, x: str) -> str: ...
    @overload
    @override
    # error: [misplaced-overload-decorator] "`@override` decorator should be applied only to the overload implementation"
    def bar(self, x: int) -> int: ...
    @override
    # error: [invalid-explicit-override]
    def bar(self, x: str | int) -> str | int:
        return x

    @overload
    @override
    # error: [misplaced-overload-decorator] "`@override` decorator should be applied only to the overload implementation"
    def baz(self, x: str) -> str: ...
    @overload
    def baz(self, x: int) -> int: ...
    # error: [invalid-explicit-override]
    def baz(self, x: str | int) -> str | int:
        return x

    @overload
    @override
    # error: [misplaced-overload-decorator] "`@override` decorator should be applied only to the overload implementation"
    def quux(self, x: str) -> str: ...
    @overload
    def quux(self, x: int) -> int: ...
    @lossy_decorator
    # error: [invalid-explicit-override]
    def quux(self, x: str | int) -> str | int:
        return x
```

Without an implementation, `@override` should be applied to the first overload. Even if it isn't, we
emit `invalid-explicit-override` diagnostics on the first overload. When an implementation is
present, the diagnostic points to it, including in stub files.

`module.pyi`:

```pyi
from typing_extensions import override, overload

class Spam:
    @overload
    def foo(self, x: str) -> str: ...  # error: [invalid-explicit-override]
    @overload
    @override
    # error: [misplaced-overload-decorator]  "`@override` decorator should be applied only to the first overload"
    def foo(self, x: int) -> int: ...
    @overload
    @override
    def bar(self, x: str) -> str: ...  # error: [invalid-explicit-override]
    @overload
    @override
    # error: [misplaced-overload-decorator]  "`@override` decorator should be applied only to the first overload"
    def bar(self, x: int) -> int: ...
    @overload
    @override
    def baz(self, x: str) -> str: ...  # error: [invalid-explicit-override]
    @overload
    def baz(self, x: int) -> int: ...
    @overload
    def quux(self, x: str) -> str: ...
    @overload
    def quux(self, x: int) -> int: ...
    @override
    def quux(self, x: str | int) -> str | int: ...  # error: [invalid-explicit-override]
```

## Overloads in statically-known branches in stub files

```toml
[environment]
python-version = "3.10"
```

```pyi
import sys
from typing_extensions import overload, override

class Foo:
    if sys.version_info >= (3, 10):
        @overload
        @override
        def method(self, x: int) -> int: ...  # error: [invalid-explicit-override]

    else:
        @overload
        def method(self, x: int) -> int: ...
    @overload
    def method(self, x: str) -> str: ...

    if sys.version_info >= (3, 10):
        @overload
        def method2(self, x: int) -> int: ...

    else:
        @overload
        @override
        def method2(self, x: int) -> int: ...
    @overload
    def method2(self, x: str) -> str: ...
```

## Classes inheriting from `Any`

```py
from typing_extensions import Any, override
from does_not_exist import SomethingUnknown  # error: [import-not-found]

class Parent1(Any): ...
class Parent2(SomethingUnknown): ...

class Child1(Parent1):
    @override
    def bar(self): ...  # fine

class Child2(Parent2):
    @override
    def bar(self): ...  # fine
```

## Override of a synthesized method

```pyi
from typing_extensions import NamedTuple, TypedDict, override, Any, Self
from dataclasses import dataclass

@dataclass(order=True)
class ParentDataclass:
    x: int

class Child(ParentDataclass):  # error: [subclass-of-dataclass-with-order]
    @override
    def __lt__(self, other: ParentDataclass) -> bool: ...  # fine

class MyNamedTuple(NamedTuple):
    x: int

    @override
    # error: [invalid-named-tuple] "Cannot overwrite NamedTuple attribute `_asdict`"
    def _asdict(self, /) -> dict[str, Any]: ...

class MyNamedTupleParent(NamedTuple):
    x: int

class MyNamedTupleChild(MyNamedTupleParent):
    @override
    def _asdict(self, /) -> dict[str, Any]: ...  # fine

class MyTypedDict(TypedDict):
    x: int

    # error: [invalid-typed-dict-statement] "TypedDict class cannot have methods"
    @override
    def copy(self) -> Self: ...

class Grandparent(Any): ...

class Parent(Grandparent, NamedTuple):  # error: [invalid-named-tuple]
    x: int

class Child(Parent):
    @override
    def foo(self): ...  # fine because `Any` is in the MRO
```

## Looking for different kinds of overrides on the same base

A subclass can override a method, an attribute annotated on the receiver, and a generated
constructor on the same base. A new name still has no override target.

```py
from dataclasses import dataclass
from typing_extensions import override

@dataclass
class Base:
    x: int

    def configure(self) -> None:
        self.flag: int = 0

    def method(self) -> int:
        return 0

class Intermediate(Base):
    pass

class Child(Intermediate):
    new_field: int
    flag: str  # error: [incompatible-attribute-override]

    @override
    def method(self) -> str:  # error: [incompatible-method-override]
        return "bad"

    @override
    def __init__(self, x: int) -> None:
        super().__init__(x)

    @override
    def missing(self) -> int:  # error: [invalid-explicit-override]
        return 42
```

## Overriding `Mapping.get`

A subclass can restrict `get` to the mapping's declared key type.

```py
from collections.abc import Mapping
from typing import Any

class Settings(Mapping[str, Any]):
    def get(self, key: str, default: Any = None) -> Any:
        return super().get(key, default)
```

## Overloaded methods with explicit receiver annotations

When checking an override, overloads with explicit receiver annotations only need to be considered
if the receiver can be an instance of the subclass. For example, `Child` cannot also be an instance
of the unrelated `@final` class `Restricted`, so the `Restricted`-specific overload does not
constrain `Child.method`.

```toml
[environment]
python-version = "3.13"
```

```py
from __future__ import annotations

from collections.abc import Iterable, Iterator, MutableMapping
from typing import Protocol, TypeVar, final, overload

class Base:
    @overload
    def method(self: Restricted, extra: str) -> None: ...
    @overload
    def method(self) -> None: ...
    def method(self, extra: str = "") -> None: ...

@final
class Restricted(Base): ...

class Child(Base):
    def method(self) -> None: ...

# Regression test for https://github.com/astral-sh/ty/issues/2612: the
# `LiteralString`-specific overload of `str.__iter__` does not constrain a
# method override on a user-defined `str` subclass.
class MyStr(str):
    def __iter__(self) -> Iterator[str]:
        raise NotImplementedError

# Regression test for https://github.com/astral-sh/ty/issues/2693: the
# receiver-specific overloads of `MutableMapping.update` that use protocols
# should not cause a false-positive Liskov violation.
KT = TypeVar("KT")
VT = TypeVar("VT")
VT_co = TypeVar("VT_co", covariant=True)

class Maplike(Protocol[KT, VT_co]):
    def keys(self) -> Iterable[KT]: ...
    def __getitem__(self, key: KT, /) -> VT_co: ...

MapOrItems = Maplike[KT, VT] | Iterable[tuple[KT, VT]]

class MyMapping(MutableMapping[KT, VT]):
    def __getitem__(self, key: KT) -> VT:
        raise NotImplementedError
    def __setitem__(self, key: KT, value: VT) -> None: ...
    def __delitem__(self, key: KT) -> None: ...
    def __iter__(self) -> Iterator[KT]:
        raise NotImplementedError
    def __len__(self) -> int:
        raise NotImplementedError
    def update(self, arg: MapOrItems[KT, VT] = (), /, **kw: VT) -> None: ...
```

The `DeferredChild1`-specific overload applies on that subclass, so its override cannot remove the
`extra` parameter:

```py
class DeferredBase:
    @overload
    def method(self) -> None: ...
    @overload
    def method(self: DeferredChild1, extra: str) -> None: ...
    def method(self, extra: str = "") -> None: ...

class DeferredChild1(DeferredBase):
    def method(self) -> None: ...  # error: [incompatible-method-override]

# TODO: A strict Liskov check would emit an `incompatible-method-override`
# diagnostic here too. A subclass could inherit from both `DeferredChild1`
# and `DeferredChild2`, making the receiver-specific overload applicable.
class DeferredChild2(DeferredBase):
    def method(self) -> None: ...
```
