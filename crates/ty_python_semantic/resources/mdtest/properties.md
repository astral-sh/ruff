# Properties

`property` is a built-in class in Python that can be used to model class attributes with custom
getters, setters, and deleters.

## Basic getter

`property` is typically used as a decorator on a getter method. It turns the method into a property
object. When accessing the property on an instance, the descriptor protocol is invoked, which calls
the getter method:

```py
class C:
    @property
    def my_property(self) -> int:
        return 1

reveal_type(C().my_property)  # revealed: int
```

When a property is accessed on the class directly, the descriptor protocol is also invoked, but
`property.__get__` simply returns itself in this case (when `instance` is `None`):

```py
reveal_type(C.my_property)  # revealed: property
```

## Getter and setter

A property can also have a setter method, which is used to set the value of the property. The setter
method is defined using the `@<property_name>.setter` decorator. The setter method takes the value
to be set as an argument.

```py
class C:
    @property
    def my_property(self) -> int:
        return 1

    @my_property.setter
    def my_property(self, value: int) -> None:
        pass

c = C()
reveal_type(c.my_property)  # revealed: int
c.my_property = 2

# error: [invalid-assignment]
c.my_property = "a"
```

## Property subclasses

A subclass that inherits the built-in property implementation retains both its nominal type and its
accessors. Adding a setter does not discard the getter's return type.

```py
class CustomProperty(property):
    def description(self) -> str:
        return "custom"

class C:
    @CustomProperty
    def value(self) -> int:
        return 1

    @value.setter
    def value(self, value: str) -> None:
        pass

reveal_type(C.value)  # revealed: CustomProperty
reveal_type(C.value.description())  # revealed: str
reveal_type(C().value)  # revealed: int
C().value = "new"
C().value = 1  # error: [invalid-assignment]
```

## Replacing subclass accessors

Direct construction and each accessor decorator preserve the subclass. Replacing one accessor also
preserves the other accessors.

```py
class CustomProperty(property): ...

def get_value(obj: object) -> int:
    return 1

def set_value(obj: object, value: str) -> None:
    pass

def delete_value(obj: object) -> None:
    pass

def get_text(obj: object) -> str:
    return "value"

original = CustomProperty(get_value)
updated = original.setter(set_value).deleter(delete_value).getter(get_text)
reveal_type(original)  # revealed: CustomProperty
reveal_type(updated)  # revealed: CustomProperty
reveal_type(original.fget)  # revealed: def get_value(obj: object) -> int
reveal_type(updated.fget)  # revealed: def get_text(obj: object) -> str
reveal_type(updated.fset)  # revealed: def set_value(obj: object, value: str) -> None
reveal_type(updated.fdel)  # revealed: def delete_value(obj: object) -> None

class C:
    before = original
    after = updated

reveal_type(C.before)  # revealed: CustomProperty
reveal_type(C().before)  # revealed: int
reveal_type(C().after)  # revealed: str
reveal_type(updated.__get__(C(), C))  # revealed: str
reveal_type(type(updated).__get__(updated, C(), C))  # revealed: str
C().after = "new"
C().after = 1  # error: [invalid-assignment]
del C().after
```

## Generic property subclasses

The nominal class specialization is retained when an accessor is replaced.

```py
from typing import Generic, TypeVar

T = TypeVar("T")

class CustomProperty(property, Generic[T]):
    metadata: T

def get_value(obj: object) -> int:
    return 1

def set_value(obj: object, value: str) -> None:
    pass

descriptor = CustomProperty[bytes](get_value).setter(set_value)
reveal_type(descriptor)  # revealed: CustomProperty[bytes]
reveal_type(descriptor.metadata)  # revealed: bytes
```

Specializing the class that owns the property also specializes the descriptor's nominal type.

```py
class Owner(Generic[T]):
    value = CustomProperty[T](get_value)

reveal_type(Owner[str].value)  # revealed: CustomProperty[str]
reveal_type(Owner[str].value.metadata)  # revealed: str
reveal_type(Owner[str]().value)  # revealed: int
```

## Overridden property accessor methods

A subclass can replace an accessor-copy method. Its declared return type takes precedence over the
built-in copy behavior.

```py
from typing import Any, Callable

class ReplacementProperty(property): ...

class CustomProperty(property):
    def setter(self, fset: Callable[[Any, Any], None], /) -> ReplacementProperty:
        return ReplacementProperty()

def set_value(obj: object, value: str) -> None:
    pass

reveal_type(CustomProperty().setter(set_value))  # revealed: ReplacementProperty
```

## Overridden property descriptor methods

Subclasses that change the descriptor protocol are checked as ordinary descriptors. Their `__get__`
annotations must not be replaced with the stored getter's return type.

```py
from typing import overload
from typing_extensions import Self

def get_value(obj: object) -> int:
    return 1

class CustomGetter(property):
    @overload
    def __get__(self, instance: None, owner: type, /) -> Self: ...
    @overload
    def __get__(self, instance: object, owner: type | None = None, /) -> str: ...
    def __get__(self, instance: object, owner: type | None = None, /) -> Self | str:
        return self if instance is None else "custom"

class C:
    value = CustomGetter(get_value)

reveal_type(C.value)  # revealed: CustomGetter
reveal_type(C().value)  # revealed: str
```

## Overridden accessor attributes

A subclass may hide an accessor attribute without changing the getter that the descriptor calls. The
stored callable must not replace that explicitly defined attribute.

```py
class HiddenGetter(property):
    fget: None = None  # error: [incompatible-mutable-override]

def get_value(obj: object) -> int:
    return 1

descriptor = HiddenGetter(get_value)
reveal_type(descriptor.fget)  # revealed: None
```

## Custom property constructors

A custom initializer can give its arguments a different meaning. We must not interpret those
arguments as the built-in getter, setter, and deleter parameters.

```py
from typing import Any, Callable

class CustomProperty(property):
    def __init__(self, description: str, getter: Callable[[Any], Any]) -> None:
        super().__init__(getter)

def get_value(obj: object) -> int:
    return 1

descriptor = CustomProperty("value", get_value)
reveal_type(descriptor)  # revealed: CustomProperty

class C:
    value = descriptor

reveal_type(C.value)  # revealed: CustomProperty
reveal_type(C().value)  # revealed: Unknown
```

## Property subclass truthiness

Tracking the accessors does not make a subclass with a custom `__bool__` unconditionally truthy.

```py
from typing import Literal

class FalsyProperty(property):
    def __bool__(self) -> Literal[False]:
        return False

reveal_type(bool(FalsyProperty()))  # revealed: Literal[False]
```

## Properties returning `Self`

A property that returns `Self` refers to an instance of the class:

```py
from typing_extensions import Self

class Path:
    @property
    def parent(self) -> Self:
        raise NotImplementedError

reveal_type(Path().parent)  # revealed: Path

class RelativePath(Path): ...

reveal_type(RelativePath().parent)  # revealed: RelativePath
```

This also works when a setter is defined:

```py
class Node:
    @property
    def parent(self) -> Self:
        raise NotImplementedError

    @parent.setter
    def parent(self, value: Self) -> None:
        pass

root = Node()
child = Node()
child.parent = root

reveal_type(child.parent)  # revealed: Node
```

## `property.getter`

`property.getter` can be used to overwrite the getter method of a property. This does not overwrite
the existing setter:

```py
class C:
    @property
    def my_property(self) -> int:
        return 1

    @my_property.setter
    def my_property(self, value: int) -> None:
        pass

    @my_property.getter
    def my_property(self) -> str:
        return "a"

c = C()
reveal_type(c.my_property)  # revealed: str
c.my_property = 2

# error: [invalid-assignment]
c.my_property = "b"
```

## `property.deleter`

We support `property.deleter`, and it preserves the getter and setter:

```py
class C:
    @property
    def my_property(self) -> int:
        return 1

    @my_property.setter
    def my_property(self, value: int) -> None:
        pass

    @my_property.deleter
    def my_property(self) -> None:
        pass

c = C()
reveal_type(c.my_property)  # revealed: int
del c.my_property
c.my_property = 2
# error: [invalid-assignment]
c.my_property = "a"
```

Direct `property.__set__` and `property.__delete__` calls return `None` for ordinary accessors, but
preserve `Never`/`NoReturn` for typed non-returning accessors:

```py
from typing import Any, NoReturn, cast

def raw_setter(obj: object, value: object) -> int:
    return 1

def raw_deleter(obj: object) -> int:
    return 1

prop = property(fset=cast(Any, raw_setter), fdel=cast(Any, raw_deleter))
reveal_type(prop.__set__(object(), object()))  # revealed: None
reveal_type(property.__set__(prop, object(), object()))  # revealed: None
reveal_type(prop.__delete__(object()))  # revealed: None
reveal_type(property.__delete__(prop, object()))  # revealed: None

class NoReturnSetterAndDeleter:
    @property
    def x(self) -> int:
        return 1

    @x.setter
    def x(self, value: int) -> NoReturn:
        raise RuntimeError

    @x.deleter
    def x(self) -> NoReturn:
        raise RuntimeError

def direct_set() -> None:
    reveal_type(NoReturnSetterAndDeleter.x.__set__(NoReturnSetterAndDeleter(), 1))  # revealed: Never

def direct_set_unbound() -> None:
    cls = NoReturnSetterAndDeleter
    reveal_type(type(cls.x).__set__(cls.x, cls(), 1))  # revealed: Never

def direct_delete() -> None:
    reveal_type(NoReturnSetterAndDeleter.x.__delete__(NoReturnSetterAndDeleter()))  # revealed: Never

def direct_delete_unbound() -> None:
    cls = NoReturnSetterAndDeleter
    reveal_type(type(cls.x).__delete__(cls.x, cls()))  # revealed: Never
```

## Conditional redefinition in class body

Distinct property definitions in statically unknown class-body branches should remain distinct, the
same way methods do:

```py
from random import random

class Baz:
    if random():
        def method(self) -> int:
            return 42

        @property
        def prop(self) -> int:
            return 42

    else:
        def method(self) -> str:
            return "hello"

        @property
        def prop(self) -> str:
            return "hello"

baz = Baz()
reveal_type(baz.prop)  # revealed: int | str
reveal_type(baz.method())  # revealed: int | str
```

## Failure cases

### Attempting to write to a read-only property

When attempting to write to a read-only property, we emit an error:

```py
class C:
    @property
    def attr(self) -> int:
        return 1

c = C()

# error: [invalid-assignment]
c.attr = 2
```

### Attempting to read a write-only property

When attempting to read a write-only property, we emit an error:

```py
class C:
    def attr_setter(self, value: int) -> None:
        pass
    attr = property(fset=attr_setter)

c = C()
c.attr = 1

reveal_type(C.attr)  # revealed: property

# error: [not-callable] "property has no getter"
C.attr.__get__(c, C)
# error: [not-callable] "property has no getter"
type(C.attr).__get__(C.attr, c, C)

# error: [invalid-attribute-access] "Cannot read property `attr` on object of type `C` because it has no getter"
reveal_type(c.attr)  # revealed: Never
```

### Attempting to call a getter with an incompatible instance

Explicit bound and unbound `property.__get__` calls preserve the getter's receiver error and return
type. For the unbound call, the reported argument is the instance rather than the property itself.

```py
class C:
    @property
    def attr(self) -> int:
        return 1

# error: [invalid-argument-type] "Argument to function `C.attr` is incorrect: Expected `C`"
reveal_type(C.attr.__get__("wrong", C))  # revealed: int

# error: [invalid-argument-type] "Argument to function `C.attr` is incorrect: Expected `C`"
reveal_type(property.__get__(C.attr, "wrong", C))  # revealed: int
```

Reusing the property on another class preserves the descriptor on class access. Reading it on an
instance still checks the original getter's receiver.

```py
class Other:
    attr = C.attr

reveal_type(Other.attr)  # revealed: property
# error: [invalid-attribute-access] "Expected `C`, found `Other`"
reveal_type(Other().attr)  # revealed: int
```

### Non-returning setter

```py
from typing import NoReturn

class NoReturnSetter:
    @property
    def x(self) -> int:
        return 1

    @x.setter
    def x(self, value: int) -> NoReturn:
        raise RuntimeError

no_return_setter = NoReturnSetter()
# error: [invalid-assignment] "Cannot assign to attribute `x` on type `NoReturnSetter` whose `__set__` method returns `Never`/`NoReturn`"
no_return_setter.x = 1
```

### Wrong setter signature

```py
class C:
    @property
    def attr(self) -> int:
        return 1
    # error: [invalid-argument-type] "Argument to bound method `property.setter` is incorrect: Expected `(Any, Any, /) -> None`, found `def attr(self) -> None`"
    @attr.setter
    def attr(self) -> None:
        pass
```

### Wrong getter signature

```py
class C:
    # error: [invalid-argument-type] "Argument to class `property` is incorrect: Expected `((Any, /) -> Any) | None`, found `def attr(self, x: int) -> int`"
    @property
    def attr(self, x: int) -> int:
        return 1
```

### Deleting a read-only property

```py
class C:
    @property
    def attr(self) -> int:
        return 1

c = C()
del c.attr  # snapshot
```

```snapshot
error[invalid-assignment]: Cannot delete read-only property `attr` on object of type `C`
 --> src/mdtest_snippet.py:7:5
  |
7 | del c.attr  # snapshot
  |     ^^^^^^ Attempted deletion of `C.attr` here
  |
 ::: src/mdtest_snippet.py:3:9
  |
3 |     def attr(self) -> int:
  |         ---- Property `C.attr` defined here with no deleter
```

## Limitations

### Manually constructed property

Properties can also be constructed manually using the `property` class. We support this:

```py
class C:
    def attr_getter(self) -> int:
        return 1
    attr = property(attr_getter)

c = C()
reveal_type(c.attr)  # revealed: int
```

If we try to declare `attr` as `property`, we fail to understand the property, since the `property`
declaration shadows the more precise type that we infer for `property(attr_getter)` (which includes
the actual information about the getter).

```py
class C:
    def attr_getter(self) -> int:
        return 1
    attr: property = property(attr_getter)

c = C()
reveal_type(c.attr)  # revealed: Unknown
```

### Attempting to write to a read-only manually constructed property

We should emit an error when trying to set an attribute that was created using a manually
constructed property with `fset=None`, just like we do for decorator-based read-only properties:

```py
class Foo:
    myprop = property(fget=lambda self: 42, fset=None)

class Bar:
    @property
    def myprop(self) -> int:
        return 42

f = Foo()
# error: [invalid-assignment]
f.myprop = 56

b = Bar()
# error: [invalid-assignment]
b.myprop = 42
```

## Behind the scenes

In this section, we trace through some of the steps that make properties work. We start with a
simple class `C` and a property `attr`:

```py
class C:
    def __init__(self):
        self._attr: int = 0

    @property
    def attr(self) -> int:
        return self._attr

    @attr.setter
    def attr(self, value: str) -> None:
        self._attr = len(value)
```

Next, we create an instance of `C`. As we have seen above, accessing `attr` on the instance will
return an `int`:

```py
c = C()

reveal_type(c.attr)  # revealed: int
```

Behind the scenes, when we write `c.attr`, the first thing that happens is that we statically look
up the symbol `attr` on the meta-type of `c`, i.e. the class `C`. We can emulate this static lookup
using `inspect.getattr_static`, to see that `attr` is actually an instance of the `property` class:

```py
from inspect import getattr_static

attr_property = getattr_static(C, "attr")
reveal_type(attr_property)  # revealed: property
```

The `property` class has a `__get__` method, which makes it a descriptor. It also has a `__set__`
method, which means that it is a *data* descriptor (if there is no setter, `__set__` is still
available but yields an `AttributeError` at runtime).

```py
reveal_type(type(attr_property).__get__)  # revealed: <wrapper-descriptor '__get__' of 'property' objects>
reveal_type(type(attr_property).__set__)  # revealed: <wrapper-descriptor '__set__' of 'property' objects>
```

When we access `c.attr`, the `__get__` method of the `property` class is called, passing the
property object itself as the first argument, and the class instance `c` as the second argument. The
third argument is the "owner" which can be set to `None` or to `C` in this case:

```py
reveal_type(type(attr_property).__get__(attr_property, c, C))  # revealed: int
reveal_type(type(attr_property).__get__(attr_property, c, None))  # revealed: int
```

Alternatively, the above can also be written as a method call:

```py
reveal_type(attr_property.__get__(c, C))  # revealed: int
```

When we access `attr` on the class itself, the descriptor protocol is also invoked, but the instance
argument is set to `None`. When `instance` is `None`, the call to `property.__get__` returns the
property instance itself. So the following expressions are all equivalent

```py
reveal_type(attr_property)  # revealed: property
reveal_type(C.attr)  # revealed: property
reveal_type(attr_property.__get__(None, C))  # revealed: property
reveal_type(type(attr_property).__get__(attr_property, None, C))  # revealed: property
```

When we set the property using `c.attr = "a"`, the `__set__` method of the property class is called.
This attribute access desugars to

```py
type(attr_property).__set__(attr_property, c, "a")

# snapshot: invalid-argument-type
type(attr_property).__set__(attr_property, c, 1)
```

```snapshot
error[invalid-argument-type]: Argument to function `C.attr` is incorrect
  --> src/mdtest_snippet.py:31:47
   |
31 | type(attr_property).__set__(attr_property, c, 1)
   |                                               ^ Expected `str`, found `Literal[1]`
info: Function defined here
  --> src/mdtest_snippet.py:10:9
   |
10 |     def attr(self, value: str) -> None:
   |         ^^^^       ---------- Parameter declared here
```

which is also equivalent to the following expressions:

```py
attr_property.__set__(c, "a")
# error: [invalid-argument-type]
attr_property.__set__(c, 1)

C.attr.__set__(c, "a")
# error: [invalid-argument-type]
C.attr.__set__(c, 1)
```

Properties also have `fget` and `fset` attributes that can be used to retrieve the original getter
and setter functions, respectively.

```py
reveal_type(attr_property.fget)  # revealed: def attr(self) -> int
reveal_type(attr_property.fget(c))  # revealed: int

reveal_type(attr_property.fset)  # revealed: def attr(self, value: str) -> None
reveal_type(attr_property.fset(c, "a"))  # revealed: None

# error: [invalid-argument-type]
attr_property.fset(c, 1)
```

At runtime, `attr_property.__get__` and `attr_property.__set__` are both instances of
`types.MethodWrapperType`:

```py
import types
from ty_extensions import static_assert
from ty_extensions._internal import TypeOf, is_subtype_of

static_assert(is_subtype_of(TypeOf[attr_property.__get__], types.MethodWrapperType))
static_assert(is_subtype_of(TypeOf[attr_property.__set__], types.MethodWrapperType))
static_assert(not is_subtype_of(TypeOf[attr_property.__get__], types.WrapperDescriptorType))
static_assert(not is_subtype_of(TypeOf[attr_property.__set__], types.WrapperDescriptorType))
static_assert(not is_subtype_of(TypeOf[attr_property.__get__], types.BuiltinMethodType))
static_assert(not is_subtype_of(TypeOf[attr_property.__set__], types.BuiltinMethodType))
```

## Property type relations

Property equivalence and disjointness are structural over the getter and setter types. We use
standalone property objects here so `TypeOf[...]` sees the raw property type rather than the
`Unknown | ...` that can arise from class-attribute lookup. For the subtype cases, we construct
properties through helper functions with `Callable`-typed parameters so the slot types are
structural rather than exact function literals:

```py
from typing import Callable
from ty_extensions import static_assert
from ty_extensions._internal import (
    CallableTypeOf,
    TypeOf,
    is_assignable_to,
    is_disjoint_from,
    is_equivalent_to,
    is_subtype_of,
)

def get_int(self) -> int:
    return 1

def get_str(self) -> str:
    return "a"

def set_int(self, value: int) -> None:
    pass

def set_object(self, value: object) -> None:
    pass

def set_str(self, value: str) -> None:
    pass

def get_equiv_a(self, /) -> int:
    return 1

def get_equiv_b(other, /) -> int:
    return 1

GetterReturnsInt = Callable[[object], int]
GetterReturnsObject = Callable[[object], object]
SetterAcceptsInt = Callable[[object, int], None]
SetterAcceptsObject = Callable[[object, object], None]

# Use `CallableTypeOf[...]` here rather than plain `Callable[...]` so these getters remain
# equivalent as types while still carrying distinct callable metadata and distinct Salsa IDs.
def assert_equivalent_properties(
    getter_a: CallableTypeOf[get_equiv_a],
    getter_b: CallableTypeOf[get_equiv_b],
):
    getter_only_equivalent_a = property(getter_a)
    getter_only_equivalent_b = property(getter_b)

    static_assert(is_equivalent_to(TypeOf[getter_only_equivalent_a], TypeOf[getter_only_equivalent_b]))
    static_assert(not is_disjoint_from(TypeOf[getter_only_equivalent_a], TypeOf[getter_only_equivalent_b]))

def assert_structural_property_relations(
    getter_sub: GetterReturnsInt,
    getter_super: GetterReturnsObject,
    setter_sub: SetterAcceptsObject,
    setter_super: SetterAcceptsInt,
):
    getter_covariant_sub = property(getter_sub)
    getter_covariant_super = property(getter_super)

    setter_contravariant_sub = property(fset=setter_sub)
    setter_contravariant_super = property(fset=setter_super)

    both_structural_sub = property(getter_sub, setter_sub)
    both_structural_super = property(getter_super, setter_super)

    static_assert(not is_equivalent_to(TypeOf[getter_covariant_sub], TypeOf[getter_covariant_super]))
    static_assert(not is_equivalent_to(TypeOf[setter_contravariant_sub], TypeOf[setter_contravariant_super]))
    static_assert(not is_equivalent_to(TypeOf[both_structural_sub], TypeOf[both_structural_super]))

    static_assert(is_subtype_of(TypeOf[getter_covariant_sub], TypeOf[getter_covariant_super]))
    static_assert(not is_subtype_of(TypeOf[getter_covariant_super], TypeOf[getter_covariant_sub]))
    static_assert(is_assignable_to(TypeOf[getter_covariant_sub], TypeOf[getter_covariant_super]))
    static_assert(not is_assignable_to(TypeOf[getter_covariant_super], TypeOf[getter_covariant_sub]))

    static_assert(is_subtype_of(TypeOf[setter_contravariant_sub], TypeOf[setter_contravariant_super]))
    static_assert(not is_subtype_of(TypeOf[setter_contravariant_super], TypeOf[setter_contravariant_sub]))
    static_assert(is_assignable_to(TypeOf[setter_contravariant_sub], TypeOf[setter_contravariant_super]))
    static_assert(not is_assignable_to(TypeOf[setter_contravariant_super], TypeOf[setter_contravariant_sub]))

    static_assert(is_subtype_of(TypeOf[both_structural_sub], TypeOf[both_structural_super]))
    static_assert(not is_subtype_of(TypeOf[both_structural_super], TypeOf[both_structural_sub]))
    static_assert(is_assignable_to(TypeOf[both_structural_sub], TypeOf[both_structural_super]))
    static_assert(not is_assignable_to(TypeOf[both_structural_super], TypeOf[both_structural_sub]))

    static_assert(is_subtype_of(TypeOf[both_structural_sub.__get__], TypeOf[both_structural_super.__get__]))
    static_assert(not is_subtype_of(TypeOf[both_structural_super.__get__], TypeOf[both_structural_sub.__get__]))
    static_assert(is_subtype_of(TypeOf[both_structural_sub.__set__], TypeOf[both_structural_super.__set__]))
    static_assert(not is_subtype_of(TypeOf[both_structural_super.__set__], TypeOf[both_structural_sub.__set__]))

    static_assert(not is_disjoint_from(TypeOf[getter_covariant_sub], TypeOf[getter_covariant_super]))
    static_assert(not is_disjoint_from(TypeOf[setter_contravariant_sub], TypeOf[setter_contravariant_super]))
    static_assert(not is_disjoint_from(TypeOf[both_structural_sub], TypeOf[both_structural_super]))
    static_assert(not is_disjoint_from(TypeOf[both_structural_sub.__get__], TypeOf[both_structural_super.__get__]))
    static_assert(not is_disjoint_from(TypeOf[both_structural_sub.__set__], TypeOf[both_structural_super.__set__]))

empty_a = property()
empty_b = property()

getter_only_a = property(get_int)
getter_only_b = property(get_int)
getter_only_c = property(get_str)
getter_only_d = property(get_int, None)

setter_only_a = property(fset=set_int)
setter_only_b = property(fset=set_int)
setter_only_c = property(fset=set_str)
setter_only_d = property(None, set_int)

both_a = property(get_int, set_int)
both_b = property(get_int, set_int)
both_c = property(get_int, set_str)
both_d = property(get_str, set_int)

static_assert(is_equivalent_to(TypeOf[empty_a], TypeOf[empty_b]))
static_assert(is_equivalent_to(TypeOf[getter_only_a], TypeOf[getter_only_b]))
static_assert(is_equivalent_to(TypeOf[getter_only_a], TypeOf[getter_only_d]))
static_assert(is_equivalent_to(TypeOf[setter_only_a], TypeOf[setter_only_b]))
static_assert(is_equivalent_to(TypeOf[setter_only_a], TypeOf[setter_only_d]))
static_assert(is_equivalent_to(TypeOf[both_a], TypeOf[both_b]))

static_assert(not is_equivalent_to(TypeOf[empty_a], TypeOf[getter_only_a]))
static_assert(not is_equivalent_to(TypeOf[empty_a], TypeOf[setter_only_a]))
static_assert(not is_equivalent_to(TypeOf[getter_only_a], TypeOf[getter_only_c]))
static_assert(not is_equivalent_to(TypeOf[getter_only_a], TypeOf[setter_only_a]))
static_assert(not is_equivalent_to(TypeOf[getter_only_a], TypeOf[both_a]))
static_assert(not is_equivalent_to(TypeOf[setter_only_a], TypeOf[setter_only_c]))
static_assert(not is_equivalent_to(TypeOf[setter_only_a], TypeOf[both_a]))
static_assert(not is_equivalent_to(TypeOf[both_a], TypeOf[both_c]))
static_assert(not is_equivalent_to(TypeOf[both_a], TypeOf[both_d]))

static_assert(not is_disjoint_from(TypeOf[empty_a], TypeOf[empty_b]))
static_assert(not is_disjoint_from(TypeOf[getter_only_a], TypeOf[getter_only_b]))
static_assert(not is_disjoint_from(TypeOf[getter_only_a], TypeOf[getter_only_d]))
static_assert(not is_disjoint_from(TypeOf[setter_only_a], TypeOf[setter_only_b]))
static_assert(not is_disjoint_from(TypeOf[setter_only_a], TypeOf[setter_only_d]))
static_assert(not is_disjoint_from(TypeOf[both_a], TypeOf[both_b]))

static_assert(is_disjoint_from(TypeOf[empty_a], TypeOf[getter_only_a]))
static_assert(is_disjoint_from(TypeOf[empty_a], TypeOf[setter_only_a]))
static_assert(is_disjoint_from(TypeOf[getter_only_a], TypeOf[getter_only_c]))
static_assert(is_disjoint_from(TypeOf[getter_only_a], TypeOf[setter_only_a]))
static_assert(is_disjoint_from(TypeOf[getter_only_a], TypeOf[both_a]))
static_assert(is_disjoint_from(TypeOf[setter_only_a], TypeOf[setter_only_c]))
static_assert(is_disjoint_from(TypeOf[setter_only_a], TypeOf[both_a]))
static_assert(is_disjoint_from(TypeOf[both_a], TypeOf[both_c]))
static_assert(is_disjoint_from(TypeOf[both_a], TypeOf[both_d]))

assert_equivalent_properties(get_equiv_a, get_equiv_b)
assert_structural_property_relations(get_int, get_int, set_object, set_object)
```
