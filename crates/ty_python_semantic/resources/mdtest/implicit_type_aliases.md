# Implicit type aliases

Implicit type aliases are the earliest form of type alias, introduced in PEP 484. They have no
special marker, just an ordinary assignment statement. Implicit aliases and PEP 613 aliases declared
with `typing.TypeAlias` are collectively called legacy type aliases.

## Basic

An implicit alias denotes the type described by its right-hand side:

```py
MyInt = int

def f(x: MyInt):
    reveal_type(x)  # revealed: int

f(1)
```

## None

```py
MyNone = None

def g(x: MyNone):
    reveal_type(x)  # revealed: None

g(None)
```

## Any

```py
from typing import Any

MyAny = Any

def inspect(value: MyAny):
    reveal_type(value)  # revealed: Any
```

## Unions

We also support unions in type aliases:

```py
from typing_extensions import Any, Never, Literal, LiteralString, Tuple, Annotated, Optional, Union, Callable, TypeVar
from ty_extensions._internal import Unknown

T = TypeVar("T")

IntOrStr = int | str
IntOrStrOrBytes1 = int | str | bytes
IntOrStrOrBytes2 = (int | str) | bytes
IntOrStrOrBytes3 = int | (str | bytes)
IntOrStrOrBytes4 = IntOrStr | bytes
IntOrStrOrBytes5 = int | Union[str, bytes]
IntOrStrOrBytes6 = Union[int, str] | bytes
BytesOrIntOrStr = bytes | IntOrStr
IntOrNone = int | None
NoneOrInt = None | int
IntOrStrOrNone = IntOrStr | None
NoneOrIntOrStr = None | IntOrStr
IntOrAny = int | Any
AnyOrInt = Any | int
NoneOrAny = None | Any
AnyOrNone = Any | None
NeverOrAny = Never | Any
AnyOrNever = Any | Never
UnknownOrInt = Unknown | int
IntOrUnknown = int | Unknown
StrOrZero = str | Literal[0]
ZeroOrStr = Literal[0] | str
LiteralStringOrInt = LiteralString | int
IntOrLiteralString = int | LiteralString
NoneOrTuple = None | Tuple[int, str]
TupleOrNone = Tuple[int, str] | None
IntOrAnnotated = int | Annotated[str, "meta"]
AnnotatedOrInt = Annotated[str, "meta"] | int
IntOrOptional = int | Optional[str]
OptionalOrInt = Optional[str] | int
IntOrTypeOfStr = int | type[str]
TypeOfStrOrInt = type[str] | int
IntOrCallable = int | Callable[[str], bytes]
CallableOrInt = Callable[[str], bytes] | int
TypeVarOrInt = T | int
IntOrTypeVar = int | T
TypeVarOrNone = T | None
NoneOrTypeVar = None | T

reveal_type(IntOrStr)  # revealed: <types.UnionType special-form 'int | str'>
reveal_type(IntOrStrOrBytes1)  # revealed: <types.UnionType special-form 'int | str | bytes'>
reveal_type(IntOrStrOrBytes2)  # revealed: <types.UnionType special-form 'int | str | bytes'>
reveal_type(IntOrStrOrBytes3)  # revealed: <types.UnionType special-form 'int | str | bytes'>
reveal_type(IntOrStrOrBytes4)  # revealed: <types.UnionType special-form 'int | str | bytes'>
reveal_type(IntOrStrOrBytes5)  # revealed: <types.UnionType special-form 'int | str | bytes'>
reveal_type(IntOrStrOrBytes6)  # revealed: <types.UnionType special-form 'int | str | bytes'>
reveal_type(BytesOrIntOrStr)  # revealed: <types.UnionType special-form 'bytes | int | str'>
reveal_type(IntOrNone)  # revealed: <types.UnionType special-form 'int | None'>
reveal_type(NoneOrInt)  # revealed: <types.UnionType special-form 'None | int'>
reveal_type(IntOrStrOrNone)  # revealed: <types.UnionType special-form 'int | str | None'>
reveal_type(NoneOrIntOrStr)  # revealed: <types.UnionType special-form 'None | int | str'>
reveal_type(IntOrAny)  # revealed: <types.UnionType special-form 'int | Any'>
reveal_type(AnyOrInt)  # revealed: <types.UnionType special-form 'Any | int'>
reveal_type(NoneOrAny)  # revealed: <types.UnionType special-form 'None | Any'>
reveal_type(AnyOrNone)  # revealed: <types.UnionType special-form 'Any | None'>
reveal_type(NeverOrAny)  # revealed: <types.UnionType special-form 'Any'>
reveal_type(AnyOrNever)  # revealed: <types.UnionType special-form 'Any'>
reveal_type(UnknownOrInt)  # revealed: <types.UnionType special-form 'Unknown | int'>
reveal_type(IntOrUnknown)  # revealed: <types.UnionType special-form 'int | Unknown'>
reveal_type(StrOrZero)  # revealed: <types.UnionType special-form 'str | Literal[0]'>
reveal_type(ZeroOrStr)  # revealed: <types.UnionType special-form 'Literal[0] | str'>
reveal_type(IntOrLiteralString)  # revealed: <types.UnionType special-form 'int | LiteralString'>
reveal_type(LiteralStringOrInt)  # revealed: <types.UnionType special-form 'LiteralString | int'>
reveal_type(NoneOrTuple)  # revealed: <types.UnionType special-form 'None | tuple[int, str]'>
reveal_type(TupleOrNone)  # revealed: <types.UnionType special-form 'tuple[int, str] | None'>
reveal_type(IntOrAnnotated)  # revealed: <types.UnionType special-form 'int | str'>
reveal_type(AnnotatedOrInt)  # revealed: <types.UnionType special-form 'str | int'>
reveal_type(IntOrOptional)  # revealed: <types.UnionType special-form 'int | str | None'>
reveal_type(OptionalOrInt)  # revealed: <types.UnionType special-form 'str | None | int'>
reveal_type(IntOrTypeOfStr)  # revealed: <types.UnionType special-form 'int | type[str]'>
reveal_type(TypeOfStrOrInt)  # revealed: <types.UnionType special-form 'type[str] | int'>
reveal_type(IntOrCallable)  # revealed: <types.UnionType special-form 'int | ((str, /) -> bytes)'>
reveal_type(CallableOrInt)  # revealed: <types.UnionType special-form '((str, /) -> bytes) | int'>
reveal_type(TypeVarOrInt)  # revealed: <types.UnionType special-form 'T@TypeVarOrInt | int'>
reveal_type(IntOrTypeVar)  # revealed: <types.UnionType special-form 'int | T@IntOrTypeVar'>
reveal_type(TypeVarOrNone)  # revealed: <types.UnionType special-form 'T@TypeVarOrNone | None'>
reveal_type(NoneOrTypeVar)  # revealed: <types.UnionType special-form 'None | T@NoneOrTypeVar'>

def _(
    int_or_str: IntOrStr,
    int_or_str_or_bytes1: IntOrStrOrBytes1,
    int_or_str_or_bytes2: IntOrStrOrBytes2,
    int_or_str_or_bytes3: IntOrStrOrBytes3,
    int_or_str_or_bytes4: IntOrStrOrBytes4,
    int_or_str_or_bytes5: IntOrStrOrBytes5,
    int_or_str_or_bytes6: IntOrStrOrBytes6,
    bytes_or_int_or_str: BytesOrIntOrStr,
    int_or_none: IntOrNone,
    none_or_int: NoneOrInt,
    int_or_str_or_none: IntOrStrOrNone,
    none_or_int_or_str: NoneOrIntOrStr,
    int_or_any: IntOrAny,
    any_or_int: AnyOrInt,
    none_or_any: NoneOrAny,
    any_or_none: AnyOrNone,
    never_or_any: NeverOrAny,
    any_or_never: AnyOrNever,
    unknown_or_int: UnknownOrInt,
    int_or_unknown: IntOrUnknown,
    str_or_zero: StrOrZero,
    zero_or_str: ZeroOrStr,
    literal_string_or_int: LiteralStringOrInt,
    int_or_literal_string: IntOrLiteralString,
    none_or_tuple: NoneOrTuple,
    tuple_or_none: TupleOrNone,
    int_or_annotated: IntOrAnnotated,
    annotated_or_int: AnnotatedOrInt,
    int_or_optional: IntOrOptional,
    optional_or_int: OptionalOrInt,
    int_or_type_of_str: IntOrTypeOfStr,
    type_of_str_or_int: TypeOfStrOrInt,
    int_or_callable: IntOrCallable,
    callable_or_int: CallableOrInt,
    type_var_or_int: TypeVarOrInt,
    int_or_type_var: IntOrTypeVar,
    type_var_or_none: TypeVarOrNone,
    none_or_type_var: NoneOrTypeVar,
):
    reveal_type(int_or_str)  # revealed: int | str
    reveal_type(int_or_str_or_bytes1)  # revealed: int | str | bytes
    reveal_type(int_or_str_or_bytes2)  # revealed: int | str | bytes
    reveal_type(int_or_str_or_bytes3)  # revealed: int | str | bytes
    reveal_type(int_or_str_or_bytes4)  # revealed: int | str | bytes
    reveal_type(int_or_str_or_bytes5)  # revealed: int | str | bytes
    reveal_type(int_or_str_or_bytes6)  # revealed: int | str | bytes
    reveal_type(bytes_or_int_or_str)  # revealed: bytes | int | str
    reveal_type(int_or_none)  # revealed: int | None
    reveal_type(none_or_int)  # revealed: None | int
    reveal_type(int_or_str_or_none)  # revealed: int | str | None
    reveal_type(none_or_int_or_str)  # revealed: None | int | str
    reveal_type(int_or_any)  # revealed: int | Any
    reveal_type(any_or_int)  # revealed: Any | int
    reveal_type(none_or_any)  # revealed: None | Any
    reveal_type(any_or_none)  # revealed: Any | None
    reveal_type(never_or_any)  # revealed: Any
    reveal_type(any_or_never)  # revealed: Any
    reveal_type(unknown_or_int)  # revealed: Unknown | int
    reveal_type(int_or_unknown)  # revealed: int | Unknown
    reveal_type(str_or_zero)  # revealed: str | Literal[0]
    reveal_type(zero_or_str)  # revealed: Literal[0] | str
    reveal_type(literal_string_or_int)  # revealed: LiteralString | int
    reveal_type(int_or_literal_string)  # revealed: int | LiteralString
    reveal_type(none_or_tuple)  # revealed: None | tuple[int, str]
    reveal_type(tuple_or_none)  # revealed: tuple[int, str] | None
    reveal_type(int_or_annotated)  # revealed: int | str
    reveal_type(annotated_or_int)  # revealed: str | int
    reveal_type(int_or_optional)  # revealed: int | str | None
    reveal_type(optional_or_int)  # revealed: str | None | int
    reveal_type(int_or_type_of_str)  # revealed: int | type[str]
    reveal_type(type_of_str_or_int)  # revealed: type[str] | int
    reveal_type(int_or_callable)  # revealed: int | ((str, /) -> bytes)
    reveal_type(callable_or_int)  # revealed: ((str, /) -> bytes) | int
    reveal_type(type_var_or_int)  # revealed: Unknown | int
    reveal_type(int_or_type_var)  # revealed: int | Unknown
    reveal_type(type_var_or_none)  # revealed: Unknown | None
    reveal_type(none_or_type_var)  # revealed: None | Unknown
```

If a type is unioned with itself in a value expression, the result is just that type. No
`types.UnionType` instance is created:

```py
IntOrInt = int | int
ListOfIntOrListOfInt = list[int] | list[int]

reveal_type(IntOrInt)  # revealed: <class 'int'>
reveal_type(ListOfIntOrListOfInt)  # revealed: <class 'list[int]'>

def _(int_or_int: IntOrInt, list_of_int_or_list_of_int: ListOfIntOrListOfInt):
    reveal_type(int_or_int)  # revealed: int
    reveal_type(list_of_int_or_list_of_int)  # revealed: list[int]
```

`NoneType` has no special or-operator behavior, so this is an error:

```py
None | None  # error: [unsupported-operator] "Operator `|` is not supported between two objects of type `None`"
```

Implicit aliases should also work when one union member is a `NewType` pseudo-class:

```py
from typing import NewType

Foo = NewType("Foo", int)
FooOrStr = Foo | str

reveal_type(FooOrStr)  # revealed: <types.UnionType special-form 'Foo | str'>

def _(x: FooOrStr):
    reveal_type(x)  # revealed: Foo | str
```

Implicit aliases should also work when one union member is a `TypeAliasType`:

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypeAliasType, Union

type Pep695IntOrStr = int | str

Pep695OrBytes = Pep695IntOrStr | bytes
BytesOrPep695 = bytes | Pep695IntOrStr

ManualIntOrStr = TypeAliasType("ManualIntOrStr", Union[int, str])

ManualOrBytes = ManualIntOrStr | bytes
BytesOrManual = bytes | ManualIntOrStr

reveal_type(Pep695OrBytes)  # revealed: <types.UnionType special-form 'int | str | bytes'>
reveal_type(BytesOrPep695)  # revealed: <types.UnionType special-form 'bytes | int | str'>
reveal_type(ManualOrBytes)  # revealed: <types.UnionType special-form 'int | str | bytes'>
reveal_type(BytesOrManual)  # revealed: <types.UnionType special-form 'bytes | int | str'>

def _(
    pep695_or_bytes: Pep695OrBytes,
    bytes_or_pep695: BytesOrPep695,
    manual_or_bytes: ManualOrBytes,
    bytes_or_manual: BytesOrManual,
):
    reveal_type(pep695_or_bytes)  # revealed: int | str | bytes
    reveal_type(bytes_or_pep695)  # revealed: bytes | int | str
    reveal_type(manual_or_bytes)  # revealed: int | str | bytes
    reveal_type(bytes_or_manual)  # revealed: bytes | int | str
```

When constructing something nonsensical like `int | 1`, we emit a diagnostic for the expression
itself, as it leads to a `TypeError` at runtime. The result of the expression is then inferred as
`Unknown`, so we permit it to be used in a type expression.

```py
IntOrOne = int | 1  # error: [unsupported-operator]

reveal_type(IntOrOne)  # revealed: Unknown

def _(int_or_one: IntOrOne):
    reveal_type(int_or_one)  # revealed: Unknown
```

If you were to somehow get hold of an opaque instance of `types.UnionType`, that could not be used
as a type expression:

```py
from types import UnionType

def f(SomeUnionType: UnionType):
    # error: [invalid-type-form] "Variable of type `UnionType` is not allowed in a type expression"
    some_union: SomeUnionType

f(int | str)
```

## `|` operator between class objects and non-class objects

Using the `|` operator between a class object and a non-class object does not create a `UnionType`
instance; it calls the relevant dunder as normal:

```py
class Foo:
    def __or__(self, other) -> str:
        return "foo"

reveal_type(Foo() | int)  # revealed: str
reveal_type(Foo() | list[int])  # revealed: str

class Bar:
    def __ror__(self, other) -> str:
        return "bar"

reveal_type(int | Bar())  # revealed: str
reveal_type(list[int] | Bar())  # revealed: str

class Invalid:
    def __or__(self, other: "Invalid") -> str:
        return "Invalid"

    def __ror__(self, other: "Invalid") -> str:
        return "Invalid"

# error: [unsupported-operator]
reveal_type(int | Invalid())  # revealed: Unknown
# error: [unsupported-operator]
reveal_type(Invalid() | list[int])  # revealed: Unknown
```

## Custom `__(r)or__` methods on metaclasses are only partially respected

A drawback of our extensive special casing of `|` operations between class objects is that
`__(r)or__` methods on metaclasses are completely disregarded if two classes are `|`'d together. We
respect the metaclass dunder if a class is `|`'d with a non-class, however:

```py
class Meta(type):
    def __or__(self, other) -> str:
        return "Meta"

class Foo(metaclass=Meta): ...
class Bar(metaclass=Meta): ...

X = Foo | Bar

# TODO: Respect `Meta.__or__` here and reveal `str`.
reveal_type(X)  # revealed: <types.UnionType special-form 'Foo | Bar'>

def f(obj: X):
    reveal_type(obj)  # revealed: Foo | Bar

# We do respect the metaclass `__or__` if it's used between a class and a non-class, however:

Y = Foo | 42
reveal_type(Y)  # revealed: str

Z = Bar | 56
reveal_type(Z)  # revealed: str

def g(
    arg1: Y,  # error: [invalid-type-form]
    arg2: Z,  # error: [invalid-type-form]
): ...
```

## `|` unions in stubs and `TYPE_CHECKING` blocks

In runtime contexts, `|` unions are only permitted on Python 3.10+. But in suites of code that are
never executed at runtime (stub files, `if TYPE_CHECKING` blocks, and stringified annotations), they
are permitted even if the target version is set to Python 3.9 or earlier.

```toml
[environment]
python-version = "3.9"
```

`bar.pyi`:

```pyi
Z = int | str
GLOBAL_CONSTANT: Z
```

`foo.py`:

```py
from typing import TYPE_CHECKING
from bar import GLOBAL_CONSTANT

reveal_type(GLOBAL_CONSTANT)  # revealed: int | str

if TYPE_CHECKING:
    class ItsQuiteCloudyInManchester:
        X = int | str

        def f(obj: X):
            reveal_type(obj)  # revealed: int | str

    Y = int | str

    def g(obj: Y):
        reveal_type(obj)  # revealed: int | str

Y = list["int | str"]

def g(obj: Y):
    reveal_type(obj)  # revealed: list[int | str]
```

## Generic implicit type aliases

### Functionality

Implicit type aliases can also be generic:

```py
from typing_extensions import TypeVar, ParamSpec, Callable, Union, Annotated

T = TypeVar("T")
U = TypeVar("U")

P = ParamSpec("P")

MyList = list[T]
MyDict = dict[T, U]
MyType = type[T]
IntAndType = tuple[int, T]
Pair = tuple[T, T]
Sum = tuple[T, U]
# The homogeneous element type is `object`, but the exact tuple is still generic in `T`.
ObjectAndList = tuple[object, list[T]]
ListOrTuple = list[T] | tuple[T, ...]
ListOrTupleLegacy = Union[list[T], tuple[T, ...]]
MyCallable = Callable[P, T]
AnnotatedType = Annotated[T, "tag"]
TransparentAlias = T
MyOptional = T | None

reveal_type(MyList)  # revealed: <class 'list[T@MyList]'>
reveal_type(MyDict)  # revealed: <class 'dict[T@MyDict, U@MyDict]'>
reveal_type(MyType)  # revealed: <special-form 'type[T@MyType]'>
reveal_type(IntAndType)  # revealed: <class 'tuple[int, T@IntAndType]'>
reveal_type(Pair)  # revealed: <class 'tuple[T@Pair, T@Pair]'>
reveal_type(Sum)  # revealed: <class 'tuple[T@Sum, U@Sum]'>
reveal_type(ObjectAndList)  # revealed: <class 'tuple[object, list[T@ObjectAndList]]'>
reveal_type(ListOrTuple)  # revealed: <types.UnionType special-form 'list[T@ListOrTuple] | tuple[T@ListOrTuple, ...]'>
# revealed: <types.UnionType special-form 'list[T@ListOrTupleLegacy] | tuple[T@ListOrTupleLegacy, ...]'>
reveal_type(ListOrTupleLegacy)
reveal_type(MyCallable)  # revealed: <Callable special-form '(**P@MyCallable) -> T@MyCallable'>
reveal_type(AnnotatedType)  # revealed: <special-form 'typing.Annotated[T@AnnotatedType, <metadata>]'>
reveal_type(TransparentAlias)  # revealed: TypeVar
reveal_type(MyOptional)  # revealed: <types.UnionType special-form 'T@MyOptional | None'>

def _(
    list_of_ints: MyList[int],
    dict_str_to_int: MyDict[str, int],
    subclass_of_int: MyType[int],
    int_and_str: IntAndType[str],
    pair_of_ints: Pair[int],
    int_and_bytes: Sum[int, bytes],
    object_and_list: ObjectAndList[int],
    list_or_tuple: ListOrTuple[int],
    list_or_tuple_legacy: ListOrTupleLegacy[int],
    my_callable: MyCallable[[str, bytes], int],
    annotated_int: AnnotatedType[int],
    # error: [invalid-type-form] "A type variable itself cannot be specialized"
    transparent_alias: TransparentAlias[int],
    optional_int: MyOptional[int],
):
    reveal_type(list_of_ints)  # revealed: list[int]
    reveal_type(dict_str_to_int)  # revealed: dict[str, int]
    reveal_type(subclass_of_int)  # revealed: type[int]
    reveal_type(int_and_str)  # revealed: tuple[int, str]
    reveal_type(pair_of_ints)  # revealed: tuple[int, int]
    reveal_type(int_and_bytes)  # revealed: tuple[int, bytes]
    reveal_type(object_and_list)  # revealed: tuple[object, list[int]]
    reveal_type(list_or_tuple)  # revealed: list[int] | tuple[int, ...]
    reveal_type(list_or_tuple_legacy)  # revealed: list[int] | tuple[int, ...]
    reveal_type(my_callable)  # revealed: (str, bytes, /) -> int
    reveal_type(annotated_int)  # revealed: int
    reveal_type(transparent_alias)  # revealed: Unknown
    reveal_type(optional_int)  # revealed: int | None
```

Generic implicit type aliases can be partially specialized:

```py
DictStrTo = MyDict[str, U]

reveal_type(DictStrTo)  # revealed: <class 'dict[str, U@DictStrTo]'>

def _(
    dict_str_to_int: DictStrTo[int],
):
    reveal_type(dict_str_to_int)  # revealed: dict[str, int]
```

Using specializations of generic implicit type aliases in other implicit type aliases works as
expected:

```py
IntsOrNone = MyList[int] | None
IntsOrStrs = Pair[int] | Pair[str]
ListOfPairs = MyList[Pair[str]]
ListOrTupleOfInts = ListOrTuple[int]
AnnotatedInt = AnnotatedType[int]
SubclassOfInt = MyType[int]
CallableIntToStr = MyCallable[[int], str]

reveal_type(IntsOrNone)  # revealed: <types.UnionType special-form 'list[int] | None'>
reveal_type(IntsOrStrs)  # revealed: <types.UnionType special-form 'tuple[int, int] | tuple[str, str]'>
reveal_type(ListOfPairs)  # revealed: <class 'list[tuple[str, str]]'>
reveal_type(ListOrTupleOfInts)  # revealed: <types.UnionType special-form 'list[int] | tuple[int, ...]'>
reveal_type(AnnotatedInt)  # revealed: <special-form 'typing.Annotated[int, <metadata>]'>
reveal_type(SubclassOfInt)  # revealed: <special-form 'type[int]'>
reveal_type(CallableIntToStr)  # revealed: <Callable special-form '(int, /) -> str'>

def _(
    ints_or_none: IntsOrNone,
    ints_or_strs: IntsOrStrs,
    list_of_pairs: ListOfPairs,
    list_or_tuple_of_ints: ListOrTupleOfInts,
    annotated_int: AnnotatedInt,
    subclass_of_int: SubclassOfInt,
    callable_int_to_str: CallableIntToStr,
):
    reveal_type(ints_or_none)  # revealed: list[int] | None
    reveal_type(ints_or_strs)  # revealed: tuple[int, int] | tuple[str, str]
    reveal_type(list_of_pairs)  # revealed: list[tuple[str, str]]
    reveal_type(list_or_tuple_of_ints)  # revealed: list[int] | tuple[int, ...]
    reveal_type(annotated_int)  # revealed: int
    reveal_type(subclass_of_int)  # revealed: type[int]
    reveal_type(callable_int_to_str)  # revealed: (int, /) -> str
```

A generic implicit type alias can also be used in another generic implicit type alias:

```py
from typing_extensions import Any

B = TypeVar("B", bound=int)

MyOtherList = MyList[T]
MyOtherType = MyType[T]
TypeOrList = MyType[B] | MyList[B]

reveal_type(MyOtherList)  # revealed: <class 'list[T@MyOtherList]'>
reveal_type(MyOtherType)  # revealed: <special-form 'type[T@MyOtherType]'>
reveal_type(TypeOrList)  # revealed: <types.UnionType special-form 'type[B@TypeOrList] | list[B@TypeOrList]'>

def _(
    list_of_ints: MyOtherList[int],
    subclass_of_int: MyOtherType[int],
    type_or_list: TypeOrList[Any],
):
    reveal_type(list_of_ints)  # revealed: list[int]
    reveal_type(subclass_of_int)  # revealed: type[int]
    reveal_type(type_or_list)  # revealed: type[Any] | list[Any]
```

A runtime union of two generic alias values preserves the distinct bindings of their type variables:

```py
First = T | int
Second = T | str
Both = First | Second
reveal_type(Both)  # revealed: <types.UnionType special-form 'T@First | int | T@Second | str'>
```

If a generic implicit type alias is used unspecialized in a type expression, we use the default
specialization. For type variables without defaults, this is `Unknown`:

```py
def _(
    list_unknown: MyList,
    dict_unknown: MyDict,
    subclass_of_unknown: MyType,
    int_and_unknown: IntAndType,
    pair_of_unknown: Pair,
    unknown_and_unknown: Sum,
    list_or_tuple: ListOrTuple,
    list_or_tuple_legacy: ListOrTupleLegacy,
    my_callable: MyCallable,
    annotated_unknown: AnnotatedType,
    optional_unknown: MyOptional,
):
    reveal_type(list_unknown)  # revealed: list[Unknown]
    reveal_type(dict_unknown)  # revealed: dict[Unknown, Unknown]
    reveal_type(subclass_of_unknown)  # revealed: type[Unknown]
    reveal_type(int_and_unknown)  # revealed: tuple[int, Unknown]
    reveal_type(pair_of_unknown)  # revealed: tuple[Unknown, Unknown]
    reveal_type(unknown_and_unknown)  # revealed: tuple[Unknown, Unknown]
    reveal_type(list_or_tuple)  # revealed: list[Unknown] | tuple[Unknown, ...]
    reveal_type(list_or_tuple_legacy)  # revealed: list[Unknown] | tuple[Unknown, ...]
    reveal_type(my_callable)  # revealed: (...) -> Unknown
    reveal_type(annotated_unknown)  # revealed: Unknown
    reveal_type(optional_unknown)  # revealed: Unknown | None
```

For a type variable with a default, we use the default type:

```py
T_default = TypeVar("T_default", default=int)

MyListWithDefault = list[T_default]

def _(
    list_of_str: MyListWithDefault[str],
    list_of_int: MyListWithDefault,
    list_of_str_or_none: MyListWithDefault[str] | None,
    list_of_int_or_none: MyListWithDefault | None,
):
    reveal_type(list_of_str)  # revealed: list[str]
    reveal_type(list_of_int)  # revealed: list[int]
    reveal_type(list_of_str_or_none)  # revealed: list[str] | None
    reveal_type(list_of_int_or_none)  # revealed: list[int] | None
```

(Generic) implicit type aliases can be used as base classes:

```py
from typing_extensions import Generic
from ty_extensions._internal import reveal_mro

class GenericBase(Generic[T]):
    pass

ConcreteBase = GenericBase[int]

class Derived1(ConcreteBase):
    pass

# revealed: (<class 'Derived1'>, <class 'GenericBase[int]'>, typing.Generic, <class 'object'>)
reveal_mro(Derived1)

GenericBaseAlias = GenericBase[T]

class Derived2(GenericBaseAlias[int]):
    pass
```

### Forwarding aliases

Forwarding a generic alias with an unannotated assignment preserves its type parameters and
defaults. A forwarded class or special form still accepts the same type arguments.

```py
from typing_extensions import Annotated, TypeVar, Union

T = TypeVar("T", default=str)

Items = list[T]
Forwarded = Items
ForwardedAgain = Forwarded
List = list
ForwardedList = List
UnionAlias = Union
ForwardedUnion = UnionAlias

def inspect(
    default: Forwarded,
    specialized: ForwardedAgain[int],
    class_alias: ForwardedList[int],
    special_form: ForwardedUnion[int, str],
):
    reveal_type(default)  # revealed: list[str]
    reveal_type(specialized)  # revealed: list[int]
    reveal_type(class_alias)  # revealed: list[int]
    reveal_type(special_form)  # revealed: int | str
```

Renaming a type variable preserves its identity; it does not create an alias that accepts type
arguments. An alias containing that variable, even a transparent `Annotated` wrapper, can be
specialized:

```py
Renamed = T
ForwardedTypeVar = Renamed
Identity = Annotated[T, "identity"]
ForwardedIdentity = Identity

def inspect(
    # error: [invalid-type-form] "A type variable itself cannot be specialized"
    type_var: ForwardedTypeVar[int],
    identity: ForwardedIdentity[int],
):
    reveal_type(type_var)  # revealed: Unknown
    reveal_type(identity)  # revealed: int
```

The parameters are preserved only when the right-hand side is a name or attribute. A reference
nested inside another type expression uses the alias's default specialization:

```py
OptionalItems = Items | None
AnnotatedItems = Annotated[Items, "metadata"]

def inspect(optional: OptionalItems, annotated: AnnotatedItems):
    reveal_type(optional)  # revealed: list[str] | None
    reveal_type(annotated)  # revealed: list[str]

def invalid(
    optional: OptionalItems[int],  # error: [not-subscriptable]
    annotated: AnnotatedItems[int],  # error: [not-subscriptable]
): ...
```

### Forwarding conditionally defined aliases

A possibly missing name or attribute still preserves an alias's parameters when it has only one
definition. The forwarding assignment reports that the reference might not exist:

```toml
[rules]
possibly-unresolved-reference = "error"
possibly-missing-attribute = "error"
```

```py
from typing_extensions import TypeVar

def condition() -> bool:
    return True

T = TypeVar("T", default=str)
if condition():
    Items = list[T]
Forwarded = Items  # error: [possibly-unresolved-reference]

class Holder:
    if condition():
        Items = list[T]

ForwardedAttribute = Holder.Items  # error: [possibly-missing-attribute]

def inspect(direct: Forwarded[int], attribute: ForwardedAttribute[bytes]):
    reveal_type(direct)  # revealed: list[int]
    reveal_type(attribute)  # revealed: list[bytes]
```

A conditional class binding can fall back to a builtin. With two possible values, the forwarded type
uses their default specializations:

```py
class Scope:
    if condition():
        list = set[T]
    ForwardedList = list

    def inspect(self, default: ForwardedList):
        reveal_type(default)  # revealed: set[str] | list[Unknown]

    def invalid(self, specialized: ForwardedList[int]): ...  # error: [not-subscriptable]
```

### Forwarding separately annotated bindings

Name lookup preserves an assignment's narrowed value even when it has a separate annotation:

```py
from typing_extensions import TypeVar

T = TypeVar("T", default=str)
Items: object
Items = list[T]
Forwarded = Items

def inspect(value: Forwarded[int]):
    reveal_type(value)  # revealed: list[int]
```

Reading an attribute assigned in the class body instead uses the declared type, which does not
describe a type alias:

```py
class Holder:
    Items: object
    Items = list[T]

ForwardedAttribute = Holder.Items

def inspect(value: ForwardedAttribute):  # error: [invalid-type-form]
    reveal_type(value)  # revealed: Unknown
```

An assignment to the attribute in the current scope narrows the value used for forwarding:

```py
class LocallyAssigned:
    Items: object

LocallyAssigned.Items = list[T]
ForwardedLocalAttribute = LocallyAssigned.Items

def inspect(specialized: ForwardedLocalAttribute[int], default: ForwardedLocalAttribute):
    reveal_type(specialized)  # revealed: list[int]
    reveal_type(default)  # revealed: list[str]
```

### Forwarding PEP 695 aliases

Assigning a PEP 695 alias to another name preserves its type parameters and defaults, including when
the right-hand side is a module attribute:

```toml
[environment]
python-version = "3.13"
```

`aliases.py`:

```py
type Modern[V = str] = list[V]
```

`main.py`:

```py
from aliases import Modern
import aliases

Forwarded = Modern
ForwardedAttribute = aliases.Modern

def inspect(specialized: Forwarded[int], attribute: ForwardedAttribute[bytes], default: ForwardedAttribute):
    reveal_type(specialized)  # revealed: list[int]
    reveal_type(attribute)  # revealed: list[bytes]
    reveal_type(default)  # revealed: list[str]
```

### Generic typed dictionaries in aliases

First, define a generic typed dictionary whose field uses a legacy type variable:

```py
from typing import Generic, TypeVar, TypedDict

T = TypeVar("T")

class Item(TypedDict, Generic[T]):
    value: T
```

An implicit union alias remains generic when its only type variable appears in the typed dictionary,
and specialization preserves the dictionary's field type:

```py
OptionalItem = Item[T] | None

def _(item: OptionalItem[int]):
    reveal_type(item)  # revealed: Item[int] | None

    if item is not None:
        reveal_type(item["value"])  # revealed: int
```

Without an explicit type argument, the alias uses the type variable's default specialization:

```py
def _(item: OptionalItem):
    reveal_type(item)  # revealed: Item[Unknown] | None
```

The type variable is also discovered when the typed dictionary is nested inside a container:

```py
Items = list[Item[T]]

def _(items: Items[str]):
    reveal_type(items)  # revealed: list[Item[str]]
    reveal_type(items[0]["value"])  # revealed: str
```

### Type-variable order in generic typed-dictionary aliases

Type variables that appear inside a typed dictionary are collected in the same order as variables in
other union members:

```py
from typing import Generic, TypeVar, TypedDict

T = TypeVar("T")
U = TypeVar("U")

class Item(TypedDict, Generic[T]):
    value: T

TypedDictFirst = Item[T] | list[U]
TypedDictLast = list[U] | Item[T]
Repeated = Item[T] | list[T]

def _(first: TypedDictFirst[int, str], last: TypedDictLast[str, int], repeated: Repeated[int]):
    reveal_type(first)  # revealed: Item[int] | list[str]
    reveal_type(last)  # revealed: list[str] | Item[int]
    reveal_type(repeated)  # revealed: Item[int] | list[int]
```

### Imported aliases

Generic implicit type aliases can be imported from other modules and specialized:

`my_types.py`:

```py
from typing_extensions import TypeVar

T = TypeVar("T", default=str)

MyList = list[T]
```

`main.py`:

```py
from my_types import MyList
import my_types as mt

Forwarded = MyList
ForwardedAttribute = mt.MyList

def _(
    list_of_ints1: MyList[int],
    list_of_ints2: mt.MyList[int],
    list_of_str: mt.MyList,
    list_of_str_or_none: mt.MyList | None,
    forwarded: Forwarded[int],
    forwarded_attribute: ForwardedAttribute[int],
    forwarded_default: ForwardedAttribute,
):
    reveal_type(list_of_ints1)  # revealed: list[int]
    reveal_type(list_of_ints2)  # revealed: list[int]
    reveal_type(list_of_str)  # revealed: list[str]
    reveal_type(list_of_str_or_none)  # revealed: list[str] | None
    reveal_type(forwarded)  # revealed: list[int]
    reveal_type(forwarded_attribute)  # revealed: list[int]
    reveal_type(forwarded_default)  # revealed: list[str]
```

### Type variables through module aliases

Assigning a module to another name preserves access to its type variables, including in string
annotations. Aliases using those variables remain generic:

`variables.py`:

```py
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U")
```

`main.py`:

```py
import variables

renamed = variables
Pair = tuple[renamed.T, "renamed.U"]

def inspect(specialized: Pair[int, str], default: Pair):
    reveal_type(specialized)  # revealed: tuple[int, str]
    reveal_type(default)  # revealed: tuple[Unknown, Unknown]
```

### Imported tagged typed-dictionary aliases

A stub can define a generic tagged union containing a typed dictionary and expose a concrete
specialization through a function signature:

`events.pyi`:

```pyi
from typing import Generic, Literal, TypeVar, TypedDict, Union

T = TypeVar("T")

class ObjectEvent(TypedDict, Generic[T]):
    type: Literal["ADDED"]
    object: T

class BookmarkEvent(TypedDict):
    type: Literal["BOOKMARK"]
    object: object

DecodedEvent = Union[ObjectEvent[T], BookmarkEvent, None]

def get_event() -> DecodedEvent[int]: ...
```

After excluding the other union members, Python code sees the concrete typed-dictionary field type:

`main.py`:

```py
from events import get_event

event = get_event()
if event is not None and event["type"] != "BOOKMARK":
    reveal_type(event)  # revealed: ObjectEvent[int]
    reveal_type(event["object"])  # revealed: int
    event["object"].bit_length()
```

### In stringified annotations

Generic implicit type aliases can be specialized in stringified annotations:

```py
from typing_extensions import TypeVar

T = TypeVar("T")

MyList = list[T]

def _(
    list_of_ints: "MyList[int]",
):
    reveal_type(list_of_ints)  # revealed: list[int]
```

### Tuple unpacking

```toml
[environment]
python-version = "3.11"
```

```py
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U")
V = TypeVar("V")

X = tuple[T, *tuple[U, ...], V]
Y = X[T, tuple[int, str, U], bytes]

def g(obj: Y[bool, range]):
    reveal_type(obj)  # revealed: tuple[bool, *tuple[tuple[int, str, range], ...], bytes]
```

### Error cases

A generic alias that is already fully specialized cannot be specialized again:

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Protocol, TypeVar, TypedDict

ListOfInts = list[int]

# error: [not-subscriptable] "Cannot subscript non-generic type `list[int]`"
def _(doubly_specialized: ListOfInts[int]):
    reveal_type(doubly_specialized)  # revealed: Unknown

type ListOfInts2 = list[int]
# error: [not-subscriptable] "Cannot subscript non-generic type alias `ListOfInts2`"
DoublySpecialized = ListOfInts2[int]

def _(doubly_specialized: DoublySpecialized):
    reveal_type(doubly_specialized)  # revealed: Unknown

# error: [not-subscriptable] "Cannot subscript non-generic type `<class 'list[int]'>`"
List = list[int][int]

# error: [not-subscriptable] "Cannot subscript non-generic type `<class 'list[int]'>`"
WorseList = list[int][0]

def _(doubly_specialized: List, doubly_specialized_2: WorseList):
    reveal_type(doubly_specialized)  # revealed: Unknown
    reveal_type(doubly_specialized_2)  # revealed: Unknown

Tuple = tuple[int, str]

# error: [not-subscriptable] "Cannot subscript non-generic type `tuple[int, str]`"
def _(doubly_specialized: Tuple[int]):
    reveal_type(doubly_specialized)  # revealed: Unknown

T = TypeVar("T")
T_co = TypeVar("T_co", covariant=True)

class LegacyProto(Protocol[T_co]):
    pass

LegacyProtoInt = LegacyProto[int]

# error: [not-subscriptable] "Cannot subscript non-generic type `LegacyProto[int]`"
def _(doubly_specialized: LegacyProtoInt[int]):
    reveal_type(doubly_specialized)  # revealed: Unknown

class Proto[T](Protocol):
    pass

ProtoInt = Proto[int]

# error: [not-subscriptable] "Cannot subscript non-generic type `Proto[int]`"
def _(doubly_specialized: ProtoInt[int]):
    reveal_type(doubly_specialized)  # revealed: Unknown

# TODO: TypedDict is just a function object at runtime, we should emit an error
class LegacyDict(TypedDict[T]):
    # error: [unbound-type-variable]
    x: T

# TODO: should be a `not-subscriptable` error
LegacyDictInt = LegacyDict[int]

# TODO: should be a `not-subscriptable` error
def _(doubly_specialized: LegacyDictInt[int]):
    # TODO: should be `Unknown`
    reveal_type(doubly_specialized)  # revealed: @Todo(Inference of subscript on special form)

class Dict[T](TypedDict):
    x: T

DictInt = Dict[int]

# error: [not-subscriptable] "Cannot subscript non-generic type `Dict[int]`"
def _(doubly_specialized: DictInt[int]):
    reveal_type(doubly_specialized)  # revealed: Unknown

Union = list[str] | list[int]

# error: [not-subscriptable] "Cannot subscript non-generic type `list[str] | list[int]`"
def _(doubly_specialized: Union[int]):
    reveal_type(doubly_specialized)  # revealed: Unknown

type MyListAlias[T] = list[T]
MyListOfInts = MyListAlias[int]

# error: [not-subscriptable] "Cannot subscript non-generic type `MyListAlias[int]`"
def _(doubly_specialized: MyListOfInts[int]):
    reveal_type(doubly_specialized)  # revealed: Unknown
```

### Incorrect number of type arguments

Specializing a generic implicit type alias with an incorrect number of type arguments also results
in an error:

```py
from typing_extensions import TypeVar

T = TypeVar("T")
U = TypeVar("U")

MyList = list[T]
MyDict = dict[T, U]

def _(
    # error: [invalid-type-arguments] "Too many type arguments: expected 1, got 2"
    list_too_many_args: MyList[int, str],
    # error: [invalid-type-arguments] "No type argument provided for required type variable `U`"
    dict_too_few_args: MyDict[int],
):
    reveal_type(list_too_many_args)  # revealed: list[Unknown]
    reveal_type(dict_too_few_args)  # revealed: dict[Unknown, Unknown]
```

Trying to specialize a non-name node results in an error:

```py
from ty_extensions._internal import TypeOf

IntOrStr = int | str

def this_does_not_work() -> TypeOf[IntOrStr]:
    raise NotImplementedError()

def _(
    # error: [invalid-type-form] "Only simple names and dotted names can be subscripted in parameter annotations"
    specialized: this_does_not_work()[int],
):
    reveal_type(specialized)  # revealed: Unknown
```

### Union without a binding context

Similarly, if you try to specialize a union type without a binding context, we emit an error:

```py
from typing import TypeVar

T = TypeVar("T")

# error: [invalid-type-form] "Only simple names and dotted names can be subscripted in type expressions"
# error: [unbound-type-variable]
# error: [unbound-type-variable]
x: (list[T] | set[T])[int]

def _():
    # TODO: `list[Unknown] | set[Unknown]` might be better
    reveal_type(x)  # revealed: Unknown
```

### Snapshots for verbose diagnostics

```toml
[environment]
python-version = "3.12"
```

```py
type ListOfInts2 = list[int]

# snapshot: not-subscriptable
DoublySpecialized = ListOfInts2[int]
```

```snapshot
error[not-subscriptable]: Cannot subscript non-generic type alias `ListOfInts2`
 --> src/mdtest_snippet.py:4:21
  |
4 | DoublySpecialized = ListOfInts2[int]
  |                     -----------^^^^^
  |                     |
  |                     Alias to `list[int]`, which is already specialized
```

```py
ThreeInts = tuple[int, int, int]

# snapshot: not-subscriptable
three_ints: ThreeInts[int]
```

```snapshot
error[not-subscriptable]: Cannot subscript non-generic type `tuple[int, int, int]`
 --> src/mdtest_snippet.py:8:13
  |
8 | three_ints: ThreeInts[int]
  |             ---------^^^^^
  |             |
  |             Type is already specialized
```

```py
class A[T]: ...

AliasForA = A[int]

# snapshot: not-subscriptable
alias_for_a: AliasForA[int]
```

```snapshot
error[not-subscriptable]: Cannot subscript non-generic type `A[int]`
  --> src/mdtest_snippet.py:14:14
   |
14 | alias_for_a: AliasForA[int]
   |              ---------^^^^^
   |              |
   |              Type is already specialized
```

### Multiple definitions

#### Shadowed definitions

When a generic type alias shadows a definition from an outer scope, the inner definition is used:

```py
from typing_extensions import TypeVar

T = TypeVar("T")

MyAlias = list[T]

def outer():
    MyAlias = set[T]

    def _(x: MyAlias[int]):
        reveal_type(x)  # revealed: set[int]
```

An unreachable class binding gives the same result whether the argument or the entire annotation is
quoted.

```py
from typing import Union

Alias = Union[int, str]

class C:
    if False:
        Alias = list[str]

    def f(
        self,
        x: tuple["Alias"],  # error: [invalid-type-form]
        y: "tuple[Alias]",  # error: [invalid-type-form]
    ):
        reveal_type(x)  # revealed: tuple[Unknown]
        reveal_type(y)  # revealed: tuple[Unknown]
```

#### Statically known conditions

```py
from typing_extensions import TypeVar

T = TypeVar("T")

if True:
    MyAlias1 = list[T]
else:
    MyAlias1 = set[T]

if False:
    MyAlias2 = list[T]
else:
    MyAlias2 = set[T]

def _(
    x1: MyAlias1[int],
    x2: MyAlias2[int],
):
    reveal_type(x1)  # revealed: list[int]
    reveal_type(x2)  # revealed: set[int]
```

#### Conditionally defined type variables

A generic alias uses the reachable definition of a type variable, including when the variable is
quoted on the right-hand side.

```py
from typing import TypeVar

if 1 == 1:
    T = TypeVar("T", bound=int)
else:
    T = TypeVar("T", bound=str)

Direct = list[T]
Quoted = list["T"]

def inspect(direct: Direct[int], quoted: Quoted[int]):
    reveal_type(direct)  # revealed: list[int]
    reveal_type(quoted)  # revealed: list[int]
```

#### Statically unknown conditions

If several definitions are visible, we emit an error:

```py
from typing_extensions import TypeVar

T = TypeVar("T")

def flag() -> bool:
    return True

if flag():
    MyAlias = list[T]
else:
    MyAlias = set[T]

# It is questionable whether this should be supported or not. It might also be reasonable to
# emit an error here (e.g. "Invalid subscript of object of type `<class 'list[T@MyAlias]'> |
# <class 'set[T@MyAlias]'>` in type expression"). If we ever choose to do so, the revealed
# type should probably be `Unknown`.
def _(x: MyAlias[int]):
    reveal_type(x)  # revealed: list[int] | set[int]
```

## `Literal`s

We also support `typing.Literal` in implicit type aliases.

```py
from typing import Literal
from enum import Enum

IntLiteral1 = Literal[26]
IntLiteral2 = Literal[0x1A]
IntLiterals = Literal[-1, 0, 1]
NestedLiteral = Literal[Literal[1]]
StringLiteral = Literal["a"]
BytesLiteral = Literal[b"b"]
BoolLiteral = Literal[True]
MixedLiterals = Literal[1, "a", True, None]

class Color(Enum):
    RED = 0
    GREEN = 1
    BLUE = 2

EnumLiteral = Literal[Color.RED]

def _(
    int_literal1: IntLiteral1,
    int_literal2: IntLiteral2,
    int_literals: IntLiterals,
    nested_literal: NestedLiteral,
    string_literal: StringLiteral,
    bytes_literal: BytesLiteral,
    bool_literal: BoolLiteral,
    mixed_literals: MixedLiterals,
    enum_literal: EnumLiteral,
):
    reveal_type(int_literal1)  # revealed: Literal[26]
    reveal_type(int_literal2)  # revealed: Literal[26]
    reveal_type(int_literals)  # revealed: Literal[-1, 0, 1]
    reveal_type(nested_literal)  # revealed: Literal[1]
    reveal_type(string_literal)  # revealed: Literal["a"]
    reveal_type(bytes_literal)  # revealed: Literal[b"b"]
    reveal_type(bool_literal)  # revealed: Literal[True]
    reveal_type(mixed_literals)  # revealed: Literal[1, "a", True] | None
    reveal_type(enum_literal)  # revealed: Literal[Color.RED]
```

We reject invalid uses:

```py
# error: [invalid-type-form] "Type arguments for `Literal` must be `None`, a literal value (int, bool, str, or bytes), or an enum member"
LiteralInt = Literal[int]

reveal_type(LiteralInt)  # revealed: Unknown

def _(weird: LiteralInt):
    reveal_type(weird)  # revealed: Unknown

# error: [not-subscriptable] "Cannot subscript non-generic type `Literal[26]`"
def _(weird: IntLiteral1[int]):
    reveal_type(weird)  # revealed: Unknown
```

## `Annotated`

Basic usage:

```py
from typing import Annotated

MyAnnotatedInt = Annotated[int, "some metadata", 1, 2, 3]

def _(annotated_int: MyAnnotatedInt):
    reveal_type(annotated_int)  # revealed: int
```

Usage with generics:

```py
from typing import TypeVar

T = TypeVar("T")

Deprecated = Annotated[T, "deprecated attribute"]

class C:
    old: Deprecated[int]

reveal_type(C().old)  # revealed: int
```

If the metadata argument is missing, we emit an error (because this code fails at runtime), but
still use the first element as the type, when used in annotations:

```py
# error: [invalid-type-form] "Special form `typing.Annotated` expected at least 2 arguments (one type and at least one metadata element)"
WronglyAnnotatedInt = Annotated[int]

def _(wrongly_annotated_int: WronglyAnnotatedInt):
    reveal_type(wrongly_annotated_int)  # revealed: int
```

## `Optional`

Starting with Python 3.14, `Optional[int]` creates an instance of `typing.Union`, which is an alias
for `types.UnionType`. We only support this new behavior and do not attempt to model the details of
the pre-3.14 behavior:

```py
from typing import Optional

MyOptionalInt = Optional[int]

reveal_type(MyOptionalInt)  # revealed: <types.UnionType special-form 'int | None'>

def _(optional_int: MyOptionalInt):
    reveal_type(optional_int)  # revealed: int | None
```

A special case is `Optional[None]`, which is equivalent to `None`:

```py
JustNone = Optional[None]

reveal_type(JustNone)  # revealed: None

def _(just_none: JustNone):
    reveal_type(just_none)  # revealed: None
```

Invalid uses:

```py
# error: [invalid-type-form] "`typing.Optional` requires exactly one argument"
Optional[int, str]
```

## `LiteralString`, `NoReturn`, `Never`

```py
from typing_extensions import LiteralString, NoReturn, Never

MyLiteralString = LiteralString
MyNoReturn = NoReturn
MyNever = Never

reveal_type(MyLiteralString)  # revealed: <special-form 'typing.LiteralString'>
reveal_type(MyNoReturn)  # revealed: <special-form 'typing.NoReturn'>
reveal_type(MyNever)  # revealed: <special-form 'typing.Never'>

def _(
    ls: MyLiteralString,
    nr: MyNoReturn,
    nv: MyNever,
):
    reveal_type(ls)  # revealed: LiteralString
    reveal_type(nr)  # revealed: Never
    reveal_type(nv)  # revealed: Never
```

## `Tuple`

We support implicit type aliases using `typing.Tuple`:

```py
from typing import Tuple

IntAndStr = Tuple[int, str]
SingleInt = Tuple[int]
Ints = Tuple[int, ...]
EmptyTuple = Tuple[()]

def _(int_and_str: IntAndStr, single_int: SingleInt, ints: Ints, empty_tuple: EmptyTuple):
    reveal_type(int_and_str)  # revealed: tuple[int, str]
    reveal_type(single_int)  # revealed: tuple[int]
    reveal_type(ints)  # revealed: tuple[int, ...]
    reveal_type(empty_tuple)  # revealed: tuple[()]
```

Invalid uses cause diagnostics:

```py
from typing import Tuple

# error: [invalid-type-form] "Int literals are not allowed in this context in a type expression"
Invalid = Tuple[int, 1]

def _(invalid: Invalid):
    reveal_type(invalid)  # revealed: tuple[int, Unknown]
```

## `Union`

We support implicit type aliases using `typing.Union`:

```py
from typing import Union

IntOrStr = Union[int, str]
IntOrStrOrBytes = Union[int, Union[str, bytes]]

reveal_type(IntOrStr)  # revealed: <types.UnionType special-form 'int | str'>
reveal_type(IntOrStrOrBytes)  # revealed: <types.UnionType special-form 'int | str | bytes'>

def _(
    int_or_str: IntOrStr,
    int_or_str_or_bytes: IntOrStrOrBytes,
):
    reveal_type(int_or_str)  # revealed: int | str
    reveal_type(int_or_str_or_bytes)  # revealed: int | str | bytes
```

If a single type is given, no `types.UnionType` instance is created:

```py
JustInt = Union[int]

reveal_type(JustInt)  # revealed: <class 'int'>

def _(just_int: JustInt):
    reveal_type(just_int)  # revealed: int
```

An empty `typing.Union` leads to a `TypeError` at runtime, so we emit an error. We still infer
`Never` when used as a type expression, which seems reasonable for an empty union:

```py
# error: [invalid-type-form] "`typing.Union` requires at least one type argument"
EmptyUnion = Union[()]

reveal_type(EmptyUnion)  # revealed: <types.UnionType special-form 'Never'>

def _(empty: EmptyUnion):
    reveal_type(empty)  # revealed: Never
```

Other invalid uses are also caught:

```py
# error: [invalid-type-form] "Int literals are not allowed in this context in a type expression"
Invalid = Union[str, 1]

def _(
    invalid: Invalid,
):
    reveal_type(invalid)  # revealed: str | Unknown
```

## `type[…]` and `Type[…]`

### `type[…]`

We support implicit type aliases using `type[…]`:

```py
from typing import Any, Union, Protocol, TypeVar, Generic

T = TypeVar("T")

class A: ...
class B: ...
class G(Generic[T]): ...

class P(Protocol):
    def method(self) -> None: ...

SubclassOfA = type[A]
SubclassOfAny = type[Any]
SubclassOfAOrB1 = type[A | B]
SubclassOfAOrB2 = type[A] | type[B]
SubclassOfAOrB3 = Union[type[A], type[B]]
SubclassOfG = type[G]  # error: [missing-type-argument]
SubclassOfGInt = type[G[int]]
SubclassOfP = type[P]

reveal_type(SubclassOfA)  # revealed: <special-form 'type[A]'>
reveal_type(SubclassOfAny)  # revealed: <special-form 'type[Any]'>
reveal_type(SubclassOfAOrB1)  # revealed: <special-form 'type[A | B]'>
reveal_type(SubclassOfAOrB2)  # revealed: <types.UnionType special-form 'type[A | B]'>
reveal_type(SubclassOfAOrB3)  # revealed: <types.UnionType special-form 'type[A | B]'>
reveal_type(SubclassOfG)  # revealed: <special-form 'type[G[Unknown]]'>
reveal_type(SubclassOfGInt)  # revealed: <special-form 'type[G[int]]'>
reveal_type(SubclassOfP)  # revealed: <special-form 'type[P]'>

def _(
    subclass_of_a: SubclassOfA,
    subclass_of_any: SubclassOfAny,
    subclass_of_a_or_b1: SubclassOfAOrB1,
    subclass_of_a_or_b2: SubclassOfAOrB2,
    subclass_of_a_or_b3: SubclassOfAOrB3,
    subclass_of_g: SubclassOfG,
    subclass_of_g_int: SubclassOfGInt,
    subclass_of_p: SubclassOfP,
):
    reveal_type(subclass_of_a)  # revealed: type[A]
    reveal_type(subclass_of_a())  # revealed: A

    reveal_type(subclass_of_any)  # revealed: type[Any]
    reveal_type(subclass_of_any())  # revealed: Any

    reveal_type(subclass_of_a_or_b1)  # revealed: type[A | B]
    reveal_type(subclass_of_a_or_b1())  # revealed: A | B

    reveal_type(subclass_of_a_or_b2)  # revealed: type[A | B]
    reveal_type(subclass_of_a_or_b2())  # revealed: A | B

    reveal_type(subclass_of_a_or_b3)  # revealed: type[A | B]
    reveal_type(subclass_of_a_or_b3())  # revealed: A | B

    reveal_type(subclass_of_g)  # revealed: type[G[Unknown]]
    reveal_type(subclass_of_g())  # revealed: G[Unknown]

    reveal_type(subclass_of_g_int)  # revealed: type[G[int]]
    reveal_type(subclass_of_g_int())  # revealed: G[int]

    reveal_type(subclass_of_p)  # revealed: type[P]
```

Using `type[]` with a union type alias distributes the `type[]` over the union elements:

```py
from typing import Union

class C: ...
class D: ...

UnionAlias1 = C | D
UnionAlias2 = Union[C, D]

SubclassOfUnionAlias1 = type[UnionAlias1]
SubclassOfUnionAlias2 = type[UnionAlias2]

reveal_type(SubclassOfUnionAlias1)  # revealed: <special-form 'type[C | D]'>
reveal_type(SubclassOfUnionAlias2)  # revealed: <special-form 'type[C | D]'>

def _(
    subclass_of_union_alias1: SubclassOfUnionAlias1,
    subclass_of_union_alias2: SubclassOfUnionAlias2,
):
    reveal_type(subclass_of_union_alias1)  # revealed: type[C | D]
    reveal_type(subclass_of_union_alias1())  # revealed: C | D

    reveal_type(subclass_of_union_alias2)  # revealed: type[C | D]
    reveal_type(subclass_of_union_alias2())  # revealed: C | D
```

Invalid uses result in diagnostics:

```py
from typing import Literal

# error: [invalid-type-form]
InvalidSubclassOf1 = type[1]

# TODO: This should be an error
InvalidSubclassOfLiteral = type[Literal[42]]

def _(
    invalid_subclass_of_1: InvalidSubclassOf1,
    invalid_subclass_of_literal: InvalidSubclassOfLiteral,
):
    reveal_type(invalid_subclass_of_1)  # revealed: type[Unknown]
    # TODO: this should be `type[Unknown]` or `Unknown`
    reveal_type(invalid_subclass_of_literal)  # revealed: <class 'int'>
```

### Subscripted generic alias inside `type[…]`

A generic alias can also be specialized inside a `type[…]` annotation.

#### Valid specializations

The PEP 613 spelling and `typing.Type[…]` take the same path:

```py
from typing import Generic, Type, TypeAlias, TypeVar

T = TypeVar("T")
U = TypeVar("U")

class Pair(Generic[T, U]): ...

PairAlias = Pair[T, U]
Pep613Pair: TypeAlias = Pair[T, U]

def implicit(x: type[PairAlias[int, str]]):
    reveal_type(x)  # revealed: type[Pair[int, str]]

def pep_613(x: type[Pep613Pair[int, str]]):
    reveal_type(x)  # revealed: type[Pair[int, str]]

def uppercase_type(x: Type[PairAlias[int, str]]):
    reveal_type(x)  # revealed: type[Pair[int, str]]

def partially_specialized(x: type[PairAlias[int, T]]):
    reveal_type(x)  # revealed: type[Pair[int, T@partially_specialized]]
```

#### Incorrect type-argument counts

A generic alias specialized inside `type[…]` must receive the correct number of type arguments:

```py
from typing import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")

class Pair(Generic[T, U]): ...

PairAlias = Pair[T, U]

def _(
    # error: [invalid-type-arguments] "No type argument provided for required type variable `U`"
    too_few: type[PairAlias[int]],
    # error: [invalid-type-arguments] "Too many type arguments: expected 2, got 3"
    too_many: type[PairAlias[int, str, bool]],
):
    reveal_type(too_few)  # revealed: type[Pair[Unknown, Unknown]]
    reveal_type(too_many)  # revealed: type[Pair[Unknown, Unknown]]
```

#### Type-variable bounds

Specializing an alias inside `type[…]` enforces the upper bound of its type variable:

```py
from typing import Generic, TypeVar

Bounded = TypeVar("Bounded", bound=int)

class BoundedBox(Generic[Bounded]): ...

BoundedAlias = BoundedBox[Bounded]

def _(
    # error: [invalid-type-arguments] "Type `str` is not assignable to upper bound `int` of type variable `Bounded@BoundedAlias`"
    violated_bound: type[BoundedAlias[str]],
):
    reveal_type(violated_bound)  # revealed: type[BoundedBox[Unknown]]
```

#### Type-variable constraints

Specializing an alias inside `type[…]` also enforces constraints on its type variable:

```py
from typing import Generic, TypeVar

Constrained = TypeVar("Constrained", int, str)

class ConstrainedBox(Generic[Constrained]): ...

ConstrainedAlias = ConstrainedBox[Constrained]

def _(
    # error: [invalid-type-arguments] "Type `bytes` does not satisfy constraints `int`, `str` of type variable `Constrained@ConstrainedAlias`"
    violated_constraint: type[ConstrainedAlias[bytes]],
):
    reveal_type(violated_constraint)  # revealed: type[ConstrainedBox[Unknown]]
```

#### Bounds on union-valued aliases

The upper bound of a type variable is enforced even when its alias resolves to a union:

```py
from typing import TypeVar

Bounded = TypeVar("Bounded", bound=int)
BoundedUnionAlias = list[Bounded] | set[Bounded]

def _(
    # error: [invalid-type-arguments] "Type `str` is not assignable to upper bound `int` of type variable `Bounded@BoundedUnionAlias`"
    union_violated_bound: type[BoundedUnionAlias[str]],
):
    reveal_type(union_violated_bound)  # revealed: type[list[Unknown] | set[Unknown]]
```

#### Invalid nested subscripts

Subscripting an already-subscripted alias inside `type[…]` is invalid, just as it is outside it:

```py
from typing import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")

class Pair(Generic[T, U]): ...

PairAlias = Pair[T, U]

def _(
    # error: [invalid-type-form] "Only simple names and dotted names can be subscripted in parameter annotations"
    double_subscript: type[PairAlias[T, U][int, str]],
):
    reveal_type(double_subscript)  # revealed: type[Unknown]
```

#### Assignments to class-backed aliases

An object assigned to a specialized alias inside `type[…]` must match the class it represents:

```py
from typing import Generic, TypeVar

T = TypeVar("T")
U = TypeVar("U")

class Pair(Generic[T, U]): ...

PairAlias = Pair[T, U]

# error: [invalid-assignment] "Object of type `<class 'int'>` is not assignable to `type[Pair[int, str]]`"
assigned: type[PairAlias[int, str]] = int
```

#### Assignments to union-valued aliases

An object assigned to a union-valued alias inside `type[…]` must match one of the union elements:

```py
from typing import TypeVar

T = TypeVar("T")
UnionAlias = list[T] | set[T]

# error: [invalid-assignment] "Object of type `<class 'str'>` is not assignable to `type[list[int] | set[int]]`"
assigned_union: type[UnionAlias[int]] = str
```

#### Other alias representations

An alias does not have to be backed by a class. Stringified, transparent, `Annotated` and
union-valued aliases all specialize inside `type[…]` the same way they do outside it:

```py
from __future__ import annotations

from typing import Annotated, TypeAlias, TypeVar

T = TypeVar("T")

StringAlias: TypeAlias = "list[T]"
TransparentAlias: TypeAlias = T
AnnotatedAlias = Annotated[list[T], "metadata"]
UnionAlias = list[T] | set[T]

def _(
    string: type[StringAlias[int]],
    transparent: type[TransparentAlias[int]],
    annotated: type[AnnotatedAlias[int]],
    union: type[UnionAlias[int]],
):
    reveal_type(string)  # revealed: type[list[int]]
    reveal_type(transparent)  # revealed: type[int]
    reveal_type(annotated)  # revealed: type[list[int]]
    reveal_type(union)  # revealed: type[list[int] | set[int]]
```

#### Callable aliases

A callable is not a class object, so specializing a `Callable` alias inside `type[…]` is rejected,
just as a directly spelled callable is:

```py
from typing import Callable, TypeVar

T = TypeVar("T")

CallableAlias = Callable[[T], T]

def _(
    # error: [invalid-type-form] "The argument to `type[]` must be a class object type"
    callable_: type[CallableAlias[int]],
):
    reveal_type(callable_)  # revealed: type[Unknown]
```

### `Type[…]`

The same also works for `typing.Type[…]`:

```py
from typing import Any, Union, Protocol, TypeVar, Generic, Type

T = TypeVar("T")

class A: ...
class B: ...
class G(Generic[T]): ...

class P(Protocol):
    def method(self) -> None: ...

SubclassOfA = Type[A]
SubclassOfAny = Type[Any]
SubclassOfAOrB1 = Type[A | B]
SubclassOfAOrB2 = Type[A] | Type[B]
SubclassOfAOrB3 = Union[Type[A], Type[B]]
SubclassOfG = Type[G]  # error: [missing-type-argument]
SubclassOfGInt = Type[G[int]]
SubclassOfP = Type[P]

reveal_type(SubclassOfA)  # revealed: <special-form 'type[A]'>
reveal_type(SubclassOfAny)  # revealed: <special-form 'type[Any]'>
reveal_type(SubclassOfAOrB1)  # revealed: <special-form 'type[A | B]'>
reveal_type(SubclassOfAOrB2)  # revealed: <types.UnionType special-form 'type[A | B]'>
reveal_type(SubclassOfAOrB3)  # revealed: <types.UnionType special-form 'type[A | B]'>
reveal_type(SubclassOfG)  # revealed: <special-form 'type[G[Unknown]]'>
reveal_type(SubclassOfGInt)  # revealed: <special-form 'type[G[int]]'>
reveal_type(SubclassOfP)  # revealed: <special-form 'type[P]'>

def _(
    subclass_of_a: SubclassOfA,
    subclass_of_any: SubclassOfAny,
    subclass_of_a_or_b1: SubclassOfAOrB1,
    subclass_of_a_or_b2: SubclassOfAOrB2,
    subclass_of_a_or_b3: SubclassOfAOrB3,
    subclass_of_g: SubclassOfG,
    subclass_of_g_int: SubclassOfGInt,
    subclass_of_p: SubclassOfP,
):
    reveal_type(subclass_of_a)  # revealed: type[A]
    reveal_type(subclass_of_a())  # revealed: A

    reveal_type(subclass_of_any)  # revealed: type[Any]
    reveal_type(subclass_of_any())  # revealed: Any

    reveal_type(subclass_of_a_or_b1)  # revealed: type[A | B]
    reveal_type(subclass_of_a_or_b1())  # revealed: A | B

    reveal_type(subclass_of_a_or_b2)  # revealed: type[A | B]
    reveal_type(subclass_of_a_or_b2())  # revealed: A | B

    reveal_type(subclass_of_a_or_b3)  # revealed: type[A | B]
    reveal_type(subclass_of_a_or_b3())  # revealed: A | B

    reveal_type(subclass_of_g)  # revealed: type[G[Unknown]]
    reveal_type(subclass_of_g())  # revealed: G[Unknown]

    reveal_type(subclass_of_g_int)  # revealed: type[G[int]]
    reveal_type(subclass_of_g_int())  # revealed: G[int]

    reveal_type(subclass_of_p)  # revealed: type[P]
```

Invalid uses result in diagnostics:

```py
# error: [invalid-type-form]
InvalidSubclass = Type[1]
```

## Other `typing` special forms

The following special forms from the `typing` module are also supported in implicit type aliases:

```py
from typing import List, Dict, Set, FrozenSet, ChainMap, Counter, DefaultDict, Deque, OrderedDict

MyList = List[str]
MySet = Set[str]
MyDict = Dict[str, int]
MyFrozenSet = FrozenSet[str]
MyChainMap = ChainMap[str, int]
MyCounter = Counter[str]
MyDefaultDict = DefaultDict[str, int]
MyDeque = Deque[str]
MyOrderedDict = OrderedDict[str, int]

reveal_type(MyList)  # revealed: <class 'list[str]'>
reveal_type(MySet)  # revealed: <class 'set[str]'>
reveal_type(MyDict)  # revealed: <class 'dict[str, int]'>
reveal_type(MyFrozenSet)  # revealed: <class 'frozenset[str]'>
reveal_type(MyChainMap)  # revealed: <class 'ChainMap[str, int]'>
reveal_type(MyCounter)  # revealed: <class 'Counter[str]'>
reveal_type(MyDefaultDict)  # revealed: <class 'defaultdict[str, int]'>
reveal_type(MyDeque)  # revealed: <class 'deque[str]'>
reveal_type(MyOrderedDict)  # revealed: <class 'OrderedDict[str, int]'>

def _(
    my_list: MyList,
    my_set: MySet,
    my_dict: MyDict,
    my_frozen_set: MyFrozenSet,
    my_chain_map: MyChainMap,
    my_counter: MyCounter,
    my_default_dict: MyDefaultDict,
    my_deque: MyDeque,
    my_ordered_dict: MyOrderedDict,
):
    reveal_type(my_list)  # revealed: list[str]
    reveal_type(my_set)  # revealed: set[str]
    reveal_type(my_dict)  # revealed: dict[str, int]
    reveal_type(my_frozen_set)  # revealed: frozenset[str]
    reveal_type(my_chain_map)  # revealed: ChainMap[str, int]
    reveal_type(my_counter)  # revealed: Counter[str]
    reveal_type(my_default_dict)  # revealed: defaultdict[str, int]
    reveal_type(my_deque)  # revealed: deque[str]
    reveal_type(my_ordered_dict)  # revealed: OrderedDict[str, int]
```

All of them are supported in unions:

```py
NoneOrList = None | List[str]
NoneOrSet = None | Set[str]
NoneOrDict = None | Dict[str, int]
NoneOrFrozenSet = None | FrozenSet[str]
NoneOrChainMap = None | ChainMap[str, int]
NoneOrCounter = None | Counter[str]
NoneOrDefaultDict = None | DefaultDict[str, int]
NoneOrDeque = None | Deque[str]
NoneOrOrderedDict = None | OrderedDict[str, int]

ListOrNone = List[int] | None
SetOrNone = Set[int] | None
DictOrNone = Dict[str, int] | None
FrozenSetOrNone = FrozenSet[int] | None
ChainMapOrNone = ChainMap[str, int] | None
CounterOrNone = Counter[str] | None
DefaultDictOrNone = DefaultDict[str, int] | None
DequeOrNone = Deque[str] | None
OrderedDictOrNone = OrderedDict[str, int] | None

reveal_type(NoneOrList)  # revealed: <types.UnionType special-form 'None | list[str]'>
reveal_type(NoneOrSet)  # revealed: <types.UnionType special-form 'None | set[str]'>
reveal_type(NoneOrDict)  # revealed: <types.UnionType special-form 'None | dict[str, int]'>
reveal_type(NoneOrFrozenSet)  # revealed: <types.UnionType special-form 'None | frozenset[str]'>
reveal_type(NoneOrChainMap)  # revealed: <types.UnionType special-form 'None | ChainMap[str, int]'>
reveal_type(NoneOrCounter)  # revealed: <types.UnionType special-form 'None | Counter[str]'>
reveal_type(NoneOrDefaultDict)  # revealed: <types.UnionType special-form 'None | defaultdict[str, int]'>
reveal_type(NoneOrDeque)  # revealed: <types.UnionType special-form 'None | deque[str]'>
reveal_type(NoneOrOrderedDict)  # revealed: <types.UnionType special-form 'None | OrderedDict[str, int]'>

reveal_type(ListOrNone)  # revealed: <types.UnionType special-form 'list[int] | None'>
reveal_type(SetOrNone)  # revealed: <types.UnionType special-form 'set[int] | None'>
reveal_type(DictOrNone)  # revealed: <types.UnionType special-form 'dict[str, int] | None'>
reveal_type(FrozenSetOrNone)  # revealed: <types.UnionType special-form 'frozenset[int] | None'>
reveal_type(ChainMapOrNone)  # revealed: <types.UnionType special-form 'ChainMap[str, int] | None'>
reveal_type(CounterOrNone)  # revealed: <types.UnionType special-form 'Counter[str] | None'>
reveal_type(DefaultDictOrNone)  # revealed: <types.UnionType special-form 'defaultdict[str, int] | None'>
reveal_type(DequeOrNone)  # revealed: <types.UnionType special-form 'deque[str] | None'>
reveal_type(OrderedDictOrNone)  # revealed: <types.UnionType special-form 'OrderedDict[str, int] | None'>

def _(
    none_or_list: NoneOrList,
    none_or_set: NoneOrSet,
    none_or_dict: NoneOrDict,
    none_or_frozen_set: NoneOrFrozenSet,
    none_or_chain_map: NoneOrChainMap,
    none_or_counter: NoneOrCounter,
    none_or_default_dict: NoneOrDefaultDict,
    none_or_deque: NoneOrDeque,
    none_or_ordered_dict: NoneOrOrderedDict,
    list_or_none: ListOrNone,
    set_or_none: SetOrNone,
    dict_or_none: DictOrNone,
    frozen_set_or_none: FrozenSetOrNone,
    chain_map_or_none: ChainMapOrNone,
    counter_or_none: CounterOrNone,
    default_dict_or_none: DefaultDictOrNone,
    deque_or_none: DequeOrNone,
    ordered_dict_or_none: OrderedDictOrNone,
):
    reveal_type(none_or_list)  # revealed: None | list[str]
    reveal_type(none_or_set)  # revealed: None | set[str]
    reveal_type(none_or_dict)  # revealed: None | dict[str, int]
    reveal_type(none_or_frozen_set)  # revealed: None | frozenset[str]
    reveal_type(none_or_chain_map)  # revealed: None | ChainMap[str, int]
    reveal_type(none_or_counter)  # revealed: None | Counter[str]
    reveal_type(none_or_default_dict)  # revealed: None | defaultdict[str, int]
    reveal_type(none_or_deque)  # revealed: None | deque[str]
    reveal_type(none_or_ordered_dict)  # revealed: None | OrderedDict[str, int]

    reveal_type(list_or_none)  # revealed: list[int] | None
    reveal_type(set_or_none)  # revealed: set[int] | None
    reveal_type(dict_or_none)  # revealed: dict[str, int] | None
    reveal_type(frozen_set_or_none)  # revealed: frozenset[int] | None
    reveal_type(chain_map_or_none)  # revealed: ChainMap[str, int] | None
    reveal_type(counter_or_none)  # revealed: Counter[str] | None
    reveal_type(default_dict_or_none)  # revealed: defaultdict[str, int] | None
    reveal_type(deque_or_none)  # revealed: deque[str] | None
    reveal_type(ordered_dict_or_none)  # revealed: OrderedDict[str, int] | None
```

Invalid uses result in diagnostics:

```py
from typing import List, Dict

# error: [invalid-type-form] "Int literals are not allowed in this context in a type expression"
InvalidList = List[1]

# error: [invalid-type-form] "`typing.List` requires exactly 1 argument, got 2"
ListTooManyArgs = List[int, str]

# error: [invalid-type-form] "Int literals are not allowed in this context in a type expression"
InvalidDict1 = Dict[1, str]

# error: [invalid-type-form] "Int literals are not allowed in this context in a type expression"
InvalidDict2 = Dict[str, 2]

# error: [invalid-type-form] "`typing.Dict` requires exactly 2 arguments, got 1"
DictTooFewArgs = Dict[str]

# error: [invalid-type-form] "`typing.Dict` requires exactly 2 arguments, got 3"
DictTooManyArgs = Dict[str, int, float]

def _(
    invalid_list: InvalidList,
    list_too_many_args: ListTooManyArgs,
    invalid_dict1: InvalidDict1,
    invalid_dict2: InvalidDict2,
    dict_too_few_args: DictTooFewArgs,
    dict_too_many_args: DictTooManyArgs,
):
    reveal_type(invalid_list)  # revealed: list[Unknown]
    reveal_type(list_too_many_args)  # revealed: list[Unknown]
    reveal_type(invalid_dict1)  # revealed: dict[Unknown, str]
    reveal_type(invalid_dict2)  # revealed: dict[str, Unknown]
    reveal_type(dict_too_few_args)  # revealed: dict[Unknown, Unknown]
    reveal_type(dict_too_many_args)  # revealed: dict[Unknown, Unknown]
```

## `Callable[...]`

We support implicit type aliases using `Callable[...]`:

```py
from typing import Callable, Union

CallableNoArgs = Callable[[], None]
BasicCallable = Callable[[int, str], bytes]
GradualCallable = Callable[..., str]

reveal_type(CallableNoArgs)  # revealed: <Callable special-form '() -> None'>
reveal_type(BasicCallable)  # revealed: <Callable special-form '(int, str, /) -> bytes'>
reveal_type(GradualCallable)  # revealed: <Callable special-form '(...) -> str'>

def _(
    callable_no_args: CallableNoArgs,
    basic_callable: BasicCallable,
    gradual_callable: GradualCallable,
):
    reveal_type(callable_no_args)  # revealed: () -> None
    reveal_type(basic_callable)  # revealed: (int, str, /) -> bytes
    reveal_type(gradual_callable)  # revealed: (...) -> str
```

Nested callables work as expected:

```py
TakesCallable = Callable[[Callable[[int], str]], bytes]
ReturnsCallable = Callable[[int], Callable[[str], bytes]]

def _(takes_callable: TakesCallable, returns_callable: ReturnsCallable):
    reveal_type(takes_callable)  # revealed: ((int, /) -> str, /) -> bytes
    reveal_type(returns_callable)  # revealed: (int, /) -> ((str, /) -> bytes)
```

Invalid uses result in diagnostics:

```py
# error: [invalid-type-form] "Special form `Callable` expected exactly two arguments (parameter types and return type)"
InvalidCallable1 = Callable[[int]]

# error: [invalid-type-form] "The first argument to `Callable` must be either a list of types, ParamSpec, Concatenate, or `...`"
InvalidCallable2 = Callable[int, str]

reveal_type(InvalidCallable1)  # revealed: <Callable special-form '(...) -> Unknown'>
reveal_type(InvalidCallable2)  # revealed: <Callable special-form '(...) -> Unknown'>

def _(invalid_callable1: InvalidCallable1, invalid_callable2: InvalidCallable2):
    reveal_type(invalid_callable1)  # revealed: (...) -> Unknown
    reveal_type(invalid_callable2)  # revealed: (...) -> Unknown
```

## Stringified annotations

From the [typing spec on type aliases](https://typing.python.org/en/latest/spec/aliases.html):

> Type aliases may be as complex as type hints in annotations – anything that is acceptable as a
> type hint is acceptable in a type alias

An assignment of a string literal creates a string variable, rather than an implicit type alias:

```py
AliasForStr = "str"

# error: [invalid-type-form] "Variable of type `Literal["str"]` is not allowed in a parameter annotation"
def _(s: AliasForStr):
    reveal_type(s)  # revealed: Unknown
```

A union with a string operand is invalid at runtime. We report that error, but still interpret the
original union expression when the alias is used as a type:

```py
IntOrStr = int | "str"  # error: [unsupported-operator]

reveal_type(IntOrStr)  # revealed: Unknown

def _(int_or_str: IntOrStr):
    reveal_type(int_or_str)  # revealed: int | str
```

This alias has no type parameters and is thus not subscriptable, even though its runtime value is
`Unknown`:

```py
def invalid(value: IntOrStr[int]):  # error: [not-subscriptable]
    reveal_type(value)  # revealed: Unknown
```

We *do* support stringified annotations if they appear in a position where a type expression is
syntactically expected:

```py
from typing import Union, List, Dict, Annotated, Callable

ListOfInts1 = list["int"]
ListOfInts2 = List["int"]
StrOrStyle = Union[str, "Style"]
SubclassOfStyle = type["Style"]
DictStrToStyle = Dict[str, "Style"]
AnnotatedStyle = Annotated["Style", "metadata"]
CallableStyleToStyle = Callable[["Style"], "Style"]

class Style: ...

def _(
    list_of_ints1: ListOfInts1,
    list_of_ints2: ListOfInts2,
    str_or_style: StrOrStyle,
    subclass_of_style: SubclassOfStyle,
    dict_str_to_style: DictStrToStyle,
    annotated_style: AnnotatedStyle,
    callable_style_to_style: CallableStyleToStyle,
):
    reveal_type(list_of_ints1)  # revealed: list[int]
    reveal_type(list_of_ints2)  # revealed: list[int]
    reveal_type(str_or_style)  # revealed: str | Style
    reveal_type(subclass_of_style)  # revealed: type[Style]
    reveal_type(dict_str_to_style)  # revealed: dict[str, Style]
    reveal_type(annotated_style)  # revealed: Style
    reveal_type(callable_style_to_style)  # revealed: (Style, /) -> Style
```

## Ordinary assignments remain values

An assignment that is never used in a type expression is not checked as a type alias. In particular,
`Self` can be stored as a value, and a list of classes is an ordinary list.

```py
from typing_extensions import Self

class Node:
    marker = Self
    classes = [int, str]
```

## Invalid implicit aliases

A valid runtime expression can still be invalid as a type expression. We reject using such a value
as an annotation, rather than reporting an error on its ordinary assignment:

```py
Number = 1 + 2
one = 1
ForwardedNumber = one

def inspect(
    expression: Number,  # snapshot: invalid-type-form
    forwarded: ForwardedNumber,  # error: [invalid-type-form]
    specialized: Number[int],  # error: [invalid-type-form]
    quoted: "Number",  # error: [invalid-type-form]
):
    reveal_type(expression)  # revealed: Unknown
    reveal_type(forwarded)  # revealed: Unknown
    reveal_type(specialized)  # revealed: Unknown
    reveal_type(quoted)  # revealed: Unknown
```

```snapshot
error[invalid-type-form]: Variable `Number` cannot be used as a type
 --> src/mdtest_snippet.py:6:17
  |
6 |     expression: Number,  # snapshot: invalid-type-form
  |                 ^^^^^^
info: `Number` is not a valid type alias
info: Invalid binary operator `+` in a type alias definition
 --> src/mdtest_snippet.py:1:10
  |
1 | Number = 1 + 2
  |          ^^^^^
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

An expression that evaluates to a class does not automatically define a type alias. The diagnostic
explains why its original definition is invalid as a type expression:

```py
Called = type(1)

# snapshot: invalid-type-form
def inspect(called: Called):
    reveal_type(called)  # revealed: Unknown
```

```snapshot
error[invalid-type-form]: Variable `Called` cannot be used as a type
  --> src/mdtest_snippet.py:18:21
   |
18 | def inspect(called: Called):
   |                     ^^^^^^
info: `Called` is not a valid type alias
info: Function calls are not allowed in type alias definitions
  --> src/mdtest_snippet.py:15:10
   |
15 | Called = type(1)
   |          ^^^^^^^
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

Other calls, indexing into a list or dictionary, conditional expressions, and boolean operations
also remain ordinary values, even if they evaluate to a class or `Any`. Assigning such a value to
another name does not make it a type alias:

```py
Evaluated = eval("int")
CalledGeneric = (lambda: list)()
Indexed = [int][0]
Classes = [int]
IndexedName = Classes[0]
Mixed = [int, 1]
IndexedMixed = Mixed[0]
Mapping = {"type": int}
IndexedMapping = Mapping["type"]
Conditional = int if 1 < 3 else str
Boolean = list or set
ForwardedCalled = Called

def inspect(
    evaluated: Evaluated,  # error: [invalid-type-form]
    specialized: CalledGeneric[int],  # error: [invalid-type-form]
    indexed: Indexed,  # error: [invalid-type-form]
    indexed_name: IndexedName,  # error: [invalid-type-form]
    indexed_mixed: IndexedMixed,  # error: [invalid-type-form]
    indexed_mapping: IndexedMapping,  # error: [invalid-type-form]
    conditional: Conditional,  # error: [invalid-type-form]
    boolean: Boolean,  # error: [invalid-type-form]
    forwarded: ForwardedCalled,  # error: [invalid-type-form]
):
    reveal_type(evaluated)  # revealed: Unknown
    reveal_type(specialized)  # revealed: Unknown
    reveal_type(indexed_mixed)  # revealed: Unknown
```

Errors in type arguments remain visible even when the alias itself is invalid:

```py
def invalid_arguments(
    # error: [invalid-type-form]
    # error: [unresolved-reference]
    single: CalledGeneric[Missing],
    # error: [invalid-type-form]
    # error: [unresolved-reference]
    multiple: CalledGeneric[int, Missing],
    # error: [invalid-type-form]
    # error: [unsupported-operator]
    computed: CalledGeneric[1 + "bad"],
): ...
```

Invalid aliases in string annotations also recover without evaluating nested runtime expressions:

```py
def invalid_string(value: "CalledGeneric[lambda: int]"): ...  # error: [invalid-type-form]
```

## Invalid expressions with nested scopes

Lambdas and comprehensions are invalid type arguments, even when they refer to type variables:

```py
from typing import TypeVar

T = TypeVar("T")
LambdaAlias = list[lambda: T]  # error: [invalid-type-form]
ComprehensionAlias = list[[T for _ in []]]  # error: [invalid-type-form]

def inspect(lambda_alias: LambdaAlias, comprehension_alias: ComprehensionAlias):
    reveal_type(lambda_alias)  # revealed: list[Unknown]
    reveal_type(comprehension_alias)  # revealed: list[Unknown]
```

## Imported invalid implicit aliases

Importing a value, accessing it through its module, or assigning it to another name does not make it
a valid type alias, even when the value is a class. This also holds when the defining module is a
dependency that is not checked:

```toml
[environment]
extra-paths = ["/dependencies"]
```

`/dependencies/values.py`:

```py
Number = 1 + 2
Forwarded = Number
ComputedClass = (lambda: int)()
ForwardedClass = ComputedClass
```

`main.py`:

```py
from values import ForwardedClass

# snapshot: invalid-type-form
def inspect_forwarded(forwarded: ForwardedClass):
    reveal_type(forwarded)  # revealed: Unknown
```

```snapshot
error[invalid-type-form]: Variable `ForwardedClass` cannot be used as a type
 --> src/main.py:4:34
  |
4 | def inspect_forwarded(forwarded: ForwardedClass):
  |                                  ^^^^^^^^^^^^^^
info: `ForwardedClass` is not a valid type alias
info: Function calls are not allowed in type alias definitions
 --> dependencies/values.py:3:17
  |
3 | ComputedClass = (lambda: int)()
  |                 ^^^^^^^^^^^^^^^
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

Quoted attribute references name the attribute used in the annotation, while the explanation points
to its original definition:

`quoted.py`:

```py
import values

# snapshot: invalid-type-form
def inspect_quoted(attribute: "values.Number"): ...
```

```snapshot
error[invalid-type-form]: Variable `values.Number` cannot be used as a type
 --> src/quoted.py:4:32
  |
4 | def inspect_quoted(attribute: "values.Number"): ...
  |                                ^^^^^^^^^^^^^
info: `values.Number` is not a valid type alias
info: Invalid binary operator `+` in a type alias definition
 --> dependencies/values.py:1:10
  |
1 | Number = 1 + 2
  |          ^^^^^
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

The same restriction applies to direct imports, module attributes, and local assignments:

```py
import values
from values import Number, Forwarded, ComputedClass

Local = Number
LocalClass = ComputedClass
AttributeClass = values.ComputedClass

def inspect(
    imported: Number,  # error: [invalid-type-form]
    attribute: values.Number,  # error: [invalid-type-form]
    forwarded: Forwarded,  # error: [invalid-type-form]
    local: Local,  # error: [invalid-type-form]
):
    reveal_type(local)  # revealed: Unknown

def inspect_classes(
    imported: ComputedClass,  # error: [invalid-type-form]
    attribute: values.ComputedClass,  # error: [invalid-type-form]
    local: LocalClass,  # error: [invalid-type-form]
    local_attribute: AttributeClass,  # error: [invalid-type-form]
):
    reveal_type(local_attribute)  # revealed: Unknown
```

## Suppressions on alias definitions

The assignment below is valid runtime code; the error belongs to the use of `Number` as a type.

We explain the error by inferring the assignment's right-hand side as a type expression at its
original source location. The resulting diagnostics are attached as notes on the error at the use,
not reported as separate errors on the assignment. This inference must bypass the assignment's
suppression: the test checks that the ignore remains unused and that the explanation is still shown.

```py
# error: [unused-ignore-comment]
Number = 1 + 2  # ty: ignore[invalid-type-form]

# snapshot: invalid-type-form
def inspect(value: Number): ...
```

```snapshot
error[invalid-type-form]: Variable `Number` cannot be used as a type
 --> src/mdtest_snippet.py:5:20
  |
5 | def inspect(value: Number): ...
  |                    ^^^^^^
info: `Number` is not a valid type alias
info: Invalid binary operator `+` in a type alias definition
 --> src/mdtest_snippet.py:2:10
  |
2 | Number = 1 + 2  # ty: ignore[invalid-type-form]
  |          ^^^^^
info: See the following page for a reference on valid type expressions:
info: https://typing.python.org/en/latest/spec/annotations.html#type-and-annotation-expressions
```

## Disabled invalid implicit alias diagnostics

Disabling `invalid-type-form` does not make invalid aliases valid:

```toml
[rules]
invalid-type-form = "ignore"
```

```py
Number = 1 + 2

def inspect(number: Number, specialized: Number[int]):
    reveal_type(number)  # revealed: Unknown
    reveal_type(specialized)  # revealed: Unknown
```

An invalid union member cannot be hidden by simplification, and forwarding or nesting the alias
preserves its `Unknown` fallback:

```py
from typing_extensions import Self

class Node:
    Simplified = object | Self
    Forwarded = Simplified
    Nested = tuple[Forwarded, int]

    def inspect(self, simplified: Simplified, forwarded: Forwarded, nested: Nested):
        reveal_type(simplified)  # revealed: Unknown
        reveal_type(forwarded)  # revealed: Unknown
        reveal_type(nested)  # revealed: tuple[Unknown, int]
```

## Recursive

### Old union syntax

Recursive aliases are displayed using their declared names.

```py
from typing import Union

Recursive = list[Union["Recursive", None]]

def _(r: Recursive):
    reveal_type(r)  # revealed: Recursive
```

### New union syntax

```toml
[environment]
python-version = "3.12"
```

```py
from typing import List, Dict

RecursiveList1 = list["RecursiveList1 | None"]
RecursiveList2 = List["RecursiveList2 | None"]
RecursiveDict1 = dict[str, "RecursiveDict1 | None"]
RecursiveDict2 = Dict[str, "RecursiveDict2 | None"]
RecursiveDict3 = dict["RecursiveDict3", int]
RecursiveDict4 = Dict["RecursiveDict4", int]

def _(
    recursive_list1: RecursiveList1,
    recursive_list2: RecursiveList2,
    recursive_dict1: RecursiveDict1,
    recursive_dict2: RecursiveDict2,
    recursive_dict3: RecursiveDict3,
    recursive_dict4: RecursiveDict4,
):
    reveal_type(recursive_list1)  # revealed: RecursiveList1
    reveal_type(recursive_list2)  # revealed: RecursiveList2
    reveal_type(recursive_dict1)  # revealed: RecursiveDict1
    reveal_type(recursive_dict2)  # revealed: RecursiveDict2
    reveal_type(recursive_dict3)  # revealed: RecursiveDict3
    reveal_type(recursive_dict4)  # revealed: RecursiveDict4
```

Truthiness operations inspect the closed unfolding of a recursive alias:

```py
def is_empty(value: RecursiveList1) -> bool:
    return not value
```

### Nested values

```toml
[environment]
python-version = "3.12"
```

An implicit recursive alias checks the leaves of nested values, just like an alias declared with
`type`.

```py
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to

Tree = int | tuple["Tree"]
type NamedTree = int | tuple[NamedTree]

static_assert(is_assignable_to(Tree, NamedTree))
static_assert(is_assignable_to(NamedTree, Tree))
static_assert(not is_assignable_to(tuple[tuple[str]], Tree))

def valid_tree() -> Tree:
    return (((1,),),)

def invalid_tree() -> Tree:
    return ((("leaf",),),)  # error: [invalid-explicit-return]
```

### Displaying aliases with the same name

```toml
[environment]
python-version = "3.12"
```

Recursive aliases retain their declared names when imported under another name. When different
aliases or classes share a name, the display includes their modules to distinguish them, including
inside type arguments.

`left.py`:

```py
Tree = list["Tree | None"]

class Item: ...
```

`right.py`:

```py
Tree = dict[str, "Tree | None"]

class Item: ...
```

`classes.py`:

```py
class Tree: ...
```

`modern.py`:

```py
type Tree = tuple[Tree, ...]
```

`main.py`:

```py
from typing import TypeVar
from left import Tree as Left
from right import Tree as Right
from classes import Tree as Class
from modern import Tree as Modern
from left import Item as LeftItem
from right import Item as RightItem

def inspect(value: tuple[Left, Right, Class, Modern]):
    # revealed: tuple[left.Tree, right.Tree, classes.Tree, modern.Tree]
    reveal_type(value)

T = TypeVar("T")
Container = list["Container[T] | T"]

def inspect_arguments(value: tuple[Container[LeftItem], Container[RightItem]]):
    reveal_type(value)  # revealed: tuple[Container[left.Item], Container[right.Item]]
```

### Recursive aliases across annotation contexts

A recursive alias keeps its identity through imports, re-exports, and attribute access, in both
function signatures and variable annotations.

`aliases.py`:

```py
from typing import TypeVar

T = TypeVar("T")
Tree = T | list["Tree[T]"]
Plain = list["Plain | None"]
```

`forward.py`:

```py
from aliases import Tree, Plain
```

`main.py`:

```py
from forward import Tree, Plain
import aliases

def inspect(a: Plain, b: Tree[int], c: aliases.Plain, d: aliases.Tree[int]):
    reveal_type(a)  # revealed: Plain
    reveal_type(b)  # revealed: Tree[int]
    reveal_type(c)  # revealed: Plain
    reveal_type(d)  # revealed: Tree[int]
    reveal_type(c[0])  # revealed: Plain | None

def assign():
    value: Tree[int]
    # error: [invalid-assignment] "is not assignable to `Tree[int]`"
    value = "bad"
    other: aliases.Plain
    # error: [invalid-assignment] "is not assignable to `Plain`"
    other = 1

valid: Tree[int] = [1, [2]]
```

### Recursive aliases provide tuple element contexts

A recursive tuple alias supplies the expected types for its elements, including the parameters of a
lambda expression.

```toml
[environment]
python-version = "3.12"
```

```py
from collections.abc import Callable

Implicit = tuple[Callable[[int], int], "Implicit | None"]
type Pep695 = tuple[Callable[[int], int], Pep695 | None]

implicit: Implicit = (lambda value: reveal_type(value) or value, None)  # revealed: int
pep695: Pep695 = (lambda value: reveal_type(value) or value, None)  # revealed: int
```

### Recursive aliases in union contexts

```toml
[environment]
python-version = "3.12"
```

#### Nested dictionary literals

An outer `None` alternative does not prevent a recursive alias from supplying the expected type for
a nested dictionary. Implicit aliases and PEP 695 aliases accept the same values.

```py
Value = str | dict[str, "Value | None"]
type Pep695Value = str | dict[str, Pep695Value | None]

implicit: dict[str, Value | None] = {"input": {"location": "file"}}
pep695: dict[str, Pep695Value | None] = {"input": {"location": "file"}}

invalid: dict[str, Value | None] = {"input": {"location": 1}}  # error: [invalid-assignment]
```

#### Subscript assignments

The expected value type of a dictionary supplies the list element type for both literals and
comprehensions, even when that value type includes a recursive alias and `None`.

```py
Value = str | list["Value | None"]
type Pep695Value = str | list[Pep695Value | None]

def implicit(data: dict[str, Value | None], values: list[Value | None]):
    data["fields"] = ["name"]
    data["filtered"] = [value for value in values if value is not None]

def pep695(data: dict[str, Pep695Value | None], values: list[Pep695Value | None]):
    data["fields"] = ["name"]
    data["filtered"] = [value for value in values if value is not None]
```

#### Return after narrowing

A value remains compatible with the recursive alias after excluding one of its alternatives. It can
be placed in a dictionary whose values have that alias type.

```py
Value = str | list["Value | None"] | dict[str, "Value | None"]
type Pep695Value = str | list[Pep695Value | None] | dict[str, Pep695Value | None]

def implicit(value: Value | None) -> Value | None:
    if isinstance(value, list):
        return None
    return {"items": value}

def pep695(value: Pep695Value | None) -> Pep695Value | None:
    if isinstance(value, list):
        return None
    return {"items": value}
```

### String variables are not recursive aliases

A string assignment remains a runtime value even when its contents describe a recursive type. A PEP
613 alias can use a quoted type expression as its right-hand side.

```py
from typing import TypeAlias

PlainString = "list[int]"
RecursiveString = "list[RecursiveString]"
QuotedList: TypeAlias = "list[QuotedList]"

def inspect(
    plain: PlainString,  # error: [invalid-type-form]
    recursive: RecursiveString,  # error: [invalid-type-form]
    alias: QuotedList,
):
    reveal_type(plain)  # revealed: Unknown
    reveal_type(recursive)  # revealed: Unknown
    reveal_type(alias)  # revealed: QuotedList
```

### Invalid cycles

An implicit alias cannot include itself as a union member without a containing type. The error is
reported once at the definition, even when the alias is used in multiple annotations.

```py
from typing import Union

# snapshot: cyclic-type-alias-definition
IntOr = Union[int, "IntOr"]

def first(value: IntOr): ...
def second(value: IntOr): ...
```

```snapshot
error[cyclic-type-alias-definition]: Type alias `IntOr` has a circular definition
 --> src/mdtest_snippet.py:4:9
  |
4 | IntOr = Union[int, "IntOr"]
  |         ^^^^^^^^^^^^^^^^^^^
```

The same restriction applies to mutually recursive aliases.

```py
First = Union[int, "Second"]  # error: [cyclic-type-alias-definition] "Type alias `First` has a circular definition"
Second = Union[str, "First"]  # error: [cyclic-type-alias-definition] "Type alias `Second` has a circular definition"

def inspect(first: First, second: Second): ...
```

### Invalid generic cycles

Specializing a recursive reference does not guard its cycle. A generic implicit alias cannot include
a specialization of itself as a union member.

```py
from typing import TypeVar, Union

T = TypeVar("T")
Alias = Union[T, "Alias[T]"]  # error: [cyclic-type-alias-definition]
Growing = Union[T, "Growing[list[T]]"]  # error: [cyclic-type-alias-definition]

def inspect(bare: Alias, specialized: Alias[int], growing: Growing[int]): ...
```

### Invalid recursive alias bodies

`Self` cannot appear in a type alias. Repeated uses of a recursive alias report the error once, at
its definition.

```py
from typing_extensions import Self

class Node:
    # error: [invalid-type-form] "`Self` cannot be used in a type alias"
    Tree = tuple[Self, "Node.Tree"]

def first(value: Node.Tree): ...
def second(value: Node.Tree): ...
```

Errors that are also detected while inferring the assignment's runtime value are reported once.

```py
Tree = tuple["Tree", 1]  # error: [invalid-type-form]

def first(value: Tree): ...
def second(value: Tree): ...
```

### Suppressing invalid recursive alias bodies

A suppression on an alias definition applies to errors in its type expression. The suppression is
used even when the assignment is valid as a runtime expression.

```toml
[rules]
unused-ignore-comment = "error"
```

```py
from typing_extensions import Self

class Node:
    Tree = tuple[Self, "Node.Tree"]  # ty: ignore[invalid-type-form]

def inspect(value: Node.Tree): ...
```

### Invalid bodies in mutually recursive aliases

Using an alias also checks the bodies of aliases it references. An error in a mutually recursive
alias is reported once at its definition.

```py
from typing_extensions import Self

class Node:
    First = tuple["Node.Second"]
    # error: [invalid-type-form] "`Self` cannot be used in a type alias"
    Second = tuple[Self, "Node.First"]

def inspect(value: Node.First): ...
```

### Recursive aliases inside unchecked functions

`no_type_check` suppresses errors in nested class bodies, including errors in recursive aliases used
by a nested function.

```py
from typing import no_type_check
from typing_extensions import Self

@no_type_check
def unchecked():
    class Node:
        Tree = tuple[Self, "Node.Tree"]

    def inspect(value: Node.Tree): ...
```

### Mutually recursive aliases

The two aliases alternate the type allowed at each depth. A tuple does not hide an invalid leaf.

```py
Even = int | tuple["Odd"]
Odd = str | tuple["Even"]

def valid_even() -> Even:
    return ((1,),)

def valid_odd() -> Odd:
    return (("leaf",),)

def invalid_even() -> Even:
    return (("leaf",),)  # error: [invalid-explicit-return]

def invalid_odd() -> Odd:
    return ((1,),)  # error: [invalid-explicit-return]
```

### Mutually recursive aliases using `typing.Union`

```py
from typing import Union

DictState = dict[str, "State"]
ListState = list["State"]
State = Union[int, DictState, ListState]

valid: State = {"children": [1]}
invalid: State = [b"leaf"]  # error: [invalid-assignment]
```

The recursive reference can also occur inside another union.

```py
JsonDict = dict[str, Union[int, "JsonStruct"]]
JsonList = list[Union[int, "JsonStruct"]]
JsonStruct = Union[JsonDict, JsonList]

valid_struct: JsonStruct = [{"key": 1}]
invalid_struct: JsonStruct = {"key": b"leaf"}  # error: [invalid-assignment]
```

The outer alias can also include `None` via `Optional`.

```py
from typing import Optional

Obj = dict[str, "Value"]
Array = list["Value"]
Value = Optional[Union[Obj, Array]]

valid_optional: Value = [None, {"key": None}]
invalid_optional: Value = [1]  # error: [invalid-assignment]
```

### Copying a recursive union of tuples

`tuple()` preserves the length and element types of each alternative.

```py
from typing import Union
from typing_extensions import assert_type

Children = list["Tree"]
Tree = Union[tuple[str], tuple[str, Children]]

def copy(tree: Tree):
    assert_type(tuple(tree), Tree)

def copy_extended(tree: Tree | tuple[int]):
    assert_type(tuple(tree), Tree | tuple[int])
```

### Deleting a key from a recursive union

Each union member must allow deletion of the key.

```py
from typing import Union
from typing_extensions import TypedDict

class Leaf(TypedDict, extra_items=int):
    required: int

Children = dict[str, "Tree"]
Tree = Union[Leaf, Children]

def remove(tree: Tree):
    del tree["extra"]  # ok
    del tree["required"]  # error: [invalid-argument-type] "Cannot delete required key"

Nodes = dict[str, "Node"]
Node = Union[str, Nodes]

def remove_node(node: Node):
    del node["key"]  # error: [not-subscriptable]
```

### A recursive union used in a generic base class

Both the base class and the sequence refer forward to the same union, as in
[Eclipse AAS Core Meta](https://github.com/eclipse-aascw/aas-core-meta/blob/feab6a1c7047e4b05f636c1fa16dfe5d3469b661/aas_core_meta/marker.py#L29).

```py
from typing import Mapping, Sequence, TypeVar, Union

K = TypeVar("K", bound=str)

class JSONObject(Mapping[K, "JSONValue"]): ...

JSONArray = Sequence["JSONValue"]
JSONValue = Union[None, bool, int, float, str, JSONArray, JSONObject[str]]

def read(obj: JSONObject[str]) -> JSONValue:
    return obj["key"]

invalid: JSONValue = object()  # error: [invalid-assignment]
```

### Forward references in mutually recursive aliases

A union can refer forward to a single tuple alias. Both aliases converge even when nothing uses
them.

```py
from typing import Union

A = Union["B", int]
B = tuple["A"]
```

### Direct and indirect recursion through the same union

`A` refers to itself both directly and through `B`. Both paths pass through a list.

```py
from typing import Union

A = Union["B", list["A"]]
B = Union[list["A"], int]

valid: A = [[1]]
invalid: A = [["leaf"]]  # error: [invalid-assignment]
```

### Displaying mutually recursive containers

Two mutually recursive containers preserve the name of the outer alias when displaying its type.

```py
A = list["B"]
B = tuple["A"]

def f(x: A):
    reveal_type(x)  # revealed: A
```

### Self-recursion within mutually recursive aliases

An inner tuple can refer both to itself and to the outer tuple. Indexing preserves their distinct
element types, and both references enforce those types on returned values.

```py
Outer = tuple[int, "Inner | None"]
Inner = tuple[str, "Outer | None", "Inner | None"]

def inspect(outer: Outer):
    inner = outer[1]
    if inner is not None:
        reveal_type(inner[0])  # revealed: str
        reveal_type(inner[1])  # revealed: Outer | None
        reveal_type(inner[2])  # revealed: Inner | None
        next_outer = inner[1]
        if next_outer is not None:
            reveal_type(next_outer[0])  # revealed: int
        next_inner = inner[2]
        if next_inner is not None:
            reveal_type(next_inner[0])  # revealed: str

def valid() -> Outer:
    return (1, ("inner", (2, None), ("inner", None, None)))

def invalid_outer() -> Outer:
    return (1, ("inner", ("bad", None), None))  # error: [invalid-explicit-return]

def invalid_inner() -> Outer:
    return (1, ("inner", None, (2, None, None)))  # error: [invalid-explicit-return]
```

### A recursive union with a self-recursive tuple member

A union can refer to a tuple that recurses both through the union and through itself. These
references preserve their type arguments when the union is specialized.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypeVar, Union

T = TypeVar("T")
Tree = Union[int, "Node[T]"]
Node = tuple[T, "Tree[T]", "Node[T] | None"]
type Pep695Tree[T] = int | Pep695Node[T]
type Pep695Node[T] = tuple[T, Pep695Tree[T], Pep695Node[T] | None]

def inspect(value: Tree[int], pep695: Pep695Tree[int]):
    reveal_type(value)  # revealed: Tree[int]
    reveal_type(pep695)  # revealed: int | tuple[int, Pep695Tree[int], Pep695Node[int] | None]

valid: Tree[str] = ("leaf", 1, None)
invalid: Tree[str] = (1, 1, None)  # error: [invalid-assignment]
pep695_valid: Pep695Tree[str] = ("leaf", 1, None)
pep695_invalid: Pep695Tree[str] = (1, 1, None)  # error: [invalid-assignment]
```

### Three mutually recursive generic aliases

The three aliases alternate containers while preserving the leaf type. Currently, only the alias at
the start of the cycle retains its name; the others appear as unfoldings that refer back to it.

```py
from typing import TypeVar

T = TypeVar("T")
A = T | list["B[T]"]
B = T | tuple["C[T]"]
C = T | dict[str, "A[T]"]

def inspect(a: A[int], b: B[int], c: C[int]):
    reveal_type(a)  # revealed: A[int]
    reveal_type(b)  # revealed: int | tuple[int | dict[str, A[int]]]
    reveal_type(c)  # revealed: int | dict[str, A[int]]

def valid() -> A[int]:
    return [({"leaf": [({"leaf": 1},)]},)]

def invalid() -> A[int]:
    return [({"leaf": "bad"},)]  # error: [invalid-explicit-return]
```

### Self-recursion within three mutually recursive generic aliases

Each alias preserves its own element type and the shared type argument when a tuple refers back to
itself or either of the other aliases.

```py
from typing import TypeVar

T = TypeVar("T")
Outer = tuple[T, "Middle[T] | None"]
Middle = tuple[list[T], "Inner[T] | None", "Middle[T] | None"]
Inner = tuple[set[T], "Outer[T] | None", "Middle[T] | None", "Inner[T] | None"]

def inspect(outer: Outer[int]):
    reveal_type(outer[0])  # revealed: int
    middle = outer[1]
    if middle is None:
        return
    reveal_type(middle[0])  # revealed: list[int]
    reveal_type(middle[2])  # revealed: Middle[int] | None
    inner = middle[1]
    if inner is None:
        return
    reveal_type(inner[0])  # revealed: set[int]
    reveal_type(inner[1])  # revealed: Outer[int] | None
    reveal_type(inner[2])  # revealed: Middle[int] | None
    reveal_type(inner[3])  # revealed: Inner[int] | None
```

### Shared references in mutually recursive aliases

```toml
[environment]
python-version = "3.12"
```

A tuple can reach the same alias both directly and through another alias. Both paths preserve the
leaf type, including when they return to the outer tuple. The implicit aliases describe the same
types as their PEP 695 counterparts.

```py
from ty_extensions import static_assert
from ty_extensions._internal import is_equivalent_to

Root = tuple[int, "Branch | None", "Shared | None"]
Branch = tuple["Shared | None"]
Shared = tuple["Root | None", "Branch | None"]

type Pep695Root = tuple[int, Pep695Branch | None, Pep695Shared | None]
type Pep695Branch = tuple[Pep695Shared | None]
type Pep695Shared = tuple[Pep695Root | None, Pep695Branch | None]

static_assert(is_equivalent_to(Root, Pep695Root))
static_assert(is_equivalent_to(Branch, Pep695Branch))
static_assert(is_equivalent_to(Shared, Pep695Shared))

def inspect(root: Root):
    reveal_type(root[0])  # revealed: int
    branch = root[1]
    if branch is not None:
        shared = branch[0]
        if shared is not None:
            next_root = shared[0]
            if next_root is not None:
                reveal_type(next_root[0])  # revealed: int
    shared = root[2]
    if shared is not None:
        branch = shared[1]
        if branch is not None:
            next_shared = branch[0]
            if next_shared is not None:
                next_root = next_shared[0]
                if next_root is not None:
                    reveal_type(next_root[0])  # revealed: int

def valid() -> Root:
    return (1, None, (None, (((2, None, None), None),)))

def invalid() -> Root:
    return (1, None, (None, ((("bad", None, None), None),)))  # error: [invalid-explicit-return]
```

### Shared references with changing type arguments

Each alias binds its own type parameter. Traversing a branch wraps that parameter in a list, whether
the branch is reached directly or through the shared alias.

```py
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U")
V = TypeVar("V")
Root = tuple[T, "Branch[T] | None", "Shared[T] | None"]
Branch = tuple["Shared[list[U]] | None"]
Shared = tuple["Root[V] | None", "Branch[V] | None"]

def inspect(root: Root[int]):
    reveal_type(root[0])  # revealed: int
    branch = root[1]
    if branch is not None:
        shared = branch[0]
        if shared is not None:
            next_root = shared[0]
            if next_root is not None:
                reveal_type(next_root[0])  # revealed: list[int]
    shared = root[2]
    if shared is not None:
        branch = shared[1]
        if branch is not None:
            next_shared = branch[0]
            if next_shared is not None:
                next_root = next_shared[0]
                if next_root is not None:
                    reveal_type(next_root[0])  # revealed: list[int]

def valid() -> Root[int]:
    return (1, None, (None, ((([2], None, None), None),)))

def invalid() -> Root[int]:
    return (1, None, (None, (((["bad"], None, None), None),)))  # error: [invalid-explicit-return]
```

### Generic recursion through different paths

Returning to the outer alias directly preserves its type argument. Returning through another alias
can change that argument without changing the type of the other path.

```py
from typing import TypeVar

T = TypeVar("T")
U = TypeVar("U")
V = TypeVar("V")
Root = tuple[T, "Direct[T] | None", "Via[T] | None"]
Direct = tuple[U, "Root[U] | None"]
Via = tuple[V, "Direct[list[V]] | None"]

def inspect(root: Root[int]):
    reveal_type(root[0])  # revealed: int
    direct = root[1]
    if direct is not None:
        reveal_type(direct[0])  # revealed: int
        next_root = direct[1]
        if next_root is not None:
            reveal_type(next_root[0])  # revealed: int
    via = root[2]
    if via is not None:
        reveal_type(via[0])  # revealed: int
        direct = via[1]
        if direct is not None:
            reveal_type(direct[0])  # revealed: list[int]
            next_root = direct[1]
            if next_root is not None:
                reveal_type(next_root[0])  # revealed: list[int]

def valid() -> Root[int]:
    return (1, (2, None), (3, ([4], None)))

def invalid() -> Root[int]:
    return (1, None, (2, ("bad", None)))  # error: [invalid-explicit-return]
```

### Recursive callable parameters

A recursive callable accepts another callable with the same signature. Its recursive parameter
retains this requirement when the callable is invoked.

```py
from typing import Callable

Callback = Callable[["Callback"], int]

def invoke(callback: Callback):
    reveal_type(callback(callback))  # revealed: int
    callback(1)  # error: [invalid-argument-type]
```

### Copying dictionaries with recursive callable values

Copying a dictionary preserves its recursive callable value type, including callables with gradual
parameter lists.

```py
from typing import Callable

Callback = Callable[..., "Callback"]

def copy_callbacks(value: dict[str, Callback]):
    copied: dict[str, Callback] = dict(value)  # ok
```

This also applies when the callable is one alternative of a recursive union.

```py
Value = float | None | Callable[..., "Value"]

def copy_values(value: dict[str, Value]):
    copied: dict[str, Value] = dict(value)  # ok
```

### Recursion through generic alias arguments

```toml
[environment]
python-version = "3.12"
```

A helper alias can carry a recursive reference in its type arguments, including when the helper
returns its argument unchanged.

```py
type Identity[T] = T
type Container[T] = tuple[T]

First = int | tuple["Identity[First]"]
Second = int | Container["Second"]

def valid_first() -> First:
    return (((1,),),)

def invalid_first() -> First:
    return ((("leaf",),),)  # error: [invalid-explicit-return]

def valid_second() -> Second:
    return (((1,),),)

def invalid_second() -> Second:
    return ((("leaf",),),)  # error: [invalid-explicit-return]
```

### Unguarded recursion through generic aliases

An alias that returns its argument unchanged does not make a recursive definition valid, even when
the helper is applied more than once. We recover from these cycles before using the alias.

```toml
[environment]
python-version = "3.12"
```

```py
type Identity[T] = T

Direct = Identity["Direct"]  # error: [cyclic-type-alias-definition]
Repeated = Identity[Identity["Repeated"]]  # error: [cyclic-type-alias-definition]

def inspect(direct: Direct, repeated: Repeated):
    reveal_type(direct)  # revealed: Divergent
    reveal_type(repeated)  # revealed: Divergent
    direct[0]
    repeated[0]
```

A union member does not make an unguarded cycle valid.

```py
WithLeaf = int | Identity["WithLeaf"]  # error: [cyclic-type-alias-definition]

def inspect_union(value: WithLeaf):
    reveal_type(value)  # revealed: Divergent
    value[0]
```

### Generic recursive aliases

Type arguments are preserved at every recursive occurrence. A nested value with a different leaf
type is rejected.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypeVar
from ty_extensions import static_assert
from ty_extensions._internal import is_assignable_to

T = TypeVar("T")
Tree = T | tuple["Tree[T]"]
type NamedTree[T] = T | tuple[NamedTree[T]]

static_assert(is_assignable_to(Tree[int], NamedTree[int]))
static_assert(is_assignable_to(NamedTree[int], Tree[int]))
static_assert(not is_assignable_to(Tree[str], Tree[int]))

def valid() -> Tree[int]:
    return (((1,),),)

def invalid() -> Tree[int]:
    return ((("bad",),),)  # error: [invalid-explicit-return]
```

Type arguments can themselves be recursive aliases; their display preserves each application.

```py
def inspect(value: Tree[Tree[int]]):
    reveal_type(value)  # revealed: Tree[Tree[int]]
```

### Recursive alias contexts in generic calls

A recursive alias can appear inside a generic function's list parameter. Both legacy and PEP 695
functions infer result types from the elements of the argument list.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypeVar

T = TypeVar("T")
W = TypeVar("W")
Tree = T | tuple["Tree[T]"]

def first_list(value: list[Tree[W]]) -> W:
    raise NotImplementedError

def modern_first_list[W](value: list[Tree[W]]) -> W:
    raise NotImplementedError

# TODO: should be `int`
reveal_type(first_list([1]))  # revealed: int | tuple[Tree[int]]
# TODO: should be `int`
reveal_type(modern_first_list([1]))  # revealed: int | tuple[Tree[int]]

# TODO: should be `int`
# revealed: tuple[Tree[tuple[tuple[int]] | tuple[int] | int]] | int
reveal_type(first_list([((1,),)]))
# TODO: should be `int`
# revealed: tuple[Tree[tuple[tuple[int]] | tuple[int] | int]] | int
reveal_type(modern_first_list([((1,),)]))
```

### Recursive aliases returned by generic functions

A recursive return type retains the inferred argument after narrowing, indexing, and insertion into
a collection. Both forms of generic function bind their own parameters independently of the alias's
parameters.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import TypeVar

T = TypeVar("T")
Tree = T | tuple["Tree[T]"]

def legacy(value: T) -> Tree[T]:
    raise NotImplementedError

def modern[S](value: S) -> Tree[S]:
    raise NotImplementedError

def take(values: list[Tree[int]]) -> None: ...

for tree in (legacy(1), modern(1)):
    reveal_type(tree)  # revealed: Tree[Literal[1]]
    if isinstance(tree, tuple):
        reveal_type(tree[0])  # revealed: Tree[Literal[1]]

reveal_type([legacy(1)])  # revealed: list[int | tuple[int | tuple[Tree[Literal[1]]]]]
reveal_type([modern(1)])  # revealed: list[int | tuple[int | tuple[Tree[Literal[1]]]]]
take([legacy(1)])
take([modern(1)])
annotated: list[Tree[int]] = [legacy(1), modern(1)]
```

### Growing aliases in generic signatures

Calling a generic function or binding a method's `Self` does not change the type arguments at
successive depths of an unrelated recursive alias. Promoting collection elements preserves the same
progression.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Generic, Self, TypeVar

T = TypeVar("T")
Growing = T | list["Growing[list[T]]"]

def fixed(value: T) -> Growing[int]:
    raise NotImplementedError

def legacy(value: T) -> Growing[T]:
    raise NotImplementedError

def modern[S](value: S) -> Growing[S]:
    raise NotImplementedError

class Container:
    def get(self) -> tuple[Self, Growing[int]]:
        raise NotImplementedError

class Box(Generic[T]):
    def __init__(self, value: Growing[T]) -> None:
        self.value = value

def inspect(container: Container):
    for tree in (fixed(1), container.get()[1]):
        if isinstance(tree, list):
            reveal_type(tree[0])  # revealed: Growing[list[int]]
            reveal_type(tree[0][0])  # revealed: int | Growing[list[list[int]]]

    values = [legacy(1), modern(1)]
    reveal_type(values)  # revealed: list[int | list[Growing[list[int]]]]
    tree = values[0]
    if isinstance(tree, list):
        reveal_type(tree[0])  # revealed: Growing[list[int]]
        reveal_type(tree[0][0])  # revealed: int | Growing[list[list[int]]]
```

### Type parameters used only in recursive references

A type variable used only as an argument to a recursive reference still makes the alias generic.
Variable annotations accept its specialization and check nested values against the recursive type.

```py
from typing import Final, TypeVar

T = TypeVar("T")
NestedDict = dict[str, "NestedDict[T]"]

valid: NestedDict[int] = {"nested": {}}
invalid: NestedDict[int] = {"nested": b"wrong"}  # error: [invalid-assignment]
constant: Final[NestedDict[int]] = {"nested": {}}
quoted: "NestedDict[int]" = {"nested": b"wrong"}  # error: [invalid-assignment]

def inspect(value: NestedDict[int]):
    local: NestedDict[int] = value
    reveal_type(local["nested"])  # revealed: NestedDict[int]
    invalid_local: NestedDict[int] = {"nested": {"leaf": 1}}  # error: [invalid-assignment]

class Holder:
    valid: NestedDict[int] = {"nested": {}}
    invalid: NestedDict[int] = {"nested": 1}  # error: [invalid-assignment]
```

### Forwarding generic recursive aliases

A forwarded alias preserves type arguments even when the recursive definition refers back to the
forwarded name:

```py
from typing import TypeVar

T = TypeVar("T")
Node = tuple[T, "Forwarded[T] | None"]
Forwarded = Node

def inspect(forwarded: Forwarded[int], original: Node[str]):
    reveal_type(forwarded[0])  # revealed: int
    reveal_type(original[0])  # revealed: str
    forwarded_tail = forwarded[1]
    if forwarded_tail is not None:
        reveal_type(forwarded_tail[0])  # revealed: int
    original_tail = original[1]
    if original_tail is not None:
        reveal_type(original_tail[0])  # revealed: str

def valid() -> Forwarded[int]:
    return (1, (2, None))

def invalid() -> Forwarded[int]:
    return (1, ("bad", None))  # error: [invalid-explicit-return]
```

### Generic mutually recursive aliases

Specializing either alias applies the same argument through the other alias before returning to the
first one. An invalid leaf is rejected after crossing both aliases.

```py
from typing import TypeVar

T = TypeVar("T")
Even = T | list["Odd[T]"]
Odd = T | tuple["Even[T]"]

def valid() -> Even[int]:
    return [(1,)]

def invalid_even() -> Even[int]:
    return [("bad",)]  # error: [invalid-explicit-return]

def invalid_odd() -> Odd[int]:
    return ([("bad",)],)  # error: [invalid-explicit-return]
```

### Changing recursive type arguments

Each recursive occurrence can apply a different argument. Here, entering the recursive list also
wraps the parameter in `list`. Narrowing and indexing preserve those applications.

```py
from typing import TypeVar

T = TypeVar("T")
Growing = T | list["Growing[list[T]]"]

def valid() -> Growing[int]:
    return [[1]]

def invalid() -> Growing[int]:
    return [["bad"]]  # error: [invalid-explicit-return]

def inspect(value: Growing[int]):
    if isinstance(value, list):
        reveal_type(value)  # revealed: list[Growing[list[int]]]
        reveal_type(value[0])  # revealed: Growing[list[int]]
        reveal_type(value[0][0])  # revealed: int | Growing[list[list[int]]]
```

### Projection through a recursive alias argument

Projecting a generic member through a recursive alias keeps the recursive result closed:

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Any, Protocol, Type, Union

class Properties[T](Protocol):
    def __getitem__(self, key: str) -> T: ...

ByModuleProperties = Properties[Union["ByModuleProperties", Type[Any]]]

def _(properties: ByModuleProperties):
    reveal_type(properties["name"])  # revealed: ByModuleProperties | type[Any]
```

### Recursive aliases with variadic parameters

```toml
[environment]
python-version = "3.13"
```

A recursive tuple preserves its specialized elements at each level:

```py
from typing import TypeVarTuple

Ts = TypeVarTuple("Ts")
TupleTree = tuple[*Ts, "TupleTree[*Ts] | None"]

def _(tree: TupleTree[int, str]):
    tail = tree[2]
    if tail is not None:
        reveal_type(tail[0])  # revealed: int
        reveal_type(tail[1])  # revealed: str
```

A recursive callable preserves its parameter specification in the callbacks it returns:

```py
from typing import Callable, ParamSpec, TypeVar

P = ParamSpec("P")
T = TypeVar("T")
Callback = Callable[P, "T | Callback[P, T]"]

def _(callback: Callback[[int], str]):
    result = callback(1)
    if not isinstance(result, str):
        # error: [invalid-argument-type] "Expected `int`"
        result("bad")
```

### Imported generic recursive aliases

Both import forms preserve the parameters and recursive structure of an implicit alias.

`tree.py`:

```py
from typing import TypeVar

T = TypeVar("T")
Tree = T | list["Tree[T]"]
```

`main.py`:

```py
from tree import Tree
import tree

def valid() -> Tree[int]:
    return [[1]]

def invalid() -> tree.Tree[int]:
    return [["bad"]]  # error: [invalid-explicit-return]

def inspect(value: Tree[int]):
    if isinstance(value, list):
        reveal_type(value[0])  # revealed: Tree[int]
```

### Parameters and metadata in recursive aliases

String literals in `Literal` and values in `Annotated` metadata do not declare type parameters.
Parameters occurring only in a forward reference still belong to the alias.

```py
from typing import Annotated, Literal, TypeVar

T = TypeVar("T")
U = TypeVar("U")
Tree = Annotated[U, T] | Literal["T"] | tuple["Tree[U]"]

def valid() -> Tree[int]:
    return (("T",),)

def invalid() -> Tree[int]:
    return (("bad",),)  # error: [invalid-explicit-return]
```

### Specialized aliases do not introduce type parameters

A specialized generic alias does not make an enclosing recursive alias generic. Here `Identity`
contributes `int` as a leaf type, so `Tree` takes no type arguments.

```py
from typing import TypeAlias, TypeVar

T = TypeVar("T")
Identity: TypeAlias = T
Tree = list["Identity[int] | Tree"]

def inspect(value: Tree):
    reveal_type(value)  # revealed: Tree
    reveal_type(value[0])  # revealed: int | Tree

def invalid(value: Tree[str]): ...  # error: [not-subscriptable]
```

### Recursive typed-dictionary fields in generic aliases

A recursive field on a non-generic typed dictionary does not make an unrelated enclosing generic
alias recursive:

```py
from typing import TypeVar, TypedDict

T = TypeVar("T")
RecursiveList = list["RecursiveList | None"]

class Payload(TypedDict):
    value: RecursiveList

ListOrPayload = list[T] | Payload

def _(value: ListOrPayload[int]):
    reveal_type(value)  # revealed: list[int] | Payload
```

### Self-referential generic implicit type aliases

```py
from typing import TypeVar

T = TypeVar("T")

NestedDict = dict[str, "NestedDict[T] | T"]
NestedList = list["NestedList[T] | None"]

def _(
    nested_dict_int: NestedDict[int],
    nested_list_str: NestedList[str],
):
    reveal_type(nested_dict_int)  # revealed: NestedDict[int]
    reveal_type(nested_list_str)  # revealed: NestedList[str]
```

### Materialization of self-referential generic implicit type aliases

```py
from typing import TypeVar, Union
from ty_extensions import Bottom, Top, static_assert
from ty_extensions._internal import is_subtype_of

T = TypeVar("T")
K = TypeVar("K")
V = TypeVar("V")

NestedList = list["NestedList[T] | None"]
NestedDict = dict[K, Union[V, "NestedDict[K, V]"]]

static_assert(is_subtype_of(Bottom[NestedList[str]], Top[NestedList[str]]))
static_assert(is_subtype_of(Bottom[NestedDict[str, int]], Top[NestedDict[str, int]]))
```

Materialization preserves aliases whose type arguments and recursive bodies are fully static.

```py
def inspect(top: Top[NestedDict[str, int]], bottom: Bottom[NestedDict[str, int]]):
    reveal_type(top)  # revealed: NestedDict[str, int]
    reveal_type(bottom)  # revealed: NestedDict[str, int]
```

### Mutually recursive aliases with growing specializations

The type arguments grow when these aliases refer back to each other. Inferring a list containing one
of these values preserves the alias without expanding the recursive references indefinitely.

```py
from typing import TypeVar

T = TypeVar("T")
GrowingA = tuple[T, "GrowingB[T] | None"]
GrowingB = tuple[T, "GrowingA[list[T]] | None", "GrowingB[T] | None"]

def f(a: GrowingA[int]):
    reveal_type([a])  # revealed: list[GrowingA[int]]
```

These aliases contain no dynamic types when specialized with `int`, so both materializations are
equivalent to the original type.

```py
from ty_extensions import Bottom, Top, static_assert
from ty_extensions._internal import is_equivalent_to

static_assert(is_equivalent_to(GrowingA[int], Top[GrowingA[int]]))
static_assert(is_equivalent_to(GrowingA[int], Bottom[GrowingA[int]]))
```

### Materialized recursive aliases in collections

Literal promotion preserves a recursive alias's materialization, including when its type arguments
change at each level. In particular, inserting a top-materialized value into a list must not restore
`Any` as an unconstrained leaf type.

```py
from typing import Any, TypeVar
from ty_extensions import Bottom, Top

T = TypeVar("T")
Tree = T | tuple["Tree[T]"]
Growing = T | list["Growing[list[T]]"]

def inspect(
    top: Top[Tree[Any]],
    bottom: Bottom[Tree[Any]],
    top_growing: Top[Growing[Any]],
    bottom_growing: Bottom[Growing[Any]],
):
    reveal_type([top])  # revealed: list[Top[Tree[Any]]]
    reveal_type([bottom])  # revealed: list[Bottom[Tree[Any]]]
    reveal_type([top_growing])  # revealed: list[Top[Growing[Any]]]
    reveal_type([bottom_growing])  # revealed: list[Bottom[Growing[Any]]]
```

### Recursive aliases and their complements

```py
from ty_extensions import Not

A = list["A | Not[A]"]

def f(x: A):
    reveal_type(x[0])  # revealed: object
```

### Implicit aliases forwarding to each other across modules

Using the local alias in an annotation diagnoses the circular definition in that module.

`left.py`:

```py
from right import B

A = B  # error: [cyclic-type-alias-definition]
x: A
```

`right.py`:

```py
from left import A

B = A
```
