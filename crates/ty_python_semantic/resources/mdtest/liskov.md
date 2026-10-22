# The Liskov Substitution Principle

The Liskov Substitution Principle provides the basis for many of the assumptions a type checker
generally makes about types in Python:

> Subtype Requirement: Let ⁠`ϕ(x)`⁠ be a property provable about objects ⁠`x`⁠ of type `T`. Then
> ⁠`ϕ(y)`⁠ should be true for objects ⁠`y` of type `S` where `S` is a subtype of `T`.

In order for a type checker's assumptions to be sound, it is crucial for the type checker to enforce
the Liskov Substitution Principle on code that it checks. In practice, this usually manifests as
several checks for a type checker to perform when it checks a subclass `B` of a class `A`:

1. Read-only attributes should only ever be overridden covariantly: if a property `A.p` resolves to
    `int` when accessed, accessing `B.p` should either resolve to `int` or a subtype of `int`.
1. Method return types should only ever be overridden covariantly: if a method `A.f` returns `int`
    when called, calling `B.f` should also resolve to `int or a subtype of`int\`.
1. Method parameters should only ever be overridden contravariantly: if a method `A.f` can be called
    with an argument of type `bool`, then the method `B.f` must also be callable with type `bool`
    (though it is permitted for the override to also accept other types)
1. Mutable attributes should only ever be overridden invariantly: if a mutable attribute `A.attr`
    resolves to type `str`, it can only be overridden on a subclass with exactly the same type.

## Method return types

It is fine for a subclass method to return a subtype of the return type of the method it overrides:

```pyi
class Super:
    def method(self) -> int: ...

class Sub1(Super):
    def method(self) -> int: ...  # fine

class Sub2(Super):
    def method(self) -> bool: ...  # fine: `bool` is a subtype of `int`
```

However, returning a supertype leads to an error:

```pyi
class Sub3(Super):
    def method(self) -> object: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
  --> src/mdtest_snippet.pyi:10:9
   |
10 |     def method(self) -> object: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Super.method`
   |
  ::: src/mdtest_snippet.pyi:2:9
   |
 2 |     def method(self) -> int: ...
   |         ------------------- `Super.method` defined here
info: incompatible return types: `object` is not assignable to `int`
info: This violates the Liskov Substitution Principle
```

Returning a completely unrelated type also leads to an error:

```pyi
class Sub4(Super):
    def method(self) -> str: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
  --> src/mdtest_snippet.pyi:12:9
   |
12 |     def method(self) -> str: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Super.method`
   |
  ::: src/mdtest_snippet.pyi:2:9
   |
 2 |     def method(self) -> int: ...
   |         ------------------- `Super.method` defined here
info: incompatible return types: `str` is not assignable to `int`
info: This violates the Liskov Substitution Principle
```

Generic class typevars bounded by the parent return type should still be valid covariant overrides.

```toml
[environment]
python-version = "3.12"
```

```pyi
class Root: ...

class Base:
    def get_parent_id(self) -> Base | Root: ...

class Child[PT: Base | Root](Base):
    parent_id: PT

    def get_parent_id(self) -> PT: ...

class DataArray: ...

class Coordinates:
    def __getitem__(self, key: object) -> DataArray: ...

class DataArrayCoordinates[T_DataArray: DataArray](Coordinates):
    def __getitem__(self, key: object) -> T_DataArray: ...
```

## Specialized receiver types

An overriding method must accept every receiver accepted by the inherited method. A method that is
only available on one specialization of the subclass is incompatible with an inherited method that
is available on every specialization.

```pyi
from typing import Any, Generic, TypeVar

T = TypeVar("T")
S = TypeVar("S")

class Element(Generic[T]): ...

class Base(Generic[T]):
    def method(self) -> "Derived[Any]": ...

class Derived(Base[T], Generic[T]):
    # error: [incompatible-method-override]
    def method(self: "Derived[Element[S]]") -> "Derived[S]": ...
```

## Method parameters

A subclass method may provide a different parameter list to the superclass method, but all
combinations of arguments accepted by the superclass method must continue to be accepted by the
overriding method.

```pyi
class Super:
    def method(self, x: int, /): ...

class Sub1(Super):
    def method(self, x: int, /): ...  # fine

class Sub2(Super):
    def method(self, x: object, /): ...  # fine: `method` still accepts any argument of type `int`

class Sub4(Super):
    def method(self, x: int | str, /): ...  # fine

class Sub5(Super):
    def method(self, x: int): ...  # fine: `x` can still be passed positionally

class Sub6(Super):
    # fine: `method()` can still be called with just a single argument
    def method(self, x: int, *args): ...

class Sub7(Super):
    def method(self, x: int, **kwargs): ...  # fine

class Sub8(Super):
    def method(self, x: int, *args, **kwargs): ...  # fine

class Sub9(Super):
    def method(self, x: int, extra_positional_arg=42, /): ...  # fine

class Sub10(Super):
    def method(self, x: int, extra_pos_or_kw_arg=42): ...  # fine

class Sub11(Super):
    def method(self, x: int, *, extra_kw_only_arg=42): ...  # fine
```

In the following cases, some calls permitted by the superclass are no longer allowed, so we emit an
error.

This method can no longer be passed arguments:

```pyi
class Sub12(Super):
    def method(self, /): ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
  --> src/mdtest_snippet.pyi:35:9
   |
35 |     def method(self, /): ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^ Definition is incompatible with `Super.method`
   |
  ::: src/mdtest_snippet.pyi:2:9
   |
 2 |     def method(self, x: int, /): ...
   |         ----------------------- `Super.method` defined here
info: parameter `x` is missing
info: This violates the Liskov Substitution Principle
```

This method can no longer be passed exactly one argument:

```pyi
class Sub13(Super):
    def method(self, x, y, /): ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
  --> src/mdtest_snippet.pyi:37:9
   |
37 |     def method(self, x, y, /): ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Super.method`
   |
  ::: src/mdtest_snippet.pyi:2:9
   |
 2 |     def method(self, x: int, /): ...
   |         ----------------------- `Super.method` defined here
info: unexpected extra parameter `y`
help: Parameter `y` must have a default value
info: This violates the Liskov Substitution Principle
```

Here, `x` can no longer be passed positionally:

```pyi
class Sub14(Super):
    def method(self, /, *, x): ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
  --> src/mdtest_snippet.pyi:39:9
   |
39 |     def method(self, /, *, x): ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Super.method`
   |
  ::: src/mdtest_snippet.pyi:2:9
   |
 2 |     def method(self, x: int, /): ...
   |         ----------------------- `Super.method` defined here
info: parameter `x` is keyword-only but must also accept positional arguments
info: This violates the Liskov Substitution Principle
```

Here, `x` can no longer be passed any integer -- it now requires a `bool`!

```pyi
class Sub15(Super):
    def method(self, x: bool, /): ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
  --> src/mdtest_snippet.pyi:41:9
   |
41 |     def method(self, x: bool, /): ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Super.method`
   |
  ::: src/mdtest_snippet.pyi:2:9
   |
 2 |     def method(self, x: int, /): ...
   |         ----------------------- `Super.method` defined here
info: parameter `x` has an incompatible type: `int` is not assignable to `bool`
info: This violates the Liskov Substitution Principle
```

In this case, `x` can no longer be passed as a keyword argument:

```pyi
class Super2:
    def method2(self, x): ...

class Sub16(Super2):
    def method2(self, x, /): ...  # snapshot: lost-keyword-for-regular-parameter
```

```snapshot
error[lost-keyword-for-regular-parameter]: Override of method `method2` disallows keyword arguments allowed by the method on the base class
  --> src/mdtest_snippet.pyi:46:9
   |
43 |     def method2(self, x): ...
   |         ---------------- `Super2.method2` defined here
44 |
45 | class Sub16(Super2):
46 |     def method2(self, x, /): ...  # snapshot: lost-keyword-for-regular-parameter
   |         ^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Super2.method2`
info: parameter `x` is positional-only but must also accept keyword arguments
info: This violates the Liskov Substitution Principle
```

In this case, `x` can no longer be passed as a positional argument:

```pyi
class Sub17(Super2):
    def method2(self, *, x): ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method2`
  --> src/mdtest_snippet.pyi:48:9
   |
43 |     def method2(self, x): ...
   |         ---------------- `Super2.method2` defined here
44 |
45 | class Sub16(Super2):
46 |     def method2(self, x, /): ...  # snapshot: lost-keyword-for-regular-parameter
47 | class Sub17(Super2):
48 |     def method2(self, *, x): ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Super2.method2`
info: parameter `x` is keyword-only but must also accept positional arguments
info: This violates the Liskov Substitution Principle
```

The reverse is fine:

```pyi
class Super3:
    def method3(self, *, x): ...

class Sub18(Super3):
    def method3(self, x): ...  # fine: `x` can still be used as a keyword argument
```

This is an error because `x` can no longer be passed as a keyword argument:

```pyi
class Sub19(Super3):
    def method3(self, x, /): ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method3`
  --> src/mdtest_snippet.pyi:55:9
   |
50 |     def method3(self, *, x): ...
   |         ------------------- `Super3.method3` defined here
51 |
52 | class Sub18(Super3):
53 |     def method3(self, x): ...  # fine: `x` can still be used as a keyword argument
54 | class Sub19(Super3):
55 |     def method3(self, x, /): ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Super3.method3`
info: parameter `x` is positional-only but must also accept keyword arguments
info: This violates the Liskov Substitution Principle
```

Accepting a wider type for `*args` and `**kwargs` is fine:

```pyi
class Super4:
    def method(self, *args: int, **kwargs: str): ...

class Sub20(Super4):
    def method(self, *args: object, **kwargs: object): ...  # fine
```

Omitting `**kwargs` is an error:

```pyi
class Sub21(Super4):
    def method(self, *args): ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
  --> src/mdtest_snippet.pyi:62:9
   |
57 |     def method(self, *args: int, **kwargs: str): ...
   |         --------------------------------------- `Super4.method` defined here
58 |
59 | class Sub20(Super4):
60 |     def method(self, *args: object, **kwargs: object): ...  # fine
61 | class Sub21(Super4):
62 |     def method(self, *args): ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Super4.method`
info: the signature must accept arbitrary keyword arguments
info: This violates the Liskov Substitution Principle
```

Similarly, omitting `*args` is also an error:

```pyi
class Sub22(Super4):
    def method(self, **kwargs): ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
  --> src/mdtest_snippet.pyi:64:9
   |
64 |     def method(self, **kwargs): ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Super4.method`
   |
  ::: src/mdtest_snippet.pyi:57:9
   |
57 |     def method(self, *args: int, **kwargs: str): ...
   |         --------------------------------------- `Super4.method` defined here
info: the signature must accept arbitrary positional arguments
info: This violates the Liskov Substitution Principle
```

The base method accepts a call with no arguments. An override with unannotated variadics still has
to accept that call, so it cannot introduce required parameters.

```pyi
class Sub23(Super4):
    def method(self, x, *args, y, **kwargs): ...  # error: [incompatible-method-override]
```

## Dropping a positional parameter's keyword name

Renaming a positional-or-keyword parameter or making it positional-only breaks calls that pass it by
name. Both overrides still accept an integer by position.

```pyi
class Base:
    def f(self, value: int) -> int: ...

class Renamed(Base):
    def f(self, item: object) -> int: ...  # error: [lost-keyword-for-regular-parameter]

class PositionalOnly(Base):
    def f(self, value: int, /) -> int: ...  # error: [lost-keyword-for-regular-parameter]
```

If there is also an incompatible argument type, a missing argument, or an incompatible return type,
the general rule applies.

```pyi
class NarrowArgument(Base):
    def f(self, item: str) -> int: ...  # error: [incompatible-method-override]

class ExtraArgument(Base):
    def f(self, value: int, extra: int, /) -> int: ...  # error: [incompatible-method-override]

class WrongReturn(Base):
    def f(self, item: int) -> str: ...  # error: [incompatible-method-override]
```

The original keyword may still bind to another parameter or to `**kwargs`. Both overrides below
accept `value=`, but require its value to be a string.

```pyi
class DifferentParameter(Base):
    def f(self, item: int = 0, *, value: str = "") -> int: ...  # error: [incompatible-method-override]

class KeywordArguments(Base):
    def f(self, item: int = 0, **kwargs: str) -> int: ...  # error: [incompatible-method-override]
```

## Keyword and type conflicts against different bases

A keyword mismatch with `Integers.f` does not hide the fact that the selected method cannot accept
strings as required by `Strings.f`.

```pyi
class Integers:
    def f(self, value: int) -> int: ...

class Strings:
    def f(self, value: str) -> int: ...

class Explicit(Integers, Strings):
    def f(self, item: int) -> int: ...  # error: [incompatible-method-override]

class Renamed:
    def f(self, item: int) -> int: ...

class Inherited(Renamed, Integers, Strings): ...  # error: [incompatible-method-override]
```

## Selecting general method overrides with the previous rule name

The original rule name selects the general rule in configuration and ignore comments. The new
keyword rule can be disabled separately.

```toml
[rules]
all = "ignore"
invalid-method-override = "error"
```

```pyi
class Base:
    def f(self, value: int) -> None: ...

class WrongType(Base):
    def f(self, item: str) -> None: ...  # error: [incompatible-method-override]

class Suppressed(Base):
    def f(self, item: str) -> None: ...  # ty: ignore[invalid-method-override]

class Renamed(Base):
    def f(self, item: int) -> None: ...  # no diagnostic
```

## Variadic keyword parameters cannot replace positional parameters

A method that accepts only keyword arguments cannot accept a positional argument required by the
superclass method.

```pyi
class Parent:
    def method(self, value: int, /) -> None: ...

class Child(Parent):
    def method(self, **kwargs: int) -> None: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
 --> src/mdtest_snippet.pyi:5:9
  |
2 |     def method(self, value: int, /) -> None: ...
  |         ----------------------------------- `Parent.method` defined here
3 |
4 | class Child(Parent):
5 |     def method(self, **kwargs: int) -> None: ...  # snapshot: incompatible-method-override
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Parent.method`
info: parameter `value` is missing
info: This violates the Liskov Substitution Principle
```

## Signatures with variadic positional arguments cannot add additional required arguments

A method that accepts any number of positional arguments can be called with no arguments. An
override must not introduce a required positional argument before its variadic parameter.

```pyi
class Parent:
    def method(self, *args: int) -> None: ...

class Child(Parent):
    def method(self, first: int, *args: int) -> None: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
 --> src/mdtest_snippet.pyi:5:9
  |
2 |     def method(self, *args: int) -> None: ...
  |         -------------------------------- `Parent.method` defined here
3 |
4 | class Child(Parent):
5 |     def method(self, first: int, *args: int) -> None: ...  # snapshot: incompatible-method-override
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Parent.method`
info: unexpected extra parameter `first`
help: Parameter `first` must have a default value
info: This violates the Liskov Substitution Principle
```

Adding a positional parameter with a default is valid because callers can omit it.

```pyi
class OptionalChild(Parent):
    # TODO: this is a false-positive error that should be fixed.
    def method(self, first: int = 0, *args: int) -> None: ...  # error: [incompatible-method-override]
```

## Variadic keyword parameters cannot be overridden with a limited set of keyword-only parameters

A method that accepts arbitrary keyword arguments cannot be overridden by a method that accepts only
one named keyword argument, even when that argument is optional.

```pyi
class Parent:
    def method(self, **kwargs: int) -> None: ...

class Child(Parent):
    def method(self, *, value: int = 0) -> None: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
 --> src/mdtest_snippet.pyi:5:9
  |
2 |     def method(self, **kwargs: int) -> None: ...
  |         ----------------------------------- `Parent.method` defined here
3 |
4 | class Child(Parent):
5 |     def method(self, *, value: int = 0) -> None: ...  # snapshot: incompatible-method-override
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Parent.method`
info: the signature must accept arbitrary keyword arguments
info: This violates the Liskov Substitution Principle
```

## Optional parameters must remain optional on subclass overrides

A positional-only parameter that callers may omit on the superclass cannot become required on the
subclass.

```pyi
class ParentPositionalOnly:
    def method(self, parent_value: int = 0, /) -> None: ...

class ChildPositionalOnly(ParentPositionalOnly):
    def method(self, child_value: int, /) -> None: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
 --> src/mdtest_snippet.pyi:5:9
  |
2 |     def method(self, parent_value: int = 0, /) -> None: ...
  |         ---------------------------------------------- `ParentPositionalOnly.method` defined here
3 |
4 | class ChildPositionalOnly(ParentPositionalOnly):
5 |     def method(self, child_value: int, /) -> None: ...  # snapshot: incompatible-method-override
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `ParentPositionalOnly.method`
info: parameter `child_value` must have a default value
info: This violates the Liskov Substitution Principle
```

The same rule applies when the optional parameter is positional-or-keyword:

```pyi
class ParentPositionalOrKeyword:
    def method(self, value: int = 0) -> None: ...

class ChildPositionalOrKeyword(ParentPositionalOrKeyword):
    def method(self, value: int) -> None: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
  --> src/mdtest_snippet.pyi:10:9
   |
 7 |     def method(self, value: int = 0) -> None: ...
   |         ------------------------------------ `ParentPositionalOrKeyword.method` defined here
 8 |
 9 | class ChildPositionalOrKeyword(ParentPositionalOrKeyword):
10 |     def method(self, value: int) -> None: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `ParentPositionalOrKeyword.method`
info: parameter `value` must have a default value
info: This violates the Liskov Substitution Principle
```

And if the parameter is keyword-only:

```pyi
class ParentKeywordOnly:
    def method(self, *, value: int = 0) -> None: ...

class ChildKeywordOnly(ParentKeywordOnly):
    def method(self, *, value: int) -> None: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
  --> src/mdtest_snippet.pyi:15:9
   |
12 |     def method(self, *, value: int = 0) -> None: ...
   |         --------------------------------------- `ParentKeywordOnly.method` defined here
13 |
14 | class ChildKeywordOnly(ParentKeywordOnly):
15 |     def method(self, *, value: int) -> None: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `ParentKeywordOnly.method`
info: parameter `value` must have a default value
info: This violates the Liskov Substitution Principle
```

## Subclass overrides may not add additional positional-only parameters without default values

This is true if the new parameter is positional-only:

```pyi
class PositionalOnlyParent:
    def method(self, *, value: int) -> None: ...

class PositionalOnlyChild(PositionalOnlyParent):
    def method(self, extra: int, /, *, value: int) -> None: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
 --> src/mdtest_snippet.pyi:5:9
  |
2 |     def method(self, *, value: int) -> None: ...
  |         ----------------------------------- `PositionalOnlyParent.method` defined here
3 |
4 | class PositionalOnlyChild(PositionalOnlyParent):
5 |     def method(self, extra: int, /, *, value: int) -> None: ...  # snapshot: incompatible-method-override
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `PositionalOnlyParent.method`
info: unexpected extra parameter `extra`
help: Parameter `extra` must have a default value
info: This violates the Liskov Substitution Principle
```

And if the new parameter is keyword-only:

```pyi
class KeywordOnlyParent:
    def method(self, *, value: int) -> None: ...

class KeywordOnlyChild(KeywordOnlyParent):
    def method(self, *, value: int, extra: int) -> None: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
  --> src/mdtest_snippet.pyi:10:9
   |
 7 |     def method(self, *, value: int) -> None: ...
   |         ----------------------------------- `KeywordOnlyParent.method` defined here
 8 |
 9 | class KeywordOnlyChild(KeywordOnlyParent):
10 |     def method(self, *, value: int, extra: int) -> None: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `KeywordOnlyParent.method`
info: unexpected extra parameter `extra`
help: Parameter `extra` must have a default value
info: This violates the Liskov Substitution Principle
```

## Keyword-only parameters cannot be removed

Removing a keyword-only parameter means that the overriding method no longer accepts the
corresponding keyword argument.

```pyi
class Parent:
    def method(self, *, value: int) -> None: ...

class Child(Parent):
    def method(self) -> None: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
 --> src/mdtest_snippet.pyi:5:9
  |
2 |     def method(self, *, value: int) -> None: ...
  |         ----------------------------------- `Parent.method` defined here
3 |
4 | class Child(Parent):
5 |     def method(self) -> None: ...  # snapshot: incompatible-method-override
  |         ^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Parent.method`
info: parameter `value` is missing
info: This violates the Liskov Substitution Principle
```

Replacing the parameter with a differently named optional keyword also prevents callers from
providing the original argument.

```pyi
class ChildWithDifferentKeyword(Parent):
    def method(self, *, other: int = 0) -> None: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
 --> src/mdtest_snippet.pyi:7:9
  |
2 |     def method(self, *, value: int) -> None: ...
  |         ----------------------------------- `Parent.method` defined here
3 |
4 | class Child(Parent):
5 |     def method(self) -> None: ...  # snapshot: incompatible-method-override
6 | class ChildWithDifferentKeyword(Parent):
7 |     def method(self, *, other: int = 0) -> None: ...  # snapshot: incompatible-method-override
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Parent.method`
info: parameter `value` is missing
info: This violates the Liskov Substitution Principle
```

## `ClassVar` and instance variables

A `ClassVar` cannot replace an attribute that permits writes through instances. Conversely, subclass
declarations preserve a base class's explicit `ClassVar` qualifier.

### Direct overrides

A class-body annotation without `ClassVar` declares a regular attribute, even when it has a
class-level default. An explicit `ClassVar` declaration restricts writes to the class object.
Changing between these two kinds is an invalid override:

```py
from typing import ClassVar

class Base:
    instance_attr: int
    instance_attr_with_default: int = 1
    class_attr: ClassVar[int] = 1

class Subclass(Base):
    # error: [incompatible-attribute-override] "class variable cannot override instance variable `Base.instance_attr`"
    instance_attr: ClassVar[int]

    # error: [incompatible-attribute-override] "class variable cannot override instance variable `Base.instance_attr_with_default`"
    instance_attr_with_default: ClassVar[int] = 1

    # error: [incompatible-attribute-override] "instance variable cannot override class variable `Base.class_attr`"
    class_attr: int

class ValidSubclass(Base):
    instance_attr: int
    instance_attr_with_default: int = 1
    class_attr: ClassVar[int] = 1
```

The same rule applies when the annotation has a default value.

```py
class WithDefault(Base):
    class_attr: int = 1  # error: [incompatible-attribute-override]
```

Changing the qualifier takes precedence over read and write type incompatibilities.

```py
class Incompatible(Base):
    # error: [incompatible-attribute-override] "instance variable cannot override class variable `Base.class_attr`"
    class_attr: str

class Narrow(Base):
    class_attr: bool  # error: [incompatible-attribute-override]
```

### Annotations in methods

An annotation on `self.value` declares an instance attribute. It cannot replace a class variable,
which permits writes on the class itself.

```py
from typing import ClassVar

class Base:
    value: ClassVar[int]

class Child(Base):
    def __init__(self) -> None:
        self.value: int = 1  # error: [incompatible-attribute-override]
```

### Regular class-body assignments

An unannotated class-body assignment can replace an inherited default. If it overrides a `ClassVar`,
it inherits that declaration and remains a class variable. However, an explicit `ClassVar` cannot
override an inherited unannotated class-body assignment, because code using the base class can still
write that attribute through an instance:

```py
from typing import ClassVar

class Base:
    instance_attr_with_default: int = 1
    class_attr: ClassVar[int] = 1

class RegularClassAttributeOverride(Base):
    class_attr = 1

class AugmentedClassAttributeOverride(Base):
    class_attr = 1
    class_attr += 1

class IntermediateClassAttributeOverride(Base):
    class_attr = 1

class ExplicitClassVarOverrideAfterInheritedClassVar(IntermediateClassAttributeOverride):
    class_attr: ClassVar[int] = 1

class RegularClassAttributeBase:
    attr = 1

class ExplicitClassVarOverride(RegularClassAttributeBase):
    # error: [incompatible-attribute-override] "class variable cannot override instance variable `RegularClassAttributeBase.attr`"
    attr: ClassVar[int] = 1

class ClassDefaultBase:
    class_default: int = 1
    declared_instance: bool

class ClassDefaultSubclass(ClassDefaultBase):
    class_default = 2
    declared_instance = True
```

### Method definitions

Method definitions create descriptors in the class body. They are not instance variable
declarations, so the class-variable vs. instance-variable override check does not apply to them.
They can still restrict the values a class variable accepts or expose an incompatible read type:

```py
from collections.abc import Callable
from typing import Any, ClassVar

class ClassVarBase:
    plain: ClassVar[Callable[..., Any]]
    static: ClassVar[Callable[..., Any]]
    class_: ClassVar[Callable[..., Any]]
    non_callable: ClassVar[int]

class MethodSubclass(ClassVarBase):
    def plain(self, x: int) -> int:  # error: [incompatible-mutable-override]
        return x

    @staticmethod
    def static(x: int) -> int:  # error: [incompatible-mutable-override]
        return x

    @classmethod
    def class_(cls, x: int) -> int:  # error: [incompatible-mutable-override]
        return x

    def non_callable(self) -> int:  # error: [incompatible-attribute-override]
        return 1

class PropertyBase:
    attr: ClassVar[int]

class PropertySubclass(PropertyBase):
    @property
    def attr(  # error: [incompatible-property-override]
        self,
    ) -> int:
        return 1
```

### Defaults whose inherited declaration is unknown

A dynamic base can hide the annotation governing an unannotated class-body default. In that case we
cannot conclude that the default changes a later base's `ClassVar` into an instance variable. This
applies both to a default on the class being checked and to one inherited through a mixin.

```py
from typing import Any, ClassVar

class LayoutWidget:
    keyctx: ClassVar[str] = ""

class Commands(Any, LayoutWidget):
    keyctx = "commands"  # no diagnostic

class ContextMixin(Any):
    keyctx = "commands"

class Merged(ContextMixin, LayoutWidget): ...  # no diagnostic
```

An unresolved base produces the same uncertainty as `Any`:

```py
# error: [import-not-found]
from missing_widgets import Pile

class Logs(Pile, LayoutWidget):
    keyctx = "logs"  # no diagnostic
```

An explicit annotation or a receiver assignment still establishes its own storage contract, even if
another base is unknown. A known inherited annotation also remains authoritative when it occurs
before the dynamic base.

```py
class Explicit(Any, LayoutWidget):
    # error: [incompatible-attribute-override] "instance variable cannot override class variable"
    keyctx: str = "commands"

class Receiver(Any, LayoutWidget):
    def __init__(self) -> None:
        # error: [incompatible-attribute-override] "instance variable cannot override class variable"
        self.keyctx: str = "commands"

class Regular:
    keyctx: str = ""

class KnownFirst(Regular, Any, LayoutWidget):
    # error: [incompatible-attribute-override] "instance variable cannot override class variable"
    keyctx = "commands"

class InferredRegular:
    keyctx = "commands"

# A known default without an annotation masks later declarations. It is not an unknown base.
class KnownDefaultFirst(InferredRegular, Any, LayoutWidget):
    # error: [incompatible-attribute-override] "instance variable cannot override class variable"
    keyctx = "commands"

class ExplicitMixin(Any):
    keyctx: str = "commands"

class StillConflicting(ExplicitMixin, LayoutWidget): ...  # error: [incompatible-attribute-override]
```

### Repeated inherited conflicts

When a parent already changed between an instance attribute and a `ClassVar`, a subclass keeping the
parent's declaration does not receive the same error again.

```py
from typing import ClassVar

class GrandparentClassVar:
    attr: ClassVar[int]

class ParentInstance(GrandparentClassVar):
    # error: [incompatible-attribute-override] "instance variable cannot override class variable `GrandparentClassVar.attr`"
    attr: int

class ChildInstance(ParentInstance):
    attr: int  # no diagnostic

class GrandparentInstance:
    attr: int

class ParentClassVar(GrandparentInstance):
    # error: [incompatible-attribute-override] "class variable cannot override instance variable `GrandparentInstance.attr`"
    attr: ClassVar[int]

class ChildClassVar(ParentClassVar):
    attr: ClassVar[int]  # no diagnostic
```

### Descriptors

A descriptor can define different behavior when accessed on an instance. Because descriptor lookup
is neither a pure class variable nor a normal instance variable, overriding it with an instance
attribute is accepted:

```py
from typing import ClassVar

class Descriptor:
    def __get__(self, instance: object, owner: type[object]) -> int:
        return 1

class DescriptorBase:
    descriptor_attr = Descriptor()

class DescriptorOverride(DescriptorBase):
    descriptor_attr: int

class DescriptorAnnotationBase:
    descriptor_attr: Descriptor

DescriptorAnnotationBase().descriptor_attr = Descriptor()  # no diagnostic

class DescriptorAnnotationOverride(DescriptorAnnotationBase):
    # error: [incompatible-attribute-override] "class variable cannot override instance variable `DescriptorAnnotationBase.descriptor_attr`"
    descriptor_attr: ClassVar[Descriptor]
```

### Multiple inheritance

The subclass must satisfy both bases. An explicit regular attribute cannot replace a `ClassVar` from
another base, even when it agrees with the first base.

```py
from typing import ClassVar

class ClassVarBase:
    attr: ClassVar[int]

class InstanceBase:
    attr: int

class MultipleInheritanceSubclass(InstanceBase, ClassVarBase):
    # error: [incompatible-attribute-override] "instance variable cannot override class variable `ClassVarBase.attr`"
    attr: int
```

Without an explicit annotation, the first base supplies the attribute. Either order creates a
conflict with the other base.

```py
class ClassFirst(ClassVarBase, InstanceBase): ...  # error: [incompatible-attribute-override]
class InstanceFirst(InstanceBase, ClassVarBase): ...  # error: [incompatible-attribute-override]
```

Ordinary classes do not merge an attribute named `model_config`. The same inherited storage check
applies to that name.

```py
class Settings:
    model_config: ClassVar[dict[str, bool]] = {}

class SettingsMixin:
    model_config = {"enabled": True}

class Ordinary(Settings, SettingsMixin): ...  # error: [incompatible-attribute-override]
```

### Aliases in attribute annotations

An annotation using a named alias describes an attribute, not an alias declaration. The same storage
checks apply to it as to the expanded type, including when the attribute is supplied by another
base.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import ClassVar

type OptionSpec = dict[str, int]

class Directive:
    option_spec: dict[str, int] = {}

class IfConfig(Directive):
    # error: [incompatible-attribute-override] "class variable cannot override instance variable `Directive.option_spec`"
    option_spec: ClassVar[OptionSpec] = {}

class SuppliesOptions:
    option_spec: ClassVar[OptionSpec] = {}

class Inherited(SuppliesOptions, Directive): ...  # error: [incompatible-attribute-override]
```

Reading and writing the annotated attribute must also satisfy the inherited type.

```py
type Text = str
type Integer = int

class Value:
    data: int

class WrongValue(Value):
    data: Text  # error: [incompatible-attribute-override]

class TextValue:
    data: Text

class WrongInteger(TextValue):
    data: Integer  # error: [incompatible-attribute-override]
```

An actual alias declared in a class body does not introduce a variable-storage contract.

```py
class Aliases:
    type Data = int

class NewAliases(Aliases):
    type Data = str  # no diagnostic
```

### Dataclasses

Dataclass fields are instance variables, even though they are usually declared in the class body.
`ClassVar` fields remain pure class variables and are excluded from dataclass instance fields:

```py
from dataclasses import dataclass
from typing import ClassVar

@dataclass
class DC6:
    x: int
    y: ClassVar[int] = 1

@dataclass
class DC7(DC6):
    # error: [incompatible-attribute-override] "class variable cannot override instance variable `DC6.x`"
    x: ClassVar[int]

    # error: [incompatible-attribute-override] "instance variable cannot override class variable `DC6.y`"
    y: int
```

### Class variables replacing frozen fields

A frozen field is already read-only on instances. Replacing it with a `ClassVar` removes no
permitted write, whether the replacement is declared in the subclass or supplied by another base.

```py
from dataclasses import dataclass
from typing import ClassVar

@dataclass(frozen=True)
class Frozen:
    value: int

class Direct(Frozen):
    value: ClassVar[int] = 1  # no diagnostic

class SuppliesValue:
    value: ClassVar[int] = 1

class Inherited(SuppliesValue, Frozen): ...  # no diagnostic
```

The readable type must still be compatible in both forms.

```py
class Incompatible(Frozen):
    # error: [incompatible-attribute-override] "Type `str` is not assignable to inherited type `int`"
    value: ClassVar[str] = ""

class SuppliesString:
    value: ClassVar[str] = ""

class InheritedIncompatible(SuppliesString, Frozen): ...  # error: [incompatible-attribute-override]
```

### Class variables replacing attributes on slotted classes

A class variable can replace an inherited attribute when the base's instances have no storage for
it. The value must still satisfy the base's declared read type.

```py
from typing import ClassVar

class Slotted:
    __slots__ = ()
    value: int = 0

class Direct(Slotted):
    value: ClassVar[int] = 1  # no diagnostic

class SuppliesValue:
    value: ClassVar[int] = 1

class Inherited(SuppliesValue, Slotted): ...  # no diagnostic

class Incompatible(Slotted):
    # error: [incompatible-attribute-override] "Type `str` is not assignable to inherited type `int`"
    value: ClassVar[str] = ""
```

A subclass that gains an instance dictionary can write the inherited attribute.

```py
class Writable(Slotted): ...

Writable().value = 1  # no diagnostic

class RemovesWrite(Writable):
    value: ClassVar[int] = 1  # error: [incompatible-attribute-override]
```

### Protocol implementations

Regular class-body assignments can implement protocol instance attributes. The `ClassVar` case below
uses the same rule as normal classes: an unannotated class-body assignment over an inherited
`ClassVar` provides a value while preserving the inherited declaration.

```py
from typing import ClassVar, Protocol

class ProtocolBase(Protocol):
    class_attr: ClassVar[int]
    instance_attr: int
    instance_attr_with_default: int = 1

class ProtocolImpl(ProtocolBase):
    class_attr = 1
    instance_attr = 1
    instance_attr_with_default = 1

class ProtocolWithClassVarImpl(ProtocolBase):
    class_attr = 0
    instance_attr = 0
```

## Inherited method conflicts in multiple inheritance

The effective method definition in a class's resolved MRO must be compatible with the later
definitions of that method. This matters even when the class does not define the method itself.

### Basic conflicts

`ReturnsStr.method` cannot satisfy the contract inherited from `ReturnsInt`. Returning `bool` is
compatible because `bool` is a subtype of `int`.

```pyi
class ReturnsStr:
    def method(self) -> str: ...

class ReturnsInt:
    def method(self) -> int: ...

class ReturnsBool:
    def method(self) -> bool: ...

class BasicConflict(ReturnsStr, ReturnsInt): ...  # snapshot: incompatible-method-override
class Compatible(ReturnsBool, ReturnsInt): ...
```

```snapshot
error[incompatible-method-override]: Base classes for class `BasicConflict` define method `method` incompatibly
  --> src/mdtest_snippet.pyi:10:7
   |
 2 |     def method(self) -> str: ...
   |         ------ `ReturnsStr.method` defined here
 3 |
 4 | class ReturnsInt:
 5 |     def method(self) -> int: ...
   |         ------ `ReturnsInt.method` defined here
 6 |
 7 | class ReturnsBool:
 8 |     def method(self) -> bool: ...
 9 |
10 | class BasicConflict(ReturnsStr, ReturnsInt): ...  # snapshot: incompatible-method-override
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `ReturnsStr.method` is incompatible with `ReturnsInt.method`
info: incompatible return types: `str` is not assignable to `int`
info: This violates the Liskov Substitution Principle
```

### Empty bases do not hide conflicts

An empty base can appear before, between, or after the bases that define the conflicting methods.

```pyi
class Empty: ...

class ReturnsStr:
    def method(self) -> str: ...

class ReturnsInt:
    def method(self) -> int: ...

class EmptyFirst(Empty, ReturnsStr, ReturnsInt): ...  # error: [incompatible-method-override]
class EmptyMiddle(ReturnsStr, Empty, ReturnsInt): ...  # error: [incompatible-method-override]
class EmptyLast(ReturnsStr, ReturnsInt, Empty): ...  # error: [incompatible-method-override]
```

### An earlier compatible method satisfies both contracts

`SatisfiesBoth.method` is compatible with both later definitions because it returns `NoReturn`. It
is the effective method for `Compatible`, so the later definitions do not conflict.

```pyi
from typing import NoReturn

class SatisfiesBoth:
    def method(self) -> NoReturn: ...

class ReturnsStr:
    def method(self) -> str: ...

class ReturnsInt:
    def method(self) -> int: ...

class Compatible(SatisfiesBoth, ReturnsStr, ReturnsInt): ...
```

### Instance attributes take precedence over methods

The callback stored by the first base is the selected member. The later methods do not need to be
compatible with each other; each is checked against the callback's type.

```py
from typing import Any, Callable

class Callback:
    def __init__(self, callback: Callable[[], Any]) -> None:
        self.method: Callable[[], Any] = callback

class ReturnsStr:
    def method(self) -> str:
        return ""

class ReturnsInt:
    def method(self) -> int:
        return 0

class Combined(Callback, ReturnsStr, ReturnsInt): ...  # ok
```

A non-callable instance attribute still conflicts with the inherited methods. The error describes
that attribute's type, without also comparing the hidden methods with each other.

```py
class Value:
    def __init__(self) -> None:
        self.method: int = 0

class Invalid(Value, ReturnsStr, ReturnsInt): ...  # error: [incompatible-attribute-override]
```

### Subclass overrides must satisfy both contracts

A subclass can provide an implementation that satisfies otherwise-incompatible base definitions.

```pyi
from typing import NoReturn

class ReturnsStr:
    def method(self) -> str: ...

class ReturnsInt:
    def method(self) -> int: ...

class CompatibleReturn(ReturnsStr, ReturnsInt):
    def method(self) -> NoReturn: ...

class AcceptsStr:
    def accepts(self, value: str) -> None: ...

class AcceptsInt:
    def accepts(self, value: int) -> None: ...

class CompatibleParameter(AcceptsStr, AcceptsInt):
    def accepts(self, value: str | int) -> None: ...
```

Matching the first base's signature does not satisfy an incompatible contract from an unrelated
base. The conflict is introduced by the subclass, so it is reported on the override.

```pyi
class IncompatibleReturn(ReturnsStr, ReturnsInt):
    def method(self) -> str: ...  # error: [incompatible-method-override]

class IncompatibleParameter(AcceptsStr, AcceptsInt):
    def accepts(self, value: str) -> None: ...  # error: [incompatible-method-override]
```

### An intermediate `Any` does not hide a conflict

`AcceptsAny.accepts` can accept either parameter type, so it is compatible with both adjacent
definitions. That does not allow `AcceptsStr.accepts` to accept the `int` values required by
`AcceptsInt.accepts`.

```pyi
from typing import Any

class AcceptsInt:
    def accepts(self, value: int) -> None: ...

class AcceptsAny(AcceptsInt):
    def accepts(self, value: Any) -> None: ...

class AcceptsStr:
    def accepts(self, value: str) -> None: ...

class AnyConflict(AcceptsStr, AcceptsAny): ...  # error: [incompatible-method-override]
```

### Dynamic bases only hide later conflicts

An intermediate `Any` base cannot hide a conflict when the effective method is already known. An
earlier `Any` base can define the effective method, so later base definitions cannot be checked.

```toml
[environment]
python-version = "3.11"
```

```pyi
from typing import Any

class ReturnsStr:
    def method(self) -> str: ...

class ReturnsInt:
    def method(self) -> int: ...

class DynamicMiddle(ReturnsStr, Any, ReturnsInt): ...  # error: [incompatible-method-override]
class DynamicFirst(Any, ReturnsStr, ReturnsInt): ...
```

### Generic bases

A method inherited from `GenericReturn[int]` returns `int`. A plain `Generic[T]` base adds no
method, but it must not prevent the remaining bases from being checked.

```pyi
from typing import Generic, TypeVar

T = TypeVar("T")

class ReturnsStr:
    def method(self) -> str: ...

class ReturnsInt:
    def method(self) -> int: ...

class GenericReturn(Generic[T]):
    def method(self) -> T: ...

class SpecializedConflict(ReturnsStr, GenericReturn[int]): ...  # error: [incompatible-method-override]
class GenericBaseConflict(Generic[T], ReturnsStr, ReturnsInt): ...  # error: [incompatible-method-override]
```

### Methods inherited by a direct base

A direct base can inherit the method from one of its own bases.

```pyi
class ReturnsStr:
    def method(self) -> str: ...

class Intermediate(ReturnsStr): ...

class ReturnsInt:
    def method(self) -> int: ...

class IndirectConflict(Intermediate, ReturnsInt): ...  # error: [incompatible-method-override]
```

### Properties

Incompatible properties inherited from different bases are rejected at the class that joins them.

```pyi
class ReturnsStr:
    @property
    def value(self) -> str: ...

class ReturnsInt:
    @property
    def value(self) -> int: ...

class PropertyConflict(ReturnsStr, ReturnsInt): ...  # error: [incompatible-property-override]
```

### Synthesized members

Methods synthesized on an earlier base can conflict with methods defined on a later base.

```pyi
from functools import total_ordering

@total_ordering
class Ordered:
    def __lt__(self, other: Ordered) -> bool: ...

class AcceptsObject:
    def __gt__(self, other: object) -> bool: ...

# TODO: The synthesized `Ordered.__gt__` method conflicts with `AcceptsObject.__gt__`.
class SynthesizedConflict(Ordered, AcceptsObject): ...
```

### Generated NamedTuple methods

The first base supplies a generated `_replace` method that accepts both argument types. Without that
base, the selected method accepts only `int` and conflicts with the one that accepts `str`.

```pyi
from typing import NamedTuple

class Point(NamedTuple):
    x: int | str

class AcceptsInt:
    def _replace(self, *, x: int) -> object: ...

class AcceptsStr:
    def _replace(self, *, x: str) -> object: ...

class FromTuple(Point, AcceptsInt, AcceptsStr): ...
class FromBases(AcceptsInt, AcceptsStr): ...  # error: [incompatible-method-override]
```

### Enum mixins

Ordinary mixin methods continue to contribute inherited contracts when the resulting class is an
enum, including methods with names that `EnumType` can replace.

```pyi
from enum import Enum
from typing import Literal

class ReturnsStr:
    def method(self) -> str: ...

class ReturnsInt:
    def method(self) -> int: ...

class MixedEnum(ReturnsStr, ReturnsInt, Enum):  # error: [incompatible-method-override]
    MEMBER = 1

class FirstString:
    def __str__(self) -> Literal["first"]: ...

class SecondString:
    def __str__(self) -> Literal["second"]: ...

class StringConflict(FirstString, SecondString, Enum):  # error: [incompatible-method-override]
    MEMBER = 1
```

### Instance, static, and class methods

Instance methods, static methods, and class methods are bound differently. Each pair can therefore
conflict even when the callable signatures look compatible.

```pyi
class InstanceMethod:
    def kind(self, value: int) -> int: ...

class StaticMethod:
    @staticmethod
    def kind(value: int) -> int: ...

class ClassMethod:
    @classmethod
    def kind(cls, value: int) -> int: ...

class InstanceStaticConflict(InstanceMethod, StaticMethod): ...  # error: [incompatible-method-override]
class ClassInstanceConflict(ClassMethod, InstanceMethod): ...  # snapshot: incompatible-method-override
class StaticClassConflict(StaticMethod, ClassMethod): ...  # error: [incompatible-method-override]
```

```snapshot
error[incompatible-method-override]: Base classes for class `ClassInstanceConflict` define method `kind` incompatibly
  --> src/mdtest_snippet.pyi:13:7
   |
10 |     def kind(cls, value: int) -> int: ...
   |         ---- `ClassMethod.kind` defined here
11 |
12 | class InstanceStaticConflict(InstanceMethod, StaticMethod): ...  # error: [incompatible-method-override]
13 | class ClassInstanceConflict(ClassMethod, InstanceMethod): ...  # snapshot: incompatible-method-override
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `ClassMethod.kind` is incompatible with `InstanceMethod.kind`
   |
  ::: src/mdtest_snippet.pyi:2:9
   |
 2 |     def kind(self, value: int) -> int: ...
   |         ---- `InstanceMethod.kind` defined here
info: `ClassMethod.kind` is a classmethod but `InstanceMethod.kind` is an instance method
info: This violates the Liskov Substitution Principle
```

### Class methods use the subclass as their receiver

The signature selected for a class method overload can depend on the class used as the receiver.
Binding through `Combined` selects the `int` overload, which conflicts with `Right.selected`.
Binding through `Compatible` selects the compatible `str` overload.

```pyi
from typing import overload

class ReceiverBase:
    @overload
    @classmethod
    def selected(cls: type[Combined]) -> int: ...
    @overload
    @classmethod
    def selected(cls) -> str: ...

class Left(ReceiverBase): ...

class Right(ReceiverBase):
    @classmethod
    def selected(cls) -> str: ...

class Combined(Left, Right): ...  # error: [incompatible-method-override]
class Compatible(Left, Right): ...
```

### Metaclass descriptors do not replace class method contracts

Looking up a class method by name on a class object can invoke a same-named descriptor on its
metaclass. The inherited contract still comes from the class method defined in the class body.

```pyi
from typing import Any

class Meta(type):
    @property
    def class_method(cls) -> Any: ...

class ReturnsInt(metaclass=Meta):
    @classmethod
    def class_method(cls) -> int: ...

class ReturnsStr:
    @classmethod
    def class_method(cls) -> str: ...

class MetaclassConflict(ReturnsInt, ReturnsStr): ...  # error: [incompatible-method-override]
```

### The implicit `object` base does not repeat an existing error

Every class eventually inherits from `object`. An otherwise empty base does not add another contract
for `__str__`: `InvalidStr` receives the ordinary override error, and `Combined` receives no second
error.

```pyi
class Empty: ...

class InvalidStr:
    def __str__(self) -> int: ...  # error: [incompatible-method-override]

class Combined(Empty, InvalidStr): ...
```

### Existing violations on generic parents are not repeated

An invalid override on a generic parent is already reported at its definition. Specializing that
parent and adding another base to a descendant must not report the same violation again.

```toml
[environment]
python-version = "3.12"

[rules]
missing-type-argument = "ignore"
```

```pyi
from typing import Generic, TypeVar

T = TypeVar("T")

class Base(Generic[T]):
    def method(self, value: object) -> None: ...

class Parent[U](Base):
    def method(self, value: U) -> None: ...  # error: [incompatible-method-override]

class Child(Parent[str], object): ...
```

### Bases with the same name are distinguished

When two bases have the same name, their qualified names make the incompatible methods clear in both
the primary message and the definition annotations.

`left.pyi`:

```pyi
class Base:
    def method(self) -> str: ...
```

`right.pyi`:

```pyi
class Base:
    def method(self) -> int: ...
```

`main.pyi`:

```pyi
from left import Base as LeftBase
from right import Base as RightBase

class Combined(LeftBase, RightBase): ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Base classes for class `Combined` define method `method` incompatibly
 --> src/main.pyi:4:7
  |
4 | class Combined(LeftBase, RightBase): ...  # snapshot: incompatible-method-override
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `left.Base.method` is incompatible with `right.Base.method`
  |
 ::: src/left.pyi:2:9
  |
2 |     def method(self) -> str: ...
  |         ------ `left.Base.method` defined here
  |
 ::: src/right.pyi:2:9
  |
2 |     def method(self) -> int: ...
  |         ------ `right.Base.method` defined here
info: incompatible return types: `str` is not assignable to `int`
info: This violates the Liskov Substitution Principle
```

### Inconsistent generic bases do not produce override errors

The type arguments are already inconsistent, so there is no resolved generic MRO to check. The same
is true for a descendant of the invalid class.

```toml
[environment]
python-version = "3.12"
```

```pyi
class User: ...
class Member(User): ...

class Base[T]:
    def method(self) -> T: ...

class UserBase(Base[User]): ...
class MemberBase(UserBase, Base[Member]): ...  # error: [invalid-generic-class]
class MemberChild(MemberBase, object): ...
```

## The entire class hierarchy is checked

If a child class's method definition is Liskov-compatible with the method definition on its parent
class, Liskov compatibility must also nonetheless be checked with respect to the method definition
on its grandparent class. This is because type checkers will treat the child class as a subtype of
the grandparent class just as much as they treat it as a subtype of the parent class, so
substitutability with respect to the grandparent class is just as important.

However, if the parent class itself already has an LSP violation with an ancestor, we do not report
the same violation for the child class. This is because the child class cannot fix the violation
without introducing a new, worse violation against its immediate parent's contract.

`stub.pyi`:

```pyi
from typing import Any

class Grandparent:
    def method(self, x: int) -> None: ...

class Parent(Grandparent):
    def method(self, x: str) -> None: ...  # snapshot: incompatible-method-override

class Child(Parent):
    # compatible with the signature of `Parent.method`, but not with `Grandparent.method`.
    # However, since `Parent.method` already violates LSP with `Grandparent.method`,
    # we don't report the same violation for `Child` -- it's inherited from `Parent`.
    def method(self, x: str) -> None: ...

class OtherChild(Parent):
    # compatible with the signature of `Grandparent.method`, but not with `Parent.method`:
    def method(self, x: int) -> None: ...  # snapshot: incompatible-method-override

class ChildWithNewViolation(Parent):
    # incompatible with BOTH `Parent.method` (str) and `Grandparent.method` (int).
    # We report the violation against the immediate parent (`Parent`), not the grandparent.
    def method(self, x: bytes) -> None: ...  # snapshot: incompatible-method-override

class GrandparentWithReturnType:
    def method(self) -> int: ...

class ParentWithReturnType(GrandparentWithReturnType):
    def method(self) -> str: ...  # snapshot: incompatible-method-override

class ChildWithReturnType(ParentWithReturnType):
    # Returns `int` again -- compatible with `GrandparentWithReturnType.method`,
    # but not with `ParentWithReturnType.method`. We report against the immediate parent.
    def method(self) -> int: ...  # snapshot: incompatible-method-override

class GradualParent(Grandparent):
    def method(self, x: Any) -> None: ...

class ThirdChild(GradualParent):
    # `GradualParent.method` is compatible with the signature of `Grandparent.method`,
    # and `ThirdChild.method` is compatible with the signature of `GradualParent.method`,
    # but `ThirdChild.method` is not compatible with the signature of `Grandparent.method`
    def method(self, x: str) -> None: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
 --> src/stub.pyi:7:9
  |
4 |     def method(self, x: int) -> None: ...
  |         ---------------------------- `Grandparent.method` defined here
5 |
6 | class Parent(Grandparent):
7 |     def method(self, x: str) -> None: ...  # snapshot: incompatible-method-override
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Grandparent.method`
info: parameter `x` has an incompatible type: `int` is not assignable to `str`
info: This violates the Liskov Substitution Principle


error[incompatible-method-override]: Invalid override of method `method`
  --> src/stub.pyi:17:9
   |
17 |     def method(self, x: int) -> None: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Parent.method`
   |
  ::: src/stub.pyi:7:9
   |
 7 |     def method(self, x: str) -> None: ...  # snapshot: incompatible-method-override
   |         ---------------------------- `Parent.method` defined here
info: parameter `x` has an incompatible type: `str` is not assignable to `int`
info: This violates the Liskov Substitution Principle


error[incompatible-method-override]: Invalid override of method `method`
  --> src/stub.pyi:22:9
   |
22 |     def method(self, x: bytes) -> None: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Parent.method`
   |
  ::: src/stub.pyi:7:9
   |
 7 |     def method(self, x: str) -> None: ...  # snapshot: incompatible-method-override
   |         ---------------------------- `Parent.method` defined here
info: parameter `x` has an incompatible type: `str` is not assignable to `bytes`
info: This violates the Liskov Substitution Principle


error[incompatible-method-override]: Invalid override of method `method`
  --> src/stub.pyi:28:9
   |
25 |     def method(self) -> int: ...
   |         ------------------- `GrandparentWithReturnType.method` defined here
26 |
27 | class ParentWithReturnType(GrandparentWithReturnType):
28 |     def method(self) -> str: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `GrandparentWithReturnType.method`
info: incompatible return types: `str` is not assignable to `int`
info: This violates the Liskov Substitution Principle


error[incompatible-method-override]: Invalid override of method `method`
  --> src/stub.pyi:33:9
   |
28 |     def method(self) -> str: ...  # snapshot: incompatible-method-override
   |         ------------------- `ParentWithReturnType.method` defined here
29 |
30 | class ChildWithReturnType(ParentWithReturnType):
31 |     # Returns `int` again -- compatible with `GrandparentWithReturnType.method`,
32 |     # but not with `ParentWithReturnType.method`. We report against the immediate parent.
33 |     def method(self) -> int: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `ParentWithReturnType.method`
info: incompatible return types: `int` is not assignable to `str`
info: This violates the Liskov Substitution Principle


error[incompatible-method-override]: Invalid override of method `method`
  --> src/stub.pyi:42:9
   |
42 |     def method(self, x: str) -> None: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Grandparent.method`
   |
  ::: src/stub.pyi:4:9
   |
 4 |     def method(self, x: int) -> None: ...
   |         ---------------------------- `Grandparent.method` defined here
info: parameter `x` has an incompatible type: `int` is not assignable to `str`
info: This violates the Liskov Substitution Principle
```

`other_stub.pyi`:

```pyi
class A:
    def get(self, default): ...

class B(A):
    def get(self, default, /): ...  # snapshot: lost-keyword-for-regular-parameter

get = 56

class C(B):
    # `get` appears in the symbol table of `C`,
    # but that doesn't confuse our diagnostic...
    foo = get

class D(C):
    # compatible with `C.get` and `B.get`, but not with `A.get`.
    # Since `B.get` already violates LSP with `A.get`, we don't report for `D`.
    def get(self, my_default): ...
```

```snapshot
error[lost-keyword-for-regular-parameter]: Override of method `get` disallows keyword arguments allowed by the method on the base class
 --> src/other_stub.pyi:5:9
  |
2 |     def get(self, default): ...
  |         ------------------ `A.get` defined here
3 |
4 | class B(A):
5 |     def get(self, default, /): ...  # snapshot: lost-keyword-for-regular-parameter
  |         ^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `A.get`
info: parameter `default` is positional-only but must also accept keyword arguments
info: This violates the Liskov Substitution Principle
```

Unannotated overrides of overloaded dunder methods should remain accepted.

```pyi
class C(list[int]):
    def __getitem__(self, key): ...
```

An invalid override of a method inherited implicitly from `object` is also reported only on the
parent. Preserving that signature does not produce another diagnostic on the child.

`object.pyi`:

```pyi
class InvalidStr:
    def __str__(self) -> int: ...  # error: [incompatible-method-override]

class PreservesInvalidStr(InvalidStr):
    def __str__(self) -> int: ...
```

## Conflicts inherited through an intermediate base

A parent can inherit incompatible method signatures without defining its own override. A child that
preserves the selected signature does not repeat that conflict. An override that changes the
selected signature still receives an error.

```pyi
class Left:
    def method(self, left): ...

class Right:
    def method(self, right): ...

class Parent(Left, Right): ...  # error: [lost-keyword-for-regular-parameter]

class Child(Parent):
    def method(self, left): ...

class ChangesSignature(Parent):
    # error: [lost-keyword-for-regular-parameter] "Definition is incompatible with `Left.method`"
    def method(self, right): ...
```

A base that inherits the selected method without the conflicting contract does not make the conflict
new. The conflict remains reported only on `Parent`, regardless of the child's base order.

```pyi
class Independent(Left): ...

class IndependentFirst(Independent, Parent):
    def method(self, left): ...

class ParentFirst(Parent, Independent):
    def method(self, left): ...
```

The existing conflict does not hide an incompatible contract introduced by another base of the
child.

```pyi
class RequiresExtra:
    def method(self, left, extra): ...

class AddsContract(Parent, RequiresExtra):
    # error: [incompatible-method-override] "Definition is incompatible with `RequiresExtra.method`"
    def method(self, left): ...
```

The same suppression applies when one of the inherited contracts is a static method with an optional
argument.

```pyi
class Static:
    @staticmethod
    def method(left=None): ...

class StaticParent(Left, Static): ...  # error: [incompatible-method-override]

class StaticChild(StaticParent):
    def method(self, left): ...
```

## An earlier base can be bypassed when resolving an inherited method

The first direct base need not supply the selected method. Here, `Child` uses `Override.method`
ahead of `Base.method`, even though `Inherited` on its own uses `Base.method`. The existing
violation on `Override` does not need another diagnostic on `Child`.

```pyi
class Base:
    def method(self, value: int): ...

class Inherited(Base): ...

class Override(Base):
    def method(self, value: str): ...  # error: [incompatible-method-override]

class Child(Inherited, Override):
    def method(self, value: str): ...
```

## Inherited conflicts bind `Self` to the parent

An inherited method's `Self` annotation refers to the parent whose hierarchy is being checked.
`Parent.method` only accepts `Parent` instances, conflicting with `AcceptsBase.method`, which
accepts any `Base` instance. Preserving that signature on `Child` does not repeat the conflict.

```pyi
from typing_extensions import Self

class Base:
    def method(self, other: Self): ...

class AcceptsBase:
    def method(self, other: Base): ...

class Parent(Base, AcceptsBase): ...  # error: [incompatible-method-override]

class Child(Parent):
    def method(self, other: Parent): ...
```

## Non-generic methods on generic classes work as expected

```toml
[environment]
python-version = "3.12"
```

```pyi
class A[T]:
    def method(self, x: T) -> None: ...

class B[T](A[T]):
    def method(self, x: T) -> None: ...  # fine

class C(A[int]):
    def method(self, x: int) -> None: ...  # fine

class D[T](A[T]):
    def method(self, x: object) -> None: ...  # fine

class E(A[int]):
    def method(self, x: object) -> None: ...  # fine

class F[T](A[T]):
    # `str` is not necessarily a supertype of `T`!
    # error: [incompatible-method-override]
    def method(self, x: str) -> None: ...

class G(A[int]):
    def method(self, x: bool) -> None: ...  # error: [incompatible-method-override]
```

## Generic methods on non-generic classes work as expected

```toml
[environment]
python-version = "3.12"
```

```pyi
from typing import Never, Self

class A:
    def method[T](self, x: T) -> T: ...

class B(A):
    def method[T](self, x: T) -> T: ...  # fine

class C(A):
    def method(self, x: object) -> Never: ...  # fine

class D(A):
    # TODO: we should emit [incompatible-method-override] here:
    # `A.method` accepts an argument of any type,
    # but `D.method` only accepts `int`s
    def method(self, x: int) -> int: ...

class A2:
    def method(self, x: int) -> int: ...

class B2(A2):
    # fine: although `B2.method()` will not always return an `int`,
    # an instance of `B2` can be substituted wherever an instance of `A2` is expected,
    # and it *will* always return an `int` if it is passed an `int`
    # (which is all that will be allowed if an instance of `A2` is expected)
    def method[T](self, x: T) -> T: ...

class C2(A2):
    def method[T: int](self, x: T) -> T: ...

class ExplicitReceiverBase:
    def method(self, x: int) -> int: ...

class ExplicitReceiverChild(ExplicitReceiverBase):
    # Binding this method adds `ExplicitReceiverChild <= T`, which is incompatible with the
    # `T = int` specialization needed to implement the base method.
    def method[T](self: T, x: T) -> T: ...  # error: [incompatible-method-override]

class D2(A2):
    # The type variable is bound to a type disjoint from `int`,
    # so the method will not accept integers, and therefore this is an invalid override
    def method[T: str](self, x: T) -> T: ...  # error: [incompatible-method-override]

class A3:
    def method(self) -> Self: ...

class B3(A3):
    def method(self) -> Self: ...  # fine

class C3(A3):
    # TODO: should this be allowed?
    # Mypy/pyright/pyrefly all allow it,
    # but conceptually it seems similar to `B4.method` below,
    # which mypy/pyrefly agree is a Liskov violation
    # (pyright disagrees as of 20/11/2025: https://github.com/microsoft/pyright/issues/11128)
    # when called on a subclass, `C3.method()` will not return an
    # instance of that subclass
    def method(self) -> C3: ...

class D3(A3):
    def method(self: Self) -> Self: ...  # fine

# These overrides would otherwise be valid, but a method returning `Self` must leave `self`
# unannotated or annotate it as `Self`.
class E3(A3):
    def method(self: E3) -> Self: ...  # error: [invalid-type-form]

class F3(A3):
    def method(self: A3) -> Self: ...  # error: [invalid-type-form]

class G3(A3):
    def method(self: object) -> Self: ...  # error: [invalid-type-form]

class H3(A3):
    # `A3.method()` can be called on any subtype of `A3`, but `H3.method()` can only be called on
    # objects that are subtypes of `str`.
    # error: [invalid-type-form]
    def method(self: str) -> Self: ...  # error: [incompatible-method-override]

class I3(A3):
    # `I3.method()` cannot be called with any inhabited type.
    # error: [invalid-type-form]
    def method(self: Never) -> Self: ...  # error: [incompatible-method-override]

class A4:
    def method[T: int](self, x: T) -> T: ...

class B4(A4):
    # TODO: we should emit `incompatible-method-override` here.
    # `A4.method` promises that if it is passed a `bool`, it will return a `bool`,
    # but this is not necessarily true for `B4.method`: if passed a `bool`,
    # it could return a non-`bool` `int`!
    def method(self, x: int) -> int: ...
```

## Overrides with `Self` return types

An inherited `Self` return type refers to the subclass on which the method is called. An override
can preserve that return type regardless of whether either method explicitly annotates `self`:

```pyi
from typing_extensions import Self

class Base:
    def implicit(self) -> Self: ...
    def explicit(self: Self) -> Self: ...

class PreservesSelf(Base):
    def implicit(self) -> Self: ...
    def explicit(self: Self) -> Self: ...

class ChangesReceiverAnnotation(Base):
    def implicit(self: Self) -> Self: ...
    def explicit(self) -> Self: ...
```

Returning the superclass is incompatible: it does not satisfy the inherited promise to return an
instance of the subclass. Adding or omitting `self: Self` does not change this:

```pyi
class ReturnsBase(Base):
    def implicit(self) -> Base: ...  # snapshot: incompatible-method-override
    def explicit(self: Self) -> Base: ...  # error: [incompatible-method-override]

class ReturnsBaseWithChangedAnnotation(Base):
    def implicit(self: Self) -> Base: ...  # error: [incompatible-method-override]
    def explicit(self) -> Base: ...  # error: [incompatible-method-override]
```

```snapshot
error[incompatible-method-override]: Invalid override of method `implicit`
  --> src/mdtest_snippet.pyi:15:9
   |
15 |     def implicit(self) -> Base: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Base.implicit`
   |
  ::: src/mdtest_snippet.pyi:4:9
   |
 4 |     def implicit(self) -> Self: ...
   |         ---------------------- `Base.implicit` defined here
info: incompatible return types: `Base` is not assignable to `ReturnsBase`
info: This violates the Liskov Substitution Principle
```

Repeating an already invalid override does not produce another diagnostic on a subclass:

```pyi
class RepeatsInvalidOverride(ReturnsBase):
    def implicit(self) -> Base: ...
    def explicit(self: Self) -> Base: ...
```

## Overrides with `Self` parameters

Repeating `other: Self` in an override narrows the parameter's bound from the base class to the
subclass. A call through a base-class reference can pass a base-class instance that the override
does not accept. We currently miss this violation for both implicit and explicit receiver
annotations. This is a known limitation tracked in
[#2255](https://github.com/astral-sh/ty/issues/2255), related to the broader
[generic override limitation](https://github.com/astral-sh/ty/issues/4133):

```pyi
from typing_extensions import Self

class Base:
    def implicit(self, other: Self) -> None: ...
    def explicit(self: Self, other: Self) -> None: ...

class PreservesSelf(Base):
    # TODO: Emit `incompatible-method-override` for narrowing `other`.
    def implicit(self, other: Self) -> None: ...
    # TODO: Emit `incompatible-method-override` for narrowing `other`.
    def explicit(self: Self, other: Self) -> None: ...

class ChangesReceiverAnnotation(Base):
    # TODO: Emit `incompatible-method-override` for narrowing `other`.
    def implicit(self: Self, other: Self) -> None: ...
    # TODO: Emit `incompatible-method-override` for narrowing `other`.
    def explicit(self, other: Self) -> None: ...
```

An override cannot replace the `Self` parameter with an unrelated type:

```pyi
class Incompatible(Base):
    def implicit(self, other: int) -> None: ...  # error: [incompatible-method-override]
    def explicit(self: Self, other: int) -> None: ...  # error: [incompatible-method-override]
```

For generic superclasses, we use the inherited specialization of the class's type parameters, but
still miss the narrowing of `other: Self`:

```toml
[environment]
python-version = "3.12"
```

```pyi
class GenericBase[T]:
    def method(self, other: Self, value: T) -> Self: ...

class Specialized(GenericBase[int]):
    # TODO: Emit `incompatible-method-override` for narrowing `other`.
    def method(self, other: Self, value: int) -> Self: ...

class IncompatibleSpecialization(GenericBase[int]):
    def method(self, other: Self, value: str) -> Self: ...  # error: [incompatible-method-override]
```

## Protocol annotations on mixin receivers

A mixin can annotate `self` with a protocol that the mixin itself does not implement. An override
can keep that annotation or omit it:

```pyi
from typing import Protocol, overload

class HasValue(Protocol):
    value: int

class Mixin:
    def method(self: HasValue, argument: int) -> None: ...

class SameReceiver(Mixin):
    def method(self: HasValue, argument: int) -> None: ...

class ImplicitReceiver(Mixin):
    def method(self, argument: int) -> None: ...
```

A subclass that provides the required protocol member can call the annotated method normally:

```pyi
class ImplementsProtocol(Mixin):
    value: int
    def method(self: HasValue, argument: int) -> None: ...

receiver: HasValue = ImplementsProtocol()
ImplementsProtocol().method(1)
```

An override cannot require an unrelated protocol or change the type of an argument accepted by the
mixin:

```pyi
class HasOtherValue(Protocol):
    other_value: str

class InvalidReceiver(Mixin):
    def method(self: HasOtherValue, argument: int) -> None: ...  # error: [incompatible-method-override]

class InvalidArgument(Mixin):
    value: int
    def method(self: HasValue, argument: str) -> None: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `method`
  --> src/mdtest_snippet.pyi:28:9
   |
28 |     def method(self: HasValue, argument: str) -> None: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Mixin.method`
   |
  ::: src/mdtest_snippet.pyi:7:9
   |
 7 |     def method(self: HasValue, argument: int) -> None: ...
   |         --------------------------------------------- `Mixin.method` defined here
info: parameter `argument` has an incompatible type: `int` is not assignable to `str`
info: This violates the Liskov Substitution Principle
```

The receiver annotation can also accept more than one protocol:

```pyi
class UnionMixin:
    def method(self: HasValue | HasOtherValue, argument: int) -> None: ...

class SameUnionReceiver(UnionMixin):
    def method(self: HasValue | HasOtherValue, argument: int) -> None: ...
```

Overloaded mixin methods need the same treatment for every receiver-specific overload:

```pyi
# TODO: We should emit an `incompatible-method-override` diagnostic on the second
# `InvalidOverloadedReceiver.method` overload. Both overload sets need to be
# compared within the `HasValue` receiver domain instead of being filtered
# against the concrete mixin subclass.
class OverloadedMixin:
    @overload
    def method(self: HasValue, argument: int) -> None: ...
    @overload
    def method(self: HasValue, argument: str) -> None: ...

class InvalidOverloadedReceiver(OverloadedMixin):
    @overload
    def method(self: HasValue, argument: int) -> None: ...
    @overload
    def method(self: HasValue, argument: bytes) -> None: ...
```

The protocol may include the overridden method itself. This must not cause a valid implementation to
be rejected while checking the override:

```pyi
class Container(Protocol):
    def __contains__(self, key: str) -> bool: ...
    def method(self) -> None: ...

class ContainerMixin:
    def method(self: Container) -> None: ...

class ImplementsContainer(ContainerMixin):
    def __contains__(self, key: str) -> bool: ...
    def method(self: Container) -> None: ...

container: Container = ImplementsContainer()
ImplementsContainer().method()
```

## Generic instance-method receivers

An instance method can relate its receiver and return type using a bounded type variable. An
override can express the same relationship with `Self`:

```pyi
from typing import TypeVar
from typing_extensions import Self

InstanceT = TypeVar("InstanceT", bound="InstanceBase")

class InstanceBase:
    def clone(self: InstanceT) -> InstanceT: ...

class InstanceChild(InstanceBase):
    def clone(self: Self) -> Self: ...
```

## Overrides with a type variable shared by the receiver and an argument

`Base.remove` accepts `3`. Both overrides use the receiver's key type for the `key` parameter, so a
map with `bool` keys rejects that same call.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any, Generic, TypeVar

class Base:
    def remove(self, key: int) -> None: ...

V = TypeVar("V", covariant=True)
K = TypeVar("K", bound=bool, covariant=True)
T = TypeVar("T", bound=bool)

class LegacyMap(Base, Generic[V, K]):
    # error: [incompatible-method-override]
    def remove(self: "LegacyMap[Any, T]", key: T) -> None: ...

class Map[V, K: bool](Base):
    # error: [incompatible-method-override]
    def remove[T: bool](self: "Map[Any, T]", key: T) -> None: ...

def check(legacy: LegacyMap[int, bool], modern: Map[int, bool]):
    legacy.remove(3)  # error: [invalid-argument-type]
    modern.remove(3)  # error: [invalid-argument-type]
```

The same receiver annotations permit every specialization of each subclass. The override is valid
when its key parameter accepts every `int`.

```py
class LegacyIntMap(Base, Generic[V, K]):
    def remove(self: "LegacyIntMap[Any, T]", key: int) -> None: ...  # ok

class IntMap[V, K: bool](Base):
    def remove[T: bool](self: "IntMap[Any, T]", key: int) -> None: ...  # ok
```

## Generic methods on generic classes work as expected

```toml
[environment]
python-version = "3.12"
```

```pyi
from typing import Never

class A[T]:
    def method[S](self, x: T, y: S) -> S: ...

class B[T](A[T]):
    def method[S](self, x: T, y: S) -> S: ...  # fine

class C(A[int]):
    def method[S](self, x: int, y: S) -> S: ...  # fine

class D[T](A[T]):
    def method[S](self, x: object, y: S) -> S: ...  # fine

class E(A[int]):
    def method[S](self, x: object, y: S) -> S: ...  # fine

class F(A[int]):
    def method(self, x: object, y: object) -> Never: ...  # fine

class A2[T]:
    def method(self, x: T, y: int) -> int: ...

class B2[T](A2[T]):
    def method[S](self, x: T, y: S) -> S: ...  # fine
```

## Fully qualified names are used in diagnostics where appropriate

`one.pyi`:

```pyi
class A:
    def foo(self, x): ...
```

`two.pyi`:

```pyi
import one

class A(one.A):
    def foo(self, y): ...  # snapshot: lost-keyword-for-regular-parameter
```

```snapshot
error[lost-keyword-for-regular-parameter]: Override of method `foo` disallows keyword arguments allowed by the method on the base class
 --> src/two.pyi:4:9
  |
4 |     def foo(self, y): ...  # snapshot: lost-keyword-for-regular-parameter
  |         ^^^^^^^^^^^^ Definition is incompatible with `one.A.foo`
  |
 ::: src/one.pyi:2:9
  |
2 |     def foo(self, x): ...
  |         ------------ `one.A.foo` defined here
info: the parameter named `y` does not match `x` (and can be used as a keyword parameter)
info: This violates the Liskov Substitution Principle
```

## Excluded methods

Certain special constructor methods are excluded from Liskov checks. None of the following classes
cause us to emit any errors, therefore:

```toml
# This is so that the dataclasses machinery will generate `__replace__` methods for us
# (the synthesized `__replace__` methods should not be reported as invalid overrides!)
[environment]
python-version = "3.13"
```

```pyi
from dataclasses import dataclass, InitVar
from typing_extensions import Self

class Grandparent: ...

class Parent(Grandparent):
    def __new__(cls, x: int) -> Self: ...
    def __init__(self, x: int) -> None: ...

class Child(Parent):
    def __new__(cls, x: str, y: str) -> Self: ...
    def __init__(self, x: str, y: str) -> Self: ...

@dataclass(init=False)
class DataSuper:
    x: InitVar[int]

    def __post_init__(self, x: int) -> None:
        self.x = x

@dataclass(init=False)
class DataSub(DataSuper):
    y: InitVar[str]

    def __post_init__(self, x: int, y: str) -> None:
        self.y = y
        super().__post_init__(x)
```

## Functions assigned in a class body

A function assigned in a class body is bound as a method. It can conflict with a method definition
in either base order.

```pyi
def returns_str(self) -> str: ...

class Assigned:
    method = returns_str

class Defined:
    def method(self) -> int: ...

class AssignedFirst(Assigned, Defined): ...  # error: [incompatible-method-override]
class AssignedSecond(Defined, Assigned): ...  # error: [incompatible-method-override]
```

## Edge case: function defined in another module and then assigned in a class body

`foo.pyi`:

```pyi
def x(self, y: str): ...
```

`bar.pyi`:

```pyi
import foo

class A:
    def x(self, y: int): ...

class B(A):
    x = foo.x  # snapshot: incompatible-method-override

class C:
    x = foo.x

class D(C):
    def x(self, y: int): ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `x`
 --> src/bar.pyi:7:5
  |
4 |     def x(self, y: int): ...
  |         --------------- `A.x` defined here
5 |
6 | class B(A):
7 |     x = foo.x  # snapshot: incompatible-method-override
  |     ^^^^^^^^^ Definition is incompatible with `A.x`
  |
 ::: src/foo.pyi:1:5
  |
1 | def x(self, y: str): ...
  |     --------------- Signature of `B.x`
info: parameter `y` has an incompatible type: `int` is not assignable to `str`
info: This violates the Liskov Substitution Principle


error[incompatible-method-override]: Invalid override of method `x`
  --> src/bar.pyi:13:9
   |
10 |     x = foo.x
   |     --------- `C.x` defined here
11 |
12 | class D(C):
13 |     def x(self, y: int): ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^ Definition is incompatible with `C.x`
   |
  ::: src/foo.pyi:1:5
   |
 1 | def x(self, y: str): ...
   |     --------------- Signature of `C.x`
info: parameter `y` has an incompatible type: `str` is not assignable to `int`
info: This violates the Liskov Substitution Principle
```

## Bad override of `__eq__`

```py
class Bad:
    x: int
    def __eq__(self, other: "Bad") -> bool:  # snapshot: incompatible-method-override
        return self.x == other.x
```

```snapshot
error[incompatible-method-override]: Invalid override of method `__eq__`
   --> src/mdtest_snippet.py:3:9
    |
  3 |     def __eq__(self, other: "Bad") -> bool:  # snapshot: incompatible-method-override
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `object.__eq__`
    |
   ::: stdlib/builtins.pyi:150:9
    |
150 |     def __eq__(self, value: object, /) -> bool: ...
    |         -------------------------------------- `object.__eq__` defined here
info: parameter `value` has an incompatible type: `object` is not assignable to `Bad`
info: This violates the Liskov Substitution Principle
help: It is recommended for `__eq__` to work with arbitrary objects, for example:
help: 
help:     def __eq__(self, other: object) -> bool:
help:         if not isinstance(other, Bad):
help:             return False
help:         return <logic to compare two `Bad` instances>
help: 
```

## Hash method overrides

Override checking on `__hash__` methods is inherently unsound in Python, because `object` declares a
`__hash__` method of type `(self) -> int`, making it hashable, but subclasses are explicitly allowed
to set `__hash__ = None` to disable hashability -- which is Liskov-unsafe. Thus we have to make a
policy decision about what exactly to enforce on `__hash__` overrides. We choose to require that a
`__hash__` method must either have type `(self) -> int` (or a subtype), or be `None` to disable
hashing. This same contract applies to all `__hash__` methods, regardless of the signatures declared
by base classes.

```pyi
class Hashable:
    def __hash__(self) -> int: ...  # ok

class InvalidHash:
    def __hash__(self) -> str: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid `__hash__` definition
 --> src/mdtest_snippet.pyi:5:9
  |
5 |     def __hash__(self) -> str: ...  # snapshot: incompatible-method-override
  |         ^^^^^^^^ Expected `(() -> int) | None`
info: type `bound method InvalidHash.__hash__() -> str` is not assignable to any element of the union `(() -> int) | None`
info: ├── incompatible return types: `str` is not assignable to `int`
info: └── ... omitted 1 union element without additional context
```

```pyi
class InvalidParameters:
    def __hash__(self, extra: int) -> int: ...  # error: [incompatible-method-override]

class NonCallable:
    __hash__ = 42  # error: [incompatible-method-override]

class Unhashable:
    __hash__ = None  # ok
```

## Restoring hashability

A subclass can replace a narrower hash signature, disable hashing, or restore it. Inherited
annotations do not constrain the replacement or its inferred type:

```pyi
from typing import Callable, ClassVar

class NarrowHash:
    __hash__: ClassVar[Callable[..., bool]]

class Assigned(NarrowHash):
    __hash__ = object.__hash__  # ok

reveal_type(Assigned.__hash__)  # revealed: def __hash__(self) -> int

class Unhashable(Assigned):
    __hash__ = None  # ok

class Restored(Unhashable):
    def __hash__(self) -> int: ...  # ok
```

The inherited `ClassVar` still prevents assignment through an instance:

```pyi
Assigned().__hash__ = object.__hash__  # error: [invalid-attribute-access]
```

## Restoring hashability with callable objects

A callable object assigned to `__hash__` keeps its own calling convention. Its `__call__` method
receives the callable object, with no additional argument for the object being hashed:

```py
from typing import ClassVar

class Unhashable:
    __hash__: ClassVar[None] = None

class HashCallable:
    def __call__(self) -> int:
        return 0

class Restored(Unhashable):
    __hash__ = HashCallable()  # ok
```

An incompatible return type makes the replacement invalid:

```py
class StringHashCallable:
    def __call__(self) -> str:
        return "invalid"

class InvalidReturn(Unhashable):
    __hash__ = StringHashCallable()  # error: [incompatible-method-override]
```

## Optional hash methods

A class can declare that hashing is either disabled or provided by a compatible callable. The
callable alternative must still return an `int`:

```py
from typing import Callable, ClassVar

class OptionalHash:
    __hash__: ClassVar[Callable[..., int] | None]  # ok

class InvalidOptionalHash:
    __hash__: ClassVar[Callable[..., str] | None]  # error: [incompatible-method-override]
```

## Final hash definitions

Finality still prevents subclasses from replacing a hash definition, including when changing whether
hashing is enabled:

```pyi
from typing import Final, final

class Unhashable:
    __hash__: Final = None

class RestoreFinalVariable(Unhashable):
    __hash__ = object.__hash__  # error: [override-of-final-variable]

class Hashable:
    @final
    def __hash__(self) -> int: ...

class DisableFinalMethod(Hashable):
    __hash__ = None  # error: [override-of-final-method]
```

## Class-private names do not override

```py
class X:
    def __get_value(self) -> int:
        return 0

class Y(X):
    def __get_value(self) -> str:
        return "s"
```

## Synthesized methods

`NamedTuple` classes and dataclasses both have methods generated at runtime that do not have
source-code definitions. There are several scenarios to consider here:

1. A synthesized method on a superclass is overridden by a "normal" (not synthesized) method on a
    subclass
1. A "normal" method on a superclass is overridden by a synthesized method on a subclass
1. A synthesized method on a superclass is overridden by a synthesized method on a subclass

```pyi
from dataclasses import dataclass
from typing import NamedTuple

@dataclass(order=True)
class Foo:
    x: int

class Bar(Foo):  # error: [subclass-of-dataclass-with-order]
    def __lt__(self, other: Bar) -> bool: ...  # error: [incompatible-method-override]

# Specifying `order=True` on the subclass means that comparison methods are generated for the
# subclass, but cross-class comparisons with the parent still raise `TypeError` at runtime.
# TODO: We should also emit `incompatible-method-override` diagnostics for each generated
# comparison method since they have incompatible signatures.
@dataclass(order=True)
class Bar2(Foo):  # error: [subclass-of-dataclass-with-order]
    y: str

# Although this class does not override any methods of `Foo`, the design of the
# `order=True` stdlib dataclasses feature itself violates the Liskov Substitution
# Principle! Instances of `Bar3` cannot be substituted wherever an instance of `Foo` is
# expected, because the generated `__lt__` method on `Foo` raises an error unless the r.h.s.
# and `l.h.s.` have exactly the same `__class__` (it does not permit instances of `Foo` to
# be compared with instances of subclasses of `Foo`).
class Bar3(Foo): ...  # error: [subclass-of-dataclass-with-order]

class Eggs:
    def __lt__(self, other: Eggs) -> bool: ...

# TODO: the generated `Ham.__lt__` method here incompatibly overrides `Eggs.__lt__`.
# We could consider emitting a diagnostic here. As of 2025-11-21, mypy reports a
# diagnostic here but pyright and pyrefly do not.
@dataclass(order=True)
class Ham(Eggs):
    x: int

class Baz(NamedTuple):
    x: int

class Spam(Baz):
    def _asdict(self) -> tuple[int, ...]: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `_asdict`
  --> src/mdtest_snippet.pyi:41:9
   |
41 |     def _asdict(self) -> tuple[int, ...]: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Baz._asdict`
info: incompatible return types: `tuple[int, ...]` is not assignable to `dict[str, Any]`
info: This violates the Liskov Substitution Principle
info: `Baz._asdict` is a generated method created because `Baz` inherits from `typing.NamedTuple`
  --> src/mdtest_snippet.pyi:37:7
   |
37 | class Baz(NamedTuple):
   |       ^^^^^^^^^^^^^^^ Definition of `Baz`
```

## Functional named tuple methods

Named tuples created with the functional syntax also expose generated method signatures.

```pyi
from typing import NamedTuple

Base = NamedTuple("Base", [("value", int)])

class Compatible(Base):
    def _asdict(self) -> dict[str, int]: ...  # ok

class Incompatible(Base):
    def _asdict(self) -> int: ...  # error: [incompatible-method-override]
```

## Staticmethods and classmethods

Methods decorated with `@staticmethod` or `@classmethod` are checked in much the same way as other
methods.

```pyi
class Parent:
    def instance_method(self, x: int) -> int: ...
    @classmethod
    def class_method(cls, x: int) -> int: ...
    @staticmethod
    def static_method(x: int) -> int: ...

class GoodChild1(Parent):
    @classmethod
    def class_method(cls, x: int) -> int: ...
    @staticmethod
    def static_method(x: int) -> int: ...

class GoodChild2(Parent):
    @classmethod
    def class_method(cls, x: object) -> bool: ...
    @staticmethod
    def static_method(x: object) -> bool: ...
```

When the types are incompatible, we report an error:

```pyi
class BadTypesA(Parent):
    @classmethod
    def class_method(cls, x: bool) -> object: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `class_method`
  --> src/mdtest_snippet.pyi:21:9
   |
21 |     def class_method(cls, x: bool) -> object: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Parent.class_method`
   |
  ::: src/mdtest_snippet.pyi:4:9
   |
 4 |     def class_method(cls, x: int) -> int: ...
   |         -------------------------------- `Parent.class_method` defined here
info: incompatible return types: `object` is not assignable to `int`
info: This violates the Liskov Substitution Principle
```

```pyi
class BadTypesB(Parent):
    @staticmethod
    def static_method(x: bool) -> object: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `static_method`
  --> src/mdtest_snippet.pyi:24:9
   |
24 |     def static_method(x: bool) -> object: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Parent.static_method`
   |
  ::: src/mdtest_snippet.pyi:6:9
   |
 6 |     def static_method(x: int) -> int: ...
   |         ---------------------------- `Parent.static_method` defined here
info: incompatible return types: `object` is not assignable to `int`
info: This violates the Liskov Substitution Principle
```

We explicitly allow overwriting between instance methods, staticmethods and classmethods, as long as
the "bound" signatures (when accessed on an instance) are compatible. See
<https://github.com/astral-sh/ty/issues/4341> for why this is not sound in all cases. In the future,
we might want to consider adding a new (strict) rule to disallow overwriting of instance methods
with classmethod/staticmethods, and vice-versa, in particular.

```pyi
class GoodChild3A(Parent):
    @staticmethod
    def instance_method(x: int) -> int: ...

class GoodChild3B(Parent):
    @classmethod
    def instance_method(cls, x: int) -> int: ...

class GoodChild3C(Parent):
    def class_method(self, x: int) -> int: ...

class GoodChild3D(Parent):
    @staticmethod
    def class_method(x: int) -> int: ...

class GoodChild3E(Parent):
    def static_method(self, x: int) -> int: ...

class GoodChild3F(Parent):
    @classmethod
    def static_method(cls, x: int) -> int: ...
```

However, if the signature does not match, we emit a useful error message:

```pyi
class BadSignature1(Parent):
    @staticmethod
    def instance_method(self, x: int) -> int: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `instance_method`
  --> src/mdtest_snippet.pyi:48:9
   |
48 |     def instance_method(self, x: int) -> int: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Parent.instance_method`
   |
  ::: src/mdtest_snippet.pyi:2:9
   |
 2 |     def instance_method(self, x: int) -> int: ...
   |         ------------------------------------ `Parent.instance_method` defined here
info: `BadSignature1.instance_method` is a staticmethod but `Parent.instance_method` is an instance method
info: the parameter named `self` does not match `x` (and can be used as a keyword parameter)
info: This violates the Liskov Substitution Principle
```

## Explicitly annotated classmethod receivers

An explicitly annotated `cls` can specialize the class receiver and return type. A subclass can also
replace a bounded type variable on the class receiver with `Self` while preserving compatible
arguments:

```pyi
from typing import Any, TypeVar
from typing_extensions import Self

class Event:
    @classmethod
    def deserialize(cls: type[Event], data: dict[str, object]) -> Event: ...

class SwapEvent(Event):
    @classmethod
    def deserialize(cls: type[SwapEvent], data: dict[str, object]) -> SwapEvent: ...

class Context:
    @classmethod
    def get(cls: type[Self]) -> Self | None: ...

class SettingsContext(Context):
    @classmethod
    def get(cls) -> SettingsContext | None: ...

ItemT = TypeVar("ItemT", bound="Item")

class Item:
    @classmethod
    def from_component(cls: type[ItemT], component: object) -> ItemT: ...

class DynamicItem(Item):
    @classmethod
    def from_component(cls: type[Self], component: object) -> Self: ...
```

The override can also specialize a gradual parameter or accept additional keyword arguments:

```pyi
ModelT = TypeVar("ModelT", bound="BaseModel")

class BaseModel:
    @classmethod
    def validate(cls: type[ModelT], value: Any) -> Any: ...
    @classmethod
    def strategy(cls: type[ModelT], *, size: int | None = None) -> Any: ...
    @classmethod
    def example(cls: type[ModelT], *, size: int | None = None) -> Any: ...

class FrameModel(BaseModel):
    @classmethod
    def validate(cls: type[Self], value: int) -> Self: ...
    @classmethod
    def strategy(cls: type[Self], **kwargs: Any) -> Any: ...
    @classmethod
    def example(cls: type[Self], **kwargs: Any) -> Self: ...
```

Narrowing a non-gradual argument accepted by the superclass remains an invalid override for both
generic and concrete class receivers:

```pyi
class InvalidDynamicItem(Item):
    @classmethod
    # error: [incompatible-method-override]
    def from_component(cls: type[Self], component: int) -> Self: ...

class InvalidSwapEvent(Event):
    @classmethod
    # error: [incompatible-method-override]
    def deserialize(cls: type[InvalidSwapEvent], data: dict[str, int]) -> InvalidSwapEvent: ...
```

## Classmethod overrides with `Self`

In a class method, `Self` refers to an instance, while `cls` is a class object. A caller with a
`type[Base]` reference can pass a `Base` instance as `other`, so narrowing that parameter to the
subclass's `Self` is invalid. We currently miss this violation with or without an explicit
`cls: type[Self]` annotation:

```pyi
from typing_extensions import Self

class Base:
    @classmethod
    def compare(cls, other: Self) -> None: ...
    @classmethod
    def copy(cls) -> Self: ...

class ImplicitReceiver(Base):
    @classmethod
    # TODO: Emit `incompatible-method-override` for narrowing `other`.
    def compare(cls, other: Self) -> None: ...

class ExplicitReceiver(Base):
    @classmethod
    # TODO: Emit `incompatible-method-override` for narrowing `other`.
    def compare(cls: type[Self], other: Self) -> None: ...
```

An override that returns the superclass does not satisfy the inherited `Self` return type:

```pyi
class ReturnsBase(Base):
    @classmethod
    def copy(cls) -> Base: ...  # error: [incompatible-method-override]
```

## Overloaded methods with positional-only parameters with defaults

When a base class has an overloaded method where one overload accepts only keyword arguments
(`**kwargs`), and the subclass overrides it with a positional-only parameter that has a default, the
override should be valid because callers can still call it without positional arguments.

```pyi
from typing import overload

class Base:
    @overload
    def method(self, x: int, /) -> None: ...
    @overload
    def method(self, **kwargs: int) -> None: ...
    def method(self, *args, **kwargs) -> None: ...

class GoodChild(Base):
    # This should be fine: the positional-only parameter has a default,
    # so calls like `obj.method(a=1)` are still valid
    def method(self, x: int = 0, /, **kwargs: int) -> None: ...

class BadChild(Base):
    # `x` has no default, so `obj.method(a=1)` would fail
    def method(self, x: int, /, **kwargs: int) -> None: ...  # error: [incompatible-method-override]
```

## Incompatible returns in an overloaded override

The overloads accept both argument types from the base method, but only one returns a string. The
diagnostic identifies the incompatible return type.

```pyi
from typing import overload

class Base:
    def get(self, x: int | bytes) -> str: ...

class Child(Base):
    @overload
    def get(self, x: int) -> bytes: ...
    @overload
    def get(self, x: bytes) -> str: ...  # snapshot: incompatible-method-override
```

```snapshot
error[incompatible-method-override]: Invalid override of method `get`
  --> src/mdtest_snippet.pyi:10:9
   |
10 |     def get(self, x: bytes) -> str: ...  # snapshot: incompatible-method-override
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^ Definition is incompatible with `Base.get`
   |
  ::: src/mdtest_snippet.pyi:4:9
   |
 4 |     def get(self, x: int | bytes) -> str: ...
   |         -------------------------------- `Base.get` defined here
info: element `bytes` of union `bytes | str` is not assignable to `str`
info: This violates the Liskov Substitution Principle
```

## Definitely bound members with no reachable definitions(!)

We don't emit a Liskov-violation diagnostic here, but if you're writing code like this, you probably
have bigger problems:

```py
from __future__ import annotations

class MaybeEqWhile:
    # error: [redundant-condition] "always truthy"
    while ...:
        def __eq__(self, other: MaybeEqWhile) -> bool:
            return True
```

## Overloaded generic receivers remain visible to override checks

An override must still be checked against every applicable receiver-specialized overload when the
subclass retains a covariant type parameter. A `str` receiver matches both the `str` and `object`
overloads, so accepting only `str` is invalid. A two-item receiver excludes the one-item overload,
so matching only that excluded overload is also invalid.

```toml
[environment]
python-version = "3.12"
```

```pyi
from typing import Any, Generic, TypeVar, overload

ValueCo = TypeVar("ValueCo", covariant=True)
ShapeCo = TypeVar("ShapeCo", covariant=True)

class Receiver(Generic[ValueCo, ShapeCo]):
    @overload
    def by_value(self: "Receiver[str, Any]", value: str) -> None: ...
    @overload
    def by_value(self: "Receiver[object, Any]", value: object) -> None: ...
    @overload
    def by_shape(self: "Receiver[Any, tuple[str]]", value: str) -> None: ...
    @overload
    def by_shape(self: "Receiver[Any, tuple[str, str]]", value: bytes) -> None: ...

class NarrowValueOverride(Receiver[str, ShapeCo], Generic[ShapeCo]):
    def by_value(self, value: str) -> None: ...  # error: [incompatible-method-override]

class WrongShapeOverride(Receiver[ValueCo, tuple[str, str]], Generic[ValueCo]):
    def by_shape(self, value: str) -> None: ...  # error: [incompatible-method-override]
```

## Equivalent overloaded protocol receivers are valid overrides

A generic implementation can restate a protocol's receiver-specialized overload set using its own
receiver type without changing the method contract.

```py
from typing import Generic, Protocol, TypeVar, overload

T = TypeVar("T")
TContra = TypeVar("TContra", contravariant=True)

class TaskStatus(Protocol[TContra]):
    @overload
    def started(self: "TaskStatus[None]") -> None: ...
    @overload
    def started(self, value: TContra) -> None: ...

class ConcreteStatus(Generic[T], TaskStatus[T]):
    @overload
    def started(self: "ConcreteStatus[None]") -> None: ...
    @overload
    def started(self: "ConcreteStatus[T]", value: T) -> None: ...
    def started(self, value: T | None = None) -> None: ...
```

## Explicit staticmethod wrappers

Assigning `staticmethod(function)` exposes the function's signature. An override can wrap a
different function with a compatible signature, just as an `@staticmethod` definition can.

```py
def first(value: int) -> int:
    return value

def second(value: int) -> int:
    return value + 1

def incompatible(value: str) -> str:
    return value

class Base:
    method = staticmethod(first)

class Compatible(Base):
    method = staticmethod(second)

class Incompatible(Base):
    method = staticmethod(incompatible)  # error: [incompatible-attribute-override]

Base.method = staticmethod(second)
reveal_type(Compatible().method(1))  # revealed: int
```

## Attribute value types

An overriding attribute must expose a value compatible with the superclass annotation. Disabling
`incompatible-mutable-override` permits mutable narrowing, but incompatible readable types are still
rejected.

```toml
[rules]
incompatible-mutable-override = "ignore"
```

```py
class AttributeBase:
    value: int

class IncompatibleAttribute(AttributeBase):
    value: str  # snapshot: incompatible-attribute-override

class InitializedAttribute(AttributeBase):
    value = 1

class NarrowedAttribute(AttributeBase):
    value: bool  # ok
```

```snapshot
error[incompatible-attribute-override]: Invalid override of attribute `value`
 --> src/mdtest_snippet.py:5:5
  |
2 |     value: int
  |     ----- `AttributeBase.value` declared here
3 |
4 | class IncompatibleAttribute(AttributeBase):
5 |     value: str  # snapshot: incompatible-attribute-override
  |     ^^^^^ Type `str` is not assignable to inherited type `int`
```

## Nested class overrides

A subclass of `Base` can override its read-only nested class `Inner` with a subclass of
`Base.Inner`, but not with an unrelated class.

```py
class Base:
    class Inner: ...

class Compatible(Base):
    class Inner(Base.Inner): ...  # ok

class Incompatible(Base):
    class Inner: ...  # error: [incompatible-attribute-override]
```

An override can add writes. Once an attribute is writable, a further override must preserve those
writes.

```py
class Writable(Base):
    Inner: type[Base.Inner] = Base.Inner  # ok

class ReadOnly(Writable):
    class Inner(Base.Inner): ...  # error: [incompatible-attribute-override]
```

The override also preserves class access. Accessing a property on the class returns the property
object, even if its getter returns the right type on instances.

```py
class PropertyOverride(Base):
    @property
    def Inner(self) -> type[Base.Inner]:  # error: [incompatible-property-override]
        return Base.Inner
```

## Overriding setter-only nested descriptors

A nested class whose metaclass defines only `__set__` exposes the class object on reads. A
replacement descriptor that returns the same class must still accept the inherited setter's values.

```py
class Setter(type):
    def __set__(cls, instance: object, value: int) -> None: ...

class Base:
    class Inner(metaclass=Setter): ...

class StrSetter(type):
    def __get__(cls, instance: object, owner: type | None = None) -> type[Base.Inner]:
        return Base.Inner

    def __set__(cls, instance: object, value: str) -> None: ...

class Child(Base):
    class Inner(metaclass=StrSetter): ...  # error: [incompatible-mutable-override]
```

A receiver annotation does not replace the setter contract of a descriptor stored on the class.

```py
class Annotated:
    Inner: type[Base.Inner] = Base.Inner

    def __init__(self):
        self.Inner: type[Base.Inner]

class AnnotatedChild(Annotated):
    class Inner(metaclass=StrSetter): ...  # error: [incompatible-mutable-override]
```

## Annotated attributes with class defaults

A class-body default does not erase an annotation's contract. Both the default and a later instance
assignment must respect the declared type. Unannotated defaults still inherit their annotation.

```py
class Initialized:
    value: int = 1

class Uninitialized(Initialized):
    value: str  # error: [incompatible-attribute-override]

class Declared:
    value: int

class WithDefault(Declared):
    value: str = ""  # error: [incompatible-attribute-override]

class Compatible(Declared):
    value: int = 2  # ok

class InheritsAnnotation(Declared):
    value = 1  # ok
```

## Inherited annotations and instance assignments

An instance assignment does not narrow an inherited annotation. Overrides in later subclasses use
the declared type, just like ordinary attribute reads and writes, whether or not the base provides a
class default.

```py
class Base:
    value: str | None
    defaulted: str | None = None

class Middle(Base):
    value = "middle"
    defaulted = "middle"

    def reset(self):
        self.value = "middle"
        self.defaulted = "middle"

class Child(Middle):
    value = "child"  # ok
    defaulted = "child"  # ok

def clear(obj: Middle):
    reveal_type(obj.value)  # revealed: str | None
    reveal_type(obj.defaulted)  # revealed: str | None
    obj.value = None  # ok
    obj.defaulted = None  # ok

class Incompatible(Middle):
    value: int = 1  # error: [incompatible-attribute-override]

class Narrower(Middle):
    value: str = "narrower"  # error: [incompatible-mutable-override]
```

## Inherited attribute conflicts

An override is checked against each applicable ancestor, but a subclass does not introduce a
conflict its parent already had. A conflict with an unrelated base still needs to be checked.

```py
class Base:
    value: int

class Parent(Base):
    value: str  # error: [incompatible-attribute-override]

class Child(Parent):
    value: str  # ok

class Unrelated:
    value: bytes

class Multiple(Parent, Unrelated):
    value: str  # error: [incompatible-attribute-override]
```

Read-only properties follow the same rule, including when the child repeats a covariant narrowing
that is still incompatible with the grandparent.

```py
class PropertyBase:
    @property
    def value(self) -> str:
        return ""

class PropertyParent(PropertyBase):
    @property
    def value(self) -> int:  # error: [incompatible-property-override]
        return 1

class PropertyChild(PropertyParent):
    @property
    def value(self) -> bool:  # ok
        return True
```

## Inherited attribute conflicts through instance assignments

An ordinary assignment in an intermediate class does not introduce a new declaration. A later
subclass can repeat the inherited annotation without reporting its existing conflict again, whether
the annotation appears in the class body or in a method. New conflicts are still rejected.

```py
class Base:
    value: int

class Bad(Base):
    value: str  # error: [incompatible-attribute-override]

class Bridge(Bad):
    def reset(self) -> None:
        self.value = ""

class ClassBody(Bridge):
    value: str  # ok

class Receiver(Bridge):
    def __init__(self) -> None:
        self.value: str = ""  # ok

class NewClassBodyConflict(Bridge):
    value: bytes  # error: [incompatible-attribute-override]

class NewReceiverConflict(Bridge):
    def __init__(self) -> None:
        self.value: bytes = b""  # error: [incompatible-attribute-override]
```

## Inferred attributes against declared read types

An inferred default still has a readable value. When it comes from another base, that value must
satisfy a declared read type. Its inferred literal type does not narrow the writes promised by the
base.

```py
class Declared:
    value: int = 0

class Number:
    value = 1

class Text:
    value = "text"

class Compatible(Number, Declared): ...  # no diagnostic
class Incompatible(Text, Declared): ...  # error: [incompatible-attribute-override]
```

## Inferred instance assignments keep inherited declarations

An unannotated instance assignment is checked against an annotation in its own base classes. It does
not introduce a new type in a later subclass. In particular, a valid TypedDict initializer must not
be rechecked as an ordinary `dict`.

```py
from typing import TypedDict

class Context(TypedDict, total=False):
    source: str

class Flow:
    context: Context

class Firmware(Flow):
    def __init__(self) -> None:
        self.context = {}  # no diagnostic

class Options(Flow): ...
class Combined(Options, Firmware): ...  # no diagnostic

reveal_type(Combined().context)  # revealed: Context
```

The inherited declaration must still be compared with a different base's more restrictive contract.

```py
class RequiredContext(TypedDict):
    source: str

class NeedsSource:
    context: RequiredContext

class Incompatible(Firmware, NeedsSource): ...  # error: [incompatible-attribute-override]
```

The same applies if the inherited annotation is on an instance rather than in the class body.

```py
class InstanceFlow:
    def __init__(self) -> None:
        self.context: Context = {}

class InstanceFirmware(InstanceFlow):
    def __init__(self) -> None:
        self.context = {}  # no diagnostic

class InstanceOptions(InstanceFlow): ...
class InstanceCombined(InstanceOptions, InstanceFirmware): ...  # no diagnostic
```

An initializer in the class body establishes the same contract. Assignments in subclasses still use
that annotation, even when the defining class never assigns the attribute on `self`.

```py
class DefaultFlow:
    context: Context = {}

class DefaultFirmware(DefaultFlow):
    def __init__(self) -> None:
        self.context = {}  # no diagnostic

class DefaultOptions(DefaultFlow): ...
class DefaultCombined(DefaultOptions, DefaultFirmware): ...  # no diagnostic
class DefaultIncompatible(DefaultFirmware, NeedsSource): ...  # error: [incompatible-attribute-override]

class BadFirmware(DefaultFlow):
    def __init__(self) -> None:
        self.context = {"source": 0}  # error: [invalid-assignment]
```

A base's unannotated default is different: it cannot hide an incompatible value assigned in a
method. Nor can an inferred assignment take its type from an unrelated base added later.

```py
class Default:
    count = 0

class SetsText(Default):
    def __init__(self) -> None:
        self.count = "unknown"  # error: [invalid-assignment]

class NeedsInt:
    count: int

class WrongDefault(SetsText, NeedsInt): ...  # error: [incompatible-attribute-override]

class Unrelated:
    def __init__(self) -> None:
        self.context = {}

class NotAFlow(Unrelated, NeedsSource): ...  # error: [incompatible-attribute-override]
```

## Mutable attribute narrowing

The `incompatible-mutable-override` rule rejects narrowing that prevents writes allowed by the
superclass. An `Any` annotation remains gradually compatible in either direction.

```py
from typing import Any, ClassVar

class Base:
    value: int
    shared: ClassVar[int]

class Narrow(Base):
    value: bool  # error: [incompatible-mutable-override]
    shared: ClassVar[bool]  # error: [incompatible-mutable-override]

class Gradual(Base):
    value: Any
    shared: ClassVar[Any]

class Same(Base):
    value: int
    shared: ClassVar[int]
```

A subclass can redeclare an `Any` attribute as `type[Any]` and still assign class objects to it.

```py
class DataType:
    kind: Any

class ConcreteDataType(DataType):
    kind: type[Any]  # ok

ConcreteDataType().kind = int  # ok
```

The attribute remains writable when its type also permits a descriptor with only a getter.

```py
class Getter:
    def __get__(self, instance: object, owner: type) -> Any: ...

class WithGetter(DataType):
    kind: Getter | type[Any]  # ok
```

## Property value types

Read-only properties may narrow their result types. They cannot return an unrelated type, even when
the declarations are in a stub file.

```pyi
class Base:
    @property
    def value(self) -> int: ...

class Narrow(Base):
    @property
    def value(self) -> bool: ...

class Incompatible(Base):
    @property
    def value(self) -> str: ...  # snapshot: incompatible-property-override
```

```snapshot
error[incompatible-property-override]: Invalid override of attribute `value`
  --> src/mdtest_snippet.pyi:11:9
   |
11 |     def value(self) -> str: ...  # snapshot: incompatible-property-override
   |         ^^^^^ Read type `str` is not assignable to inherited read type `int`
   |
  ::: src/mdtest_snippet.pyi:3:9
   |
 3 |     def value(self) -> int: ...
   |         ----- `Base.value` declared here
```

## Receiver annotations preserve property access

An annotation in a method does not make a getter-only property writable. A subclass can repeat the
property without adding a setter.

```py
class Base:
    def __init__(self) -> None:
        self.value: int

    @property
    def value(self) -> int:
        return 0

class Child(Base):
    @property
    def value(self) -> int:  # ok
        return 1
```

## Assignments to inherited properties

Assigning to a writable property calls its setter. The assignment does not turn the property into an
instance attribute, even when methods in both a base and a subclass assign to it. Further overrides
preserve the property's getter and setter types.

```py
class Base:
    @property
    def value(self) -> int:
        return 0

    @value.setter
    def value(self, value: int | str) -> None:
        pass

    def set_value(self, value: int) -> None:
        self.value = value

class Middle(Base):
    def reset(self) -> None:
        self.value = 0

class Compatible(Middle):
    @property
    def value(self) -> int:  # no diagnostic
        return super().value

    @value.setter
    def value(self, value: int | str) -> None:
        pass

class Incompatible(Middle):
    @property
    def value(self) -> str:
        return ""

    @value.setter
    def value(self, value: int | str) -> None:  # error: [incompatible-property-override]
        pass

class NarrowSetter(Middle):
    @property
    def value(self) -> int:
        return 0

    @value.setter
    def value(self, value: int) -> None:  # error: [incompatible-property-override]
        pass
```

## Methods and attributes with the same name

The value exposed by a method is a bound callable, not its return type. It must still preserve the
contract of an inherited attribute or property. The same check applies when an attribute replaces a
method.

```py
from typing import Any, Callable

class PropertyBase:
    @property
    def value(self) -> int:
        return 1

class MethodOverProperty(PropertyBase):
    def value(self) -> int:  # error: [incompatible-property-override]
        return 1

class AttributeBase:
    value: int

class MethodOverAttribute(AttributeBase):
    def value(self) -> int:  # error: [incompatible-attribute-override]
        return 1

class MethodBase:
    def value(self) -> int:
        return 1

class AttributeOverMethod(MethodBase):
    value: int  # error: [incompatible-attribute-override]

class PropertyOverMethod(MethodBase):
    @property
    def value(self) -> int:  # error: [incompatible-property-override]
        return 1

class CallableAttributeOverMethod(MethodBase):
    value: Callable[[], int]  # ok

class CallablePropertyBase:
    @property
    def value(self) -> Callable[[], int]:
        return lambda: 1

class CompatibleMethod(CallablePropertyBase):
    def value(self) -> int:  # ok
        return 1
```

The base attribute accepts callables returning any object. An overriding method that returns `int`
would reject some of those writes.

```py
class Domain:
    dtype: type[Any] | Callable[[int], object]

Domain().dtype = str  # ok

class Field(Domain):
    def dtype(self, value: int) -> int:  # error: [incompatible-mutable-override]
        return value
```

## Decorators preserving method binding

A decorator returning `Callable` preserves method binding. Overriding its result is checked as a
method override, including when the diagnostic is suppressed.

```pyi
from collections.abc import Callable

def decorate(function: Callable[..., int]) -> Callable[..., int]: ...

class Base:
    @decorate
    def value(self) -> int: ...

class Compatible(Base):
    def value(self) -> int: ...  # ok

class Incompatible(Base):
    def value(self) -> str: ...  # error: [incompatible-method-override]

class Suppressed(Base):
    def value(self) -> str: ...  # ty: ignore[incompatible-method-override]
```

## Callable attributes and method binding

A `Callable` attribute does not bind a receiver. When a method overrides it, we compare the bound
method's signature with the attribute's callable type. The same comparison applies when an attribute
overrides a method.

The optional mutable-override rule is disabled here to isolate read compatibility.

```toml
[rules]
incompatible-mutable-override = "ignore"
```

```pyi
from collections.abc import Callable

class AttributeBase:
    value: Callable[[int], int]

class CompatibleMethod(AttributeBase):
    def value(self, x: int, /) -> int: ...  # ok

class IncompatibleMethod(AttributeBase):
    def value(self) -> int: ...  # error: [incompatible-attribute-override]

class MethodBase:
    def value(self, x: int, /) -> int: ...

class CompatibleAttribute(MethodBase):
    value: Callable[[int], int]  # ok

class IncompatibleAttribute(MethodBase):
    value: Callable[[], int]  # error: [incompatible-attribute-override]
```

## Methods overriding annotated callable defaults

PyTorch's `Module` annotates (or used to) its default `forward` as `Callable[..., Any]`. In this
scenario, we allow a subclass to override it with a method that declares its own parameters and
return type ([ty #4823](https://github.com/astral-sh/ty/issues/4823)). This might be seen as a
subclass limitation in the sense that *writes* to the `forward` attribute are now restricted, but
since we allow shadowing of methods with instance attributes, it seems consistent to allow this as
well:

```toml
[rules]
incompatible-mutable-override = "error"
```

```py
from typing import Any, Callable

def default_forward(self, *args: Any, **kwargs: Any) -> Any:
    raise NotImplementedError

class Module:
    forward: Callable[..., Any] = default_forward

class Model(Module):
    def forward(self, x: int) -> int:  # ok
        return x
```

## Callable attributes overriding class methods

Both `@classmethod` and `classmethod(impl)` expose the same bound signature. A subclass callable
attribute that narrows the return type should pass the override check in both cases.

```toml
[rules]
incompatible-mutable-override = "error"
```

```py
from collections.abc import Callable

class DecoratedBase:
    @classmethod
    def f(cls) -> object:
        return object()

class DecoratedChild(DecoratedBase):
    f: Callable[[], str]  # ok

def impl(cls: type) -> object:
    return object()

class WrappedBase:
    f = classmethod(impl)

class WrappedChild(WrappedBase):
    f: Callable[[], str]  # ok
```

## Methods replacing inferred callable defaults

A class assigned to an unannotated attribute is callable without binding a receiver. An overriding
method must accept the constructor's arguments, even though the inferred attribute has no declared
read or write type.

```pyi
class Float:
    def __init__(self, num: int, dps: int) -> None: ...

class FloatBaseType:
    cast_nocheck = Float

class Compatible(FloatBaseType):
    def cast_nocheck(self, num: int, dps: int) -> Float: ...  # ok

class Incompatible(FloatBaseType):
    def cast_nocheck(self, num: int) -> Float: ...  # error: [incompatible-method-override]

class Suppressed(FloatBaseType):
    def cast_nocheck(self, num: int) -> Float: ...  # ty: ignore[incompatible-method-override]
```

The same check applies to an instance with a `__call__` method. Ordinary inferred defaults still do
not impose a declared attribute contract.

```pyi
class Callback:
    def __call__(self, value: int) -> int: ...

class Base:
    callback = Callback()
    value = 0

class Compatible(Base):
    def callback(self, value: int) -> int: ...  # ok
    value = "text"  # ok

class Incompatible(Base):
    def callback(self) -> int: ...  # error: [incompatible-method-override]
```

## Methods replacing final callable attributes

Finality and signature compatibility are independent checks. A method that replaces a final callable
attribute violates finality even if its signature is compatible. An incompatible signature also
produces a method override diagnostic, including when the finality diagnostic is suppressed.

```pyi
from collections.abc import Callable
from typing import Final

class Base:
    value: Final[Callable[[int], int]]

class Compatible(Base):
    def value(self, x: int, /) -> int: ...  # error: [override-of-final-variable]

class Incompatible(Base):
    # error: [override-of-final-variable]
    # error: [incompatible-method-override]
    def value(self) -> int: ...

class SuppressedFinality(Base):
    # error: [incompatible-method-override]
    def value(self) -> int: ...  # ty: ignore[override-of-final-variable]

class SuppressedSignature(Base):
    # error: [override-of-final-variable]
    def value(self) -> int: ...  # ty: ignore[incompatible-method-override]

class SuppressedBoth(Base):
    def value(self) -> int: ...  # ty: ignore[override-of-final-variable, incompatible-method-override]
```

## Disabling final variable override checks

Disabling finality diagnostics still leaves signature compatibility checks enabled.

```toml
[rules]
override-of-final-variable = "ignore"
```

```pyi
from collections.abc import Callable
from typing import Final

class Base:
    value: Final[Callable[[int], int]]

class Compatible(Base):
    def value(self, x: int, /) -> int: ...  # ok

class Incompatible(Base):
    def value(self) -> int: ...  # error: [incompatible-method-override]
```

## Inactive method declarations

An inactive declaration does not provide an override contract. An incompatible override is reported
against the ancestor that defines the inherited method.

```pyi
class Bdb:
    def set_trace(self, frame: object) -> None: ...

class Pdb(Bdb):
    if False:
        def set_trace(self) -> None: ...

class Debugger(Pdb):
    # error: [incompatible-method-override] "Definition is incompatible with `Bdb.set_trace`"
    def set_trace(self) -> None: ...
```

## Descriptors exposing callables

A descriptor that returns a callable has an attribute contract. We compare the value returned by
`__get__` with the overriding bound method, and report incompatible attribute overrides.

```pyi
from collections.abc import Callable

class Descriptor:
    def __get__(self, instance: object, owner: type | None = None) -> Callable[[int], int]: ...

class Base:
    value = Descriptor()

class Compatible(Base):
    def value(self, x: int) -> int: ...  # ok

class Incompatible(Base):
    def value(self) -> int: ...  # error: [incompatible-attribute-override]

class Suppressed(Base):
    def value(self) -> int: ...  # ty: ignore[incompatible-attribute-override]
```

## Suppressing mixed override diagnostics

Suppressing an incompatible attribute or property override does not expose a method override
diagnostic for the same definition.

```py
from collections.abc import Callable

class AttributeBase:
    value: Callable[[int], int]

class Incompatible(AttributeBase):
    def value(self) -> int:  # error: [incompatible-attribute-override]
        return 0

class Suppressed(AttributeBase):
    def value(self) -> int:  # ty: ignore[incompatible-attribute-override]
        return 0

class PropertyBase:
    @property
    def value(self) -> Callable[[int], int]:
        return lambda x: x

class SuppressedProperty(PropertyBase):
    def value(self) -> int:  # ty: ignore[incompatible-property-override]
        return 0
```

## Suppressing decorated overrides

A cached class method exposes attributes in addition to its call signature. Replacing it with an
ordinary class method is an attribute override; suppressing that diagnostic does not expose a method
override diagnostic.

```py
from functools import cache

class Base:
    @classmethod
    @cache
    def value(cls) -> int:
        return 0

class Child(Base):
    @classmethod
    def value(cls) -> int:  # ty: ignore[incompatible-attribute-override]
        return 0
```

## Disabling attribute override rules

Disabling attribute and property override rules does not move their diagnostics to the method
override rule. Incompatible overrides of ordinary methods are still rejected.

```toml
[rules]
incompatible-attribute-override = "ignore"
incompatible-property-override = "ignore"
incompatible-mutable-override = "ignore"
```

```pyi
from collections.abc import Callable

class Base:
    attribute: Callable[[int], int]
    @property
    def property(self) -> Callable[[int], int]: ...
    def method(self, x: int) -> int: ...

class Child(Base):
    def attribute(self) -> int: ...  # ok
    def property(self) -> int: ...  # ok
    def method(self) -> int: ...  # error: [incompatible-method-override]

class Compatible(Base):
    def attribute(self, x: int) -> int: ...  # ok
    def property(self, x: int) -> int: ...  # ok
    def method(self, x: int) -> int: ...  # ok
```

Methods replacing inferred callable defaults still have their signatures checked.

```pyi
class Factory:
    def __init__(self, value: int) -> None: ...

class CallableBase:
    make = Factory

class Incompatible(CallableBase):
    def make(self) -> Factory: ...  # error: [incompatible-method-override]
```

## Disabling method override rules

Disabling method override diagnostics still leaves attribute and property checks enabled.

```toml
[rules]
incompatible-method-override = "ignore"
```

```pyi
from collections.abc import Callable

class Base:
    attribute: Callable[[int], int]
    @property
    def property(self) -> Callable[[int], int]: ...
    def method(self, x: int) -> int: ...

class Child(Base):
    def attribute(self) -> int: ...  # error: [incompatible-attribute-override]
    def property(self) -> int: ...  # error: [incompatible-property-override]
    def method(self) -> int: ...  # ok
```

This also disables signature checking for methods that replace inferred callable defaults.

```pyi
class Factory:
    def __init__(self, value: int) -> None: ...

class CallableBase:
    make = Factory

class Child(CallableBase):
    def make(self) -> Factory: ...  # ok
```

Finality checks remain enabled even when the overriding method has an incompatible signature.

```pyi
from typing import Final

class FinalBase:
    value: Final[Callable[[int], int]]

class IncompatibleFinal(FinalBase):
    def value(self) -> int: ...  # error: [override-of-final-variable]
```

## Disabled overrides do not hide other rules

An override can violate different contracts from multiple bases. Disabling the rule for the first
conflict does not suppress an enabled rule for a later conflict.

```toml
[rules]
incompatible-property-override = "ignore"
incompatible-mutable-override = "ignore"
```

```pyi
class PropertyBase:
    @property
    def value(self) -> int: ...

class AttributeBase:
    value: str

class Child(PropertyBase, AttributeBase):
    value: bytes  # error: [incompatible-attribute-override]
```

## Class variables replacing properties

A property makes no `ClassVar` declaration. Changing the kind of storage is permitted, but the
subclass must expose a compatible value when read through a superclass reference.

```py
from typing import ClassVar

class Base:
    @property
    def value(self) -> int:
        return 1

class Incompatible(Base):
    value: ClassVar[str]  # error: [incompatible-property-override]

class Compatible(Base):
    value: ClassVar[int]  # ok

class ClassBase:
    value: ClassVar[int]

class IncompatibleProperty(ClassBase):
    @property
    def value(self) -> str:  # error: [incompatible-property-override]
        return ""
```

For an inherited getter-only property, ty checks the instance read type. A descriptor stored in a
bare or explicitly typed `ClassVar` can supply that type even when class access returns the
descriptor.

```py
from typing_extensions import Self, overload

class IntDescriptor:
    @overload
    def __get__(self, instance: None, owner: type) -> Self: ...
    @overload
    def __get__(self, instance: object, owner: type) -> int: ...
    def __get__(self, instance: object, owner: type) -> Self | int:
        return self if instance is None else 1

class InferredDescriptor(Base):
    value: ClassVar = IntDescriptor()  # ok

class ExplicitDescriptor(Base):
    value: ClassVar[IntDescriptor] = IntDescriptor()  # ok

class TextBase:
    @property
    def value(self) -> str:
        return ""

class IncompatibleDescriptor(TextBase):
    # error: [incompatible-property-override] "Read type `int` is not assignable to inherited read type `str`"
    value: ClassVar = IntDescriptor()
```

When the base declares a mutable `ClassVar`, subclasses must also preserve class reads and
assignments. Here a class read returns the descriptor itself, and assignment replaces it.

```py
class NarrowDescriptor(IntDescriptor): ...

class NarrowOverride(ExplicitDescriptor):
    # error: [incompatible-mutable-override] "Override does not accept writes of type `IntDescriptor`"
    value: ClassVar[NarrowDescriptor] = NarrowDescriptor()

class NarrowBase:
    value: ClassVar = NarrowDescriptor()

class WideOverride(NarrowBase):
    # error: [incompatible-attribute-override] "Type `IntDescriptor` is not assignable to inherited type `NarrowDescriptor`"
    value: ClassVar[IntDescriptor] = IntDescriptor()
```

## Class variables with restricted descriptor access

A getter that accepts only `None` as its instance cannot implement a readable property, even when
its return type matches the property's.

```py
from typing import ClassVar

class Readable:
    @property
    def value(self) -> int:
        return 1

class ClassOnly:
    def __get__(self, instance: None, owner: type) -> int:
        return 1

class Inferred(Readable):
    # error: [incompatible-property-override] "Attribute cannot be read through an instance"
    value: ClassVar = ClassOnly()

class Explicit(Readable):
    # error: [incompatible-property-override] "Attribute cannot be read through an instance"
    value: ClassVar[ClassOnly] = ClassOnly()
```

The same conflict can come from two bases. When the base itself provides only class access, an
override still needs to accept writes through the class.

```py
class ClassOnlyBase:
    value: ClassVar = ClassOnly()

class Combined(ClassOnlyBase, Readable): ...  # error: [incompatible-property-override]
class NarrowClassOnly(ClassOnly): ...

class NarrowOverride(ClassOnlyBase):
    # error: [incompatible-mutable-override] "Override does not accept writes of type `ClassOnly`"
    value: ClassVar[NarrowClassOnly] = NarrowClassOnly()
```

A readable property can be implemented by an instance-only getter. A `ClassVar` that also supports
class reads cannot lose that operation in a subclass.

```py
class InstanceOnly:
    def __get__(self, instance: Readable, owner: type) -> int:
        return 1

class InstanceProperty(Readable):
    value: ClassVar = InstanceOnly()  # ok

class Both(InstanceOnly):
    def __get__(self, instance: Readable | None, owner: type) -> int:
        return 1

class BothReads(Readable):
    value: ClassVar = Both()

class LosesClassRead(BothReads):
    # error: [incompatible-attribute-override] "Attribute cannot be read through the class"
    value: ClassVar[InstanceOnly] = InstanceOnly()
```

## Conditional property definitions

The property override rule applies when an inherited property can have different definitions. Reads
must remain assignable to the union of the possible result types.

```py
from random import random

class Base:
    if random() > 0.5:
        @property
        def value(self) -> int:
            return 1

    else:
        @property
        def value(self) -> str:
            return ""

class Child(Base):
    value: bytes  # error: [incompatible-property-override]

class Compatible(Base):
    value: int  # ok
```

## Property setters

An override can widen a setter's accepted type, but it cannot narrow that type or remove the setter.
The getter and setter are checked independently.

```py
class Base:
    @property
    def value(self) -> int:
        return 0

    @value.setter
    def value(self, value: int) -> None: ...

class Wider(Base):
    @property
    def value(self) -> bool:
        return True

    @value.setter
    def value(self, value: object) -> None: ...

class Narrower(Base):
    @property
    def value(self) -> int:
        return 0

    @value.setter
    def value(self, value: bool) -> None: ...  # error: [incompatible-property-override]

class ReadOnly(Base):
    @property
    def value(self) -> int:  # error: [incompatible-property-override]
        return 0
```

## Property setter writing to a global of the same name

The getter widens the inherited read type to `str | None`. We report the override once, on the
setter that completes the property ([ty #5024](https://github.com/astral-sh/ty/issues/5024)).

```py
value: str | None = None

class Base:
    value: str

class Child(Base):
    @property
    def value(self) -> str | None:
        return value

    @value.setter
    def value(self, new_value: str | None) -> None:  # error: [incompatible-property-override]
        global value  # ok
        value = new_value
```

## Removing attribute writes

Replacing a mutable attribute with a read-only property or a final attribute removes an operation
promised by the superclass. A property with a compatible setter preserves it.

```py
from typing import Final

class Base:
    value: int

class ReadOnly(Base):
    @property
    def value(self) -> int:  # error: [incompatible-property-override]
        return 0

class FinalOverride(Base):
    value: Final[int] = 0  # error: [incompatible-attribute-override]

class Writable(Base):
    @property
    def value(self) -> int:
        return 0

    @value.setter
    def value(self, value: int) -> None: ...
```

## Frozen fields overriding neutral dataclass-transform bases

A base decorated with `dataclass_transform`, or explicitly using its metaclass, permits frozen
subclasses. Those subclasses can make inherited fields read-only, but must preserve their read
types. An ordinary base does not grant this exception.

```py
from dataclasses import dataclass
from typing_extensions import dataclass_transform

@dataclass_transform(frozen_default=True)
class ModelMeta(type): ...

class Neutral(metaclass=ModelMeta):
    value: int

class Frozen(Neutral):
    value: int

class Incompatible(Neutral):
    value: str  # error: [incompatible-attribute-override]

@dataclass_transform(frozen_default=True)
class NeutralBase:
    value: int

class FrozenChild(NeutralBase):
    value: int

class Ordinary:
    value: int

@dataclass(frozen=True)
class Invalid(Ordinary):
    value: int  # error: [incompatible-attribute-override]

def check(base: Neutral, child: Frozen) -> None:
    base.value = 1
    child.value = 1  # error: [invalid-assignment]
```

## Inheriting frozen fields from a dataclass-transform base

A `dataclass_transform` base permits both frozen and non-frozen subclasses. A frozen subclass's
fields can remain read-only when inherited alongside another base.

```py
from typing_extensions import dataclass_transform

@dataclass_transform(frozen_default=True)
class ModelMeta(type): ...

class Base(metaclass=ModelMeta):
    value: int

class Mixin: ...

class Frozen(Base):
    value: int

class Child(Mixin, Frozen): ...  # ok
```

The inherited field is still read-only.

```py
def assign(child: Child) -> None:
    child.value = 1  # error: [invalid-assignment]
```

This permission applies to frozen fields. Replacing the base's writable attribute with a getter-only
property is still an invalid override.

```py
class PropertyChild(Base):
    @property
    def value(self) -> int:  # error: [incompatible-property-override]
        return 0
```

## Descriptors preserving instance access

A descriptor may replace an ordinary attribute when its instance reads and writes preserve the
inherited types. Class access can expose the descriptor itself; we allow that difference for
attributes that are not explicitly declared as `ClassVar`. The subclass explicitly annotates the
descriptor to introduce its own contract; an unannotated default would retain the inherited value
annotation.

```py
class Descriptor:
    def __get__(self, instance: object, owner: type | None = None) -> str:
        return ""

    def __set__(self, instance: object, value: str) -> None: ...

class Base:
    value: str

class Child(Base):
    value: Descriptor = Descriptor()
```

## Slot and descriptor read contracts

A slot exposes its stored value through an instance. Its class-level descriptor is not the
attribute's value type, including when another base supplies a declaration or property.

```py
class Slots:
    __slots__ = ("value",)

class Declared:
    value: int

class Combined(Declared, Slots): ...

class Readable:
    @property
    def value(self) -> int:
        return 0

class SlotProperty(Slots, Readable): ...

class ReceiverDeclaration(Slots):
    def __init__(self, value: int) -> None:
        self.value: int = value

def check(slot: Slots, child: ReceiverDeclaration) -> None:
    slot.value = 1
    reveal_type(child.value)  # revealed: int
```

An inferred instance attribute is still a valid target for `@override`. If it is stored in a slot,
replacing it with a getter-only property removes the ability to write it.

```py
from typing_extensions import override

class InferredSlot:
    __slots__ = ("value",)

    def __init__(self) -> None:
        self.value = 0

class ReadOnlySlot(InferredSlot):
    @property
    @override
    def value(self) -> int:  # error: [incompatible-property-override]
        return 0
```

An annotation whose type implements `__get__` can also describe an instance-stored descriptor
object. Ordinary reads include that object alongside its getter result. Replacing this storage with
a slot preserves those possible reads.

```py
from dataclasses import dataclass

class Descriptor:
    def __get__(self, instance: object, owner: type | None = None) -> int:
        return 0

class Base:
    value: Descriptor

class Slotted(Base):
    __slots__ = ("value",)
    value: Descriptor

@dataclass(slots=True)
class Generated(Base):
    value: Descriptor = Descriptor()

class Incompatible(Base):
    __slots__ = ("value",)
    value: str  # error: [incompatible-attribute-override]

def read(base: Base, slot: Slotted, generated: Generated) -> None:
    reveal_type(base.value)  # revealed: int | Descriptor
    reveal_type(slot.value)  # revealed: Descriptor
    reveal_type(generated.value)  # revealed: Descriptor
```

## Declarations without instance storage

An annotation constrains subclass attributes even when slots do not provide storage for it.
Attribute and property overrides must still preserve the declared read type.

```py
class Base:
    __slots__ = ()
    value: int

class AttributeChild(Base):
    __slots__ = ()
    value: str  # error: [incompatible-attribute-override]

class PropertyChild(Base):
    @property
    def value(self) -> str:  # error: [incompatible-property-override]
        return ""
```

## Property overrides without instance storage

When an instance attribute replaces a writable property and no custom `__setattr__` handles writes,
the subclass needs a matching slot or an instance dictionary. A matching read type is not
sufficient.

```py
class Base:
    __slots__ = ()

    @property
    def value(self) -> int:
        return 0

    @value.setter
    def value(self, value: int) -> None: ...

class Child(Base):
    __slots__ = ()
    value: int  # snapshot: incompatible-property-override
```

```snapshot
error[incompatible-property-override]: Invalid override of attribute `value`
  --> src/mdtest_snippet.py:13:5
   |
 9 |     def value(self, value: int) -> None: ...
   |         ----- `Base.value` declared here
10 |
11 | class Child(Base):
12 |     __slots__ = ()
13 |     value: int  # snapshot: incompatible-property-override
   |     ^^^^^ Override does not accept writes of type `int`
info: Attribute `value` is not included in `__slots__`, and the class has no instance dictionary
```

## Descriptor overrides without instance storage

An instance attribute replacing a writable descriptor must preserve its write contract. Without a
custom `__setattr__`, that requires a matching slot or an instance dictionary.

```py
class Descriptor:
    def __get__(self, instance: object, owner: type | None = None) -> int:
        return 0

    def __set__(self, instance: object, value: int) -> None: ...

class Base:
    __slots__ = ()
    value: Descriptor = Descriptor()

class Child(Base):
    __slots__ = ()
    value: int  # snapshot: incompatible-mutable-override
```

```snapshot
error[incompatible-mutable-override]: Invalid override of attribute `value`
  --> src/mdtest_snippet.py:13:5
   |
 9 |     value: Descriptor = Descriptor()
   |     ----- `Base.value` declared here
10 |
11 | class Child(Base):
12 |     __slots__ = ()
13 |     value: int  # snapshot: incompatible-mutable-override
   |     ^^^^^ Override does not accept writes of type `int`
info: Attribute `value` is not included in `__slots__`, and the class has no instance dictionary
```

## Slotted property setters with incompatible write types

A property setter does not require a slot for the property name. Narrowing its accepted type breaks
its write contract, even when the subclass has no instance storage for that name.

```py
class Base:
    __slots__ = ()

    @property
    def value(self) -> int:
        return 0

    @value.setter
    def value(self, value: int) -> None: ...

class Child(Base):
    __slots__ = ()

    @property
    def value(self) -> int:
        return 0

    @value.setter
    def value(self, value: bool) -> None: ...  # snapshot: incompatible-property-override
```

```snapshot
error[incompatible-property-override]: Invalid override of attribute `value`
  --> src/mdtest_snippet.py:19:9
   |
19 |     def value(self, value: bool) -> None: ...  # snapshot: incompatible-property-override
   |         ^^^^^ Override does not accept writes of type `int`
   |
  ::: src/mdtest_snippet.py:9:9
   |
 9 |     def value(self, value: int) -> None: ...
   |         ----- `Base.value` declared here
```

## Slotted overrides with incompatible declared write types

A custom `__setattr__` accepting the inherited write type does not make a narrower attribute
declaration compatible. The diagnostic does not blame the custom setter for this incompatibility.

```py
class Base:
    __slots__ = ()

    @property
    def value(self) -> int:
        return 0

    @value.setter
    def value(self, value: int) -> None: ...

class Child(Base):
    __slots__ = ()
    value: bool  # snapshot: incompatible-property-override

    def __setattr__(self, name: str, value: int) -> None: ...
```

```snapshot
error[incompatible-property-override]: Invalid override of attribute `value`
  --> src/mdtest_snippet.py:13:5
   |
 9 |     def value(self, value: int) -> None: ...
   |         ----- `Base.value` declared here
10 |
11 | class Child(Base):
12 |     __slots__ = ()
13 |     value: bool  # snapshot: incompatible-property-override
   |     ^^^^^ Override does not accept writes of type `int`
```

## Slotted overrides with incompatible `__setattr__`

Without a matching slot or instance dictionary, the override relies on a custom `__setattr__` to
accept writes. If the setter rejects the inherited write type, the diagnostic explains this and
points to the setter, including when it is inherited from another module.

`setters.py`:

```py
class Setter:
    __slots__ = ()

    def __setattr__(self, name: str, value: bool) -> None: ...
```

`main.py`:

```py
from setters import Setter

class Base:
    __slots__ = ()

    @property
    def value(self) -> int:
        return 0

    @value.setter
    def value(self, value: int) -> None: ...

class Child(Base, Setter):
    __slots__ = ()
    value: int  # snapshot: incompatible-property-override
```

```snapshot
error[incompatible-property-override]: Invalid override of attribute `value`
  --> src/main.py:15:5
   |
11 |     def value(self, value: int) -> None: ...
   |         ----- `Base.value` declared here
12 |
13 | class Child(Base, Setter):
14 |     __slots__ = ()
15 |     value: int  # snapshot: incompatible-property-override
   |     ^^^^^ Override does not accept writes of type `int`
   |
  ::: src/setters.py:4:9
   |
 4 |     def __setattr__(self, name: str, value: bool) -> None: ...
   |         ----------- This `__setattr__` does not accept writes of type `int`
info: Attribute `value` is missing from `__slots__` and the class has no instance dictionary, so this override relies on `__setattr__` accepting writes
```

## Attribute contracts inherited from `object`

Typeshed declares metadata such as `__module__: str` on `object`. Normally, this annotation would
permit instance writes. But instances of `object` do not provide instance-attribute storage, so
writability of these attributes is not guaranteed by `object`. This means that slotted subclasses
can assign this metadata in their class bodies without violating an inherited write contract.

```py
class Slotted:
    __slots__ = ()
    __module__ = "custom"  # ok
    __doc__ = None  # ok
    __annotations__ = {}  # ok
```

Overrides must still preserve the declared read types.

```py
class InvalidRead:
    __module__: int = 0  # error: [incompatible-attribute-override]
```

Explicit declarations on user-defined bases still constrain overrides of `__module__`.

```py
from typing import Literal

class Declared:
    __module__: str = "custom"

class Narrowed(Declared):
    __module__: Literal["custom"] = "custom"  # error: [incompatible-mutable-override]
```

## Descriptor setters cannot narrow accepted writes

An explicit descriptor annotation establishes its own write type. Its setter must accept every value
that the inherited attribute accepts. The same restriction applies when assigning the subclass to a
protocol with that writable attribute.

```py
from typing import Protocol

class Descriptor:
    def __get__(self, instance: object, owner: type | None = None) -> int:
        return 0

    def __set__(self, instance: object, value: bool) -> None: ...

class Base:
    value: int

class Child(Base):
    value: Descriptor = Descriptor()  # error: [incompatible-mutable-override]

class HasValue(Protocol):
    value: int

def check(child: Child) -> None:
    child.value = True
    child.value = 1  # error: [invalid-assignment]
    value: HasValue = child  # error: [invalid-assignment]
```

## Overriding setter-only descriptors

A descriptor with only `__set__` returns itself on instance reads. An overriding property can
preserve that read type and still reject values accepted by the descriptor's setter.

```py
class AcceptsInt:
    def __set__(self, instance: object, value: int) -> None: ...

class Base:
    value = AcceptsInt()

Base().value = 1  # ok

class Child(Base):
    @property
    def value(self) -> AcceptsInt:
        return AcceptsInt()

    @value.setter
    def value(self, value: str) -> None: ...  # error: [incompatible-property-override]
```

## Descriptor decorators

A decorator can turn a function into an attribute descriptor. Its getter result must preserve the
inherited read type, just as for a descriptor assigned directly in the class body. A
`cached_property` can also be shadowed by an instance assignment of the same type.

```py
from functools import cached_property
from typing import Protocol

class Base:
    value: int

class Compatible(Base):
    @cached_property
    def value(self) -> int:
        return 0

class Incompatible(Base):
    @cached_property
    def value(self) -> str:  # error: [incompatible-attribute-override]
        return ""

class HasValue(Protocol):
    value: int

def check(good: Compatible, bad: Incompatible) -> None:
    good.value = 1
    value: HasValue = good
    value = bad  # error: [invalid-assignment]
```

## Independent attribute override rules

Property checking still applies when the method and ordinary attribute rules are disabled.

```toml
[rules]
incompatible-method-override = "ignore"
incompatible-attribute-override = "ignore"
incompatible-mutable-override = "ignore"
incompatible-property-override = "error"
```

```pyi
class Base:
    @property
    def value(self) -> int: ...

class Child(Base):
    @property
    def value(self) -> str: ...  # error: [incompatible-property-override]
```

## Attributes declared in methods

An annotation on `self.value` declares an attribute just like an annotation in the class body. A
subclass can repeat the same annotation.

```py
class Base:
    def __init__(self) -> None:
        self.value: int = 0

class Same(Base):
    def __init__(self) -> None:
        self.value: int = 1  # ok
```

An incompatible type is rejected. Narrowing to `bool` also violates the mutable-override rule: code
using the base class can assign any `int` to the attribute.

```py
class Incompatible(Base):
    def __init__(self) -> None:
        self.value: str = ""  # error: [incompatible-attribute-override]

class Narrow(Base):
    def __init__(self) -> None:
        self.value: bool = True  # error: [incompatible-mutable-override]
```

An assignment without an annotation does not change the inherited type.

```py
class Initialized(Base):
    def __init__(self) -> None:
        self.value = True  # ok
```

An annotation in the subclass's body is also checked against the base's constructor annotation.

```py
class ClassBodyOverride(Base):
    value: str  # error: [incompatible-attribute-override]
```

Repeating an incompatible annotation in a further subclass does not report the same error again.

```py
class Grandchild(Incompatible):
    def __init__(self) -> None:
        self.value: str = ""  # ok
```

## Method annotations overriding class-body declarations

An annotation on `self.value` must also be compatible with an annotation in the base class body.

```py
class Base:
    value: int

class Child(Base):
    def __init__(self) -> None:
        self.value: bool = True  # error: [incompatible-mutable-override]
```

## Method annotations alongside slots and class defaults

A slot or an unannotated class default does not hide an explicit receiver annotation. The receiver
annotation must preserve the inherited attribute's type.

```py
class Base:
    value: int

class Slotted(Base):
    __slots__ = ("value",)

    def __init__(self) -> None:
        self.value: str = ""  # error: [incompatible-attribute-override]

class WithDefault(Base):
    value = 0

    def __init__(self) -> None:
        self.value: str = ""  # error: [incompatible-attribute-override]

class CompatibleSlot(Base):
    __slots__ = ("value",)

    def __init__(self) -> None:
        self.value: int = 0  # ok

class CompatibleDefault(Base):
    value = 0

    def __init__(self) -> None:
        self.value: int = 0  # ok
```

When the class body declares the attribute, we check that declaration once, even if a method repeats
the annotation.

```py
class AnnotatedDefault(Base):
    value: str = ""  # error: [incompatible-attribute-override]

    def __init__(self) -> None:
        self.value: str = ""  # ok
```

Further subclasses can repeat the receiver declaration without reporting its existing conflict
again. The unannotated default does not replace the receiver declaration's contract when the class
is used as a base. Overrides with a different incompatible type still produce an error.

```py
class RepeatedReceiver(WithDefault):
    def __init__(self) -> None:
        self.value: str = ""  # ok

class RepeatedClassBody(WithDefault):
    value: str  # ok

class RepeatedDefault(WithDefault):
    value = 0  # ok

class NewReceiverConflict(WithDefault):
    def __init__(self) -> None:
        self.value: bytes = b""  # error: [incompatible-attribute-override]

class NewClassBodyConflict(WithDefault):
    value: bytes  # error: [incompatible-attribute-override]
```

## Method annotations overriding initialized class attributes

The diagnostic points to the inherited declaration even when it includes a class-level default.

```py
class Base:
    value: int = 0

class Child(Base):
    def __init__(self) -> None:
        self.value: str = ""  # snapshot: incompatible-attribute-override
```

```snapshot
error[incompatible-attribute-override]: Invalid override of attribute `value`
 --> src/mdtest_snippet.py:6:9
  |
2 |     value: int = 0
  |     ----- `Base.value` declared here
3 |
4 | class Child(Base):
5 |     def __init__(self) -> None:
6 |         self.value: str = ""  # snapshot: incompatible-attribute-override
  |         ^^^^^^^^^^ Type `str` is not assignable to inherited type `int`
```

## Slots preserve inherited declarations

A subclass can add a slot for an inherited attribute. Assignments to that slot do not replace the
inherited annotation, so an override must still accept the declared type.

```py
class Base:
    value: int

class Slotted(Base):
    __slots__ = ("value",)

    def set_untyped(self, value):
        self.value = value

    def set_typed(self, value: int):
        self.value = value

class Child(Slotted):
    value: str  # error: [incompatible-attribute-override]
```

## Attribute conflicts between base classes

A class must preserve every base's attribute contract, even when it does not redeclare the
attribute. The first definition in the MRO supplies the effective attribute.

```py
class Integer:
    value: int

class String:
    value: str

class Conflict(Integer, String): ...  # snapshot: incompatible-attribute-override
```

```snapshot
error[incompatible-attribute-override]: Incompatible inherited attribute `value`
 --> src/mdtest_snippet.py:7:7
  |
2 |     value: int
  |     ----- `Integer.value` declared here
3 |
4 | class String:
5 |     value: str
  |     ----- `String.value` declared here
6 |
7 | class Conflict(Integer, String): ...  # snapshot: incompatible-attribute-override
  |       ^^^^^^^^^^^^^^^^^^^^^^^^^ `Integer.value` is incompatible with `String.value`
info: Type `int` is not assignable to inherited type `str`
```

The error is not repeated in subclasses, including when the conflicting parent is not the first base
class.

```py
class Descendant(Conflict): ...  # ok
class Independent: ...
class JoinedAgain(Independent, Conflict): ...  # ok
```

## Explicit overrides with multiple bases

An explicit annotation is checked against both bases. The error belongs to that annotation; there is
no additional error on the class definition for the same attribute.

```py
class Integer:
    value: int

class String:
    value: str

class Conflict(String, Integer):
    value: str  # error: [incompatible-attribute-override]
```

Repeating the same annotation in a subclass does not report the existing error again, even when the
conflicting parent is not the first base.

```py
class Independent: ...

class JoinedAgain(Independent, Conflict):
    value: str  # ok
```

## `Any` on an intermediate base

Annotating `value` as `Any` in an intermediate class does not hide the `int` annotation on its base.

```py
from typing import Any

class Integer:
    value: int

class Gradual(Integer):
    value: Any

class String:
    value: str

class Conflict(String, Gradual): ...  # error: [incompatible-attribute-override]
```

## Generated `__hash__`

With the default `dataclass_transform` settings, ty infers `__hash__ = None` for subclasses without
an explicit hash method. Override checks use this member instead of an older method in the
hierarchy.

```py
from typing_extensions import dataclass_transform

@dataclass_transform()
class Base: ...

class Hashable(Base):
    def __hash__(self) -> int:
        return 0

class Unhashable(Hashable): ...
class Mixin: ...
class Child(Unhashable, Mixin): ...  # ok
```

## Generated `__match_args__`

A `dataclass_transform` base tells ty to infer dataclass members for its subclasses. An empty
subclass gets an empty `__match_args__` tuple. The inherited annotation must not cause an override
error, even when the subclass has another base.

```py
from typing import ClassVar
from typing_extensions import dataclass_transform

@dataclass_transform()
class Base:
    __match_args__: ClassVar[tuple[str, ...]]

class Concrete(Base): ...
class Mixin: ...
class Child(Concrete, Mixin): ...  # ok
```

## Inherited `__match_args__`

An ordinary subclass inherits the `__match_args__` generated by `@dataclass`. That empty tuple is
used instead of the older annotation on `Base`. With mutable narrowing allowed, this is a valid
override.

```toml
[rules]
incompatible-mutable-override = "ignore"
```

```py
from dataclasses import dataclass
from typing import ClassVar

class Base:
    __match_args__: ClassVar[tuple[str, ...]]

@dataclass
class Generated(Base): ...

class Mixin: ...
class Child(Generated, Mixin): ...  # ok
```

## Repeated dataclass field assignments

An instance field cannot replace a class variable. Assigning a default separately from the field
annotation does not introduce another override: the conflict belongs to the declaration.

```py
from typing import ClassVar
from typing_extensions import dataclass_transform

@dataclass_transform()
class ModelMeta(type): ...

class Base(metaclass=ModelMeta):
    value: ClassVar[object]

class Child(Base):
    value: object  # error: [incompatible-attribute-override]
    value = None  # no diagnostic
```

## Conditional attribute definitions

Override checks use the definitions that are reachable for the configured Python version and
platform.

```toml
[environment]
python-version = "3.13"
python-platform = "linux"
```

### Platform-specific defaults

On Linux, `UnixCompiler` does not assign to `exe_extension`. The subclass's assignment therefore
keeps the `ClassVar` declaration inherited from `BaseCompiler`.

```py
import sys
from typing import ClassVar

class BaseCompiler:
    exe_extension: ClassVar[str | None] = None

class UnixCompiler(BaseCompiler):
    if sys.platform == "cygwin":
        exe_extension = ".exe"

class Compiler(UnixCompiler):
    exe_extension = ".exe"  # no diagnostic
```

### Version-specific methods and attributes

Before Python 3.14, the subclass declares `index` as `None`. That is incompatible with the inherited
method. The method in the inactive branch does not change the result.

```pyi
import sys

class Sequence:
    def index(self) -> int: ...

class memoryview(Sequence):
    if sys.version_info >= (3, 14):
        def index(self) -> int: ...

    else:
        index: None  # error: [incompatible-attribute-override]
```

The opposite case keeps a compatible method and ignores the annotation in the inactive branch.

```pyi
class Compatible(Sequence):
    if sys.version_info < (3, 14):
        def index(self) -> int: ...  # no diagnostic

    else:
        index: None
```

### Version-specific instance annotations

The active branch declares an instance attribute. A subclass cannot replace it with a `ClassVar`,
even though another version of the base class defines a method with that name.

```py
import sys
from typing import ClassVar

class Base:
    if sys.version_info >= (3, 14):
        def value(self) -> int:
            return 0

    else:
        value: int

class Child(Base):
    value: ClassVar[int] = 0  # error: [incompatible-attribute-override]
```
