# `function-call-in-dataclass-field-default` (`RUF009`)

```toml
target-version = "py315"
lint.select = ["RUF009"]
```

## Dataclass defaults

A call used as a dataclass field default is reported. `ClassVar` declarations are not fields.

```py
import datetime
import re
import typing
from dataclasses import dataclass, field
from fractions import Fraction
from pathlib import Path
from typing import ClassVar, NamedTuple


def default_function() -> list[int]:
    return []


class ImmutableType(NamedTuple):
    something: int = 8


@dataclass()
class A:
    # snapshot: function-call-in-dataclass-field-default
    hidden_mutable_default: list[int] = default_function()
    class_variable: typing.ClassVar[list[int]] = default_function()
    another_class_var: ClassVar[list[int]] = default_function()
```

```snapshot
error[RUF009]: Do not perform function call `default_function` in dataclass defaults
  --> src/mdtest_snippet.py:21:41
   |
21 |     hidden_mutable_default: list[int] = default_function()
   |                                         ^^^^^^^^^^^^^^^^^^
```

Recognized immutable constructors and functions are accepted.

```py
@dataclass()
class AcceptedDefaults:
    fine_path: Path = Path()
    fine_date: datetime.date = datetime.date(2042, 1, 1)
    fine_timedelta: datetime.timedelta = datetime.timedelta(hours=7)
    fine_tuple: tuple[int] = tuple([1])
    fine_regex: re.Pattern = re.compile(r".*")
    fine_float: float = float("-inf")
    fine_int: int = int(12)
    fine_complex: complex = complex(1, 2)
    fine_str: str = str("foo")
    fine_bool: bool = bool("foo")
    fine_fraction: Fraction = Fraction(1, 2)
```

Calling another dataclass or an unrecognized constructor in a field default is reported; a
precomputed value or `default_factory` is accepted.

```py
DEFAULT_IMMUTABLETYPE_FOR_ALL_DATACLASSES = ImmutableType(40)
DEFAULT_A_FOR_ALL_DATACLASSES = A([1, 2, 3])


@dataclass
class B:
    # error: 41 [function-call-in-dataclass-field-default] "Do not perform function call `default_function` in dataclass defaults"
    hidden_mutable_default: list[int] = default_function()
    # snapshot: function-call-in-dataclass-field-default
    another_dataclass: A = A()
    # snapshot: function-call-in-dataclass-field-default
    not_optimal: ImmutableType = ImmutableType(20)
    good_variant: ImmutableType = DEFAULT_IMMUTABLETYPE_FOR_ALL_DATACLASSES
    okay_variant: A = DEFAULT_A_FOR_ALL_DATACLASSES

    fine_dataclass_function: list[int] = field(default_factory=list)
```

```snapshot
error[RUF009]: Do not perform function call `A` in dataclass defaults
  --> src/mdtest_snippet.py:46:28
   |
46 |     another_dataclass: A = A()
   |                            ^^^

error[RUF009]: Do not perform function call `ImmutableType` in dataclass defaults
  --> src/mdtest_snippet.py:48:34
   |
48 |     not_optimal: ImmutableType = ImmutableType(20)
   |                                  ^^^^^^^^^^^^^^^^^
```

A descriptor used as a field default is accepted.

```py
class IntConversionDescriptor:
    def __init__(self, *, default):
        self._default = default

    def __set_name__(self, owner, name):
        self._name = "_" + name

    def __get__(self, obj, type):
        if obj is None:
            return self._default

        return getattr(obj, self._name, self._default)

    def __set__(self, obj, value):
        setattr(obj, self._name, int(value))


@dataclass
class InventoryItem:
    quantity_on_hand: IntConversionDescriptor = IntConversionDescriptor(default=100)
```

Calls to mutable or malformed `NewType` definitions are reported, while immutable `NewType`
defaults are accepted ([#6447](https://github.com/astral-sh/ruff/issues/6447)).

```py
from typing import NewType

ListOfStrings = NewType("ListOfStrs", list[str])
StringsToInts = NewType("IntsToStrings", dict[str, int])

SpecialString = NewType(name="SpecialString", tp=str)
NegativeInteger = NewType("NegInt", tp=int)

Invalid1 = NewType(*Foo)
Invalid2 = NewType("Invalid2", name=Foo)
Invalid3 = NewType("Invalid3", name=Foo, lorem="ipsum")


@dataclass
class DataclassWithNewTypeFields:
    # snapshot: function-call-in-dataclass-field-default
    a: ListOfStrings = ListOfStrings([])
    # snapshot: function-call-in-dataclass-field-default
    b: StringsToInts = StringsToInts()
    # snapshot: function-call-in-dataclass-field-default
    c: Invalid1 = Invalid1()
    # snapshot: function-call-in-dataclass-field-default
    d: Invalid2 = Invalid2()
    # snapshot: function-call-in-dataclass-field-default
    e: Invalid3 = Invalid3()

    e: SpecialString = SpecialString("Lorem ipsum")
    f: NegativeInteger = NegativeInteger(-110)
```

```snapshot
error[RUF009]: Do not perform function call `ListOfStrings` in dataclass defaults
  --> src/mdtest_snippet.py:89:24
   |
89 |     a: ListOfStrings = ListOfStrings([])
   |                        ^^^^^^^^^^^^^^^^^

error[RUF009]: Do not perform function call `StringsToInts` in dataclass defaults
  --> src/mdtest_snippet.py:91:24
   |
91 |     b: StringsToInts = StringsToInts()
   |                        ^^^^^^^^^^^^^^^

error[RUF009]: Do not perform function call `Invalid1` in dataclass defaults
  --> src/mdtest_snippet.py:93:19
   |
93 |     c: Invalid1 = Invalid1()
   |                   ^^^^^^^^^^

error[RUF009]: Do not perform function call `Invalid2` in dataclass defaults
  --> src/mdtest_snippet.py:95:19
   |
95 |     d: Invalid2 = Invalid2()
   |                   ^^^^^^^^^^

error[RUF009]: Do not perform function call `Invalid3` in dataclass defaults
  --> src/mdtest_snippet.py:97:19
   |
97 |     e: Invalid3 = Invalid3()
   |                   ^^^^^^^^^^
```

An immutable annotation exempts its corresponding default call
([#15772](https://github.com/astral-sh/ruff/issues/15772)).

```py
def f() -> int:
    return 0


@dataclass
class ShouldMatchB008RuleOfImmutableTypeAnnotationIgnored:
    # error: 35 [function-call-in-dataclass-field-default] "Do not perform function call `default_function` in dataclass defaults"
    this_is_not_fine: list[int] = default_function()
    this_is_fine: int = f()
```

Frozen dataclass instances, including a nested frozen class, are accepted as defaults
([#17424](https://github.com/astral-sh/ruff/issues/17424),
[#20266](https://github.com/astral-sh/ruff/issues/20266)).

```py
@dataclass(frozen=True)
class C:
    foo: int = 1


@dataclass
class D:
    c: C = C()


@dataclass
class E:
    c: C = C()


@dataclass(frozen=True)
class C:
    @dataclass(frozen=True)
    class D:
        foo: int = 1

    d: D = D()  # OK
```

## Attrs defaults

For `attr.s` without automatic attributes, annotated values that are not explicit fields are
treated as class variables. The recognized immutable calls are accepted.

```py
import datetime
import re
import typing
from collections import OrderedDict
from fractions import Fraction
from pathlib import Path
from typing import ClassVar, NamedTuple

import attr
from attrs import Factory, define, field, frozen


def default_function() -> list[int]:
    return []


class ImmutableType(NamedTuple):
    something: int = 8


@attr.s
class A:
    hidden_mutable_default: list[int] = default_function()
    class_variable: typing.ClassVar[list[int]] = default_function()
    another_class_var: ClassVar[list[int]] = default_function()

    fine_path: Path = Path()
    fine_date: datetime.date = datetime.date(2042, 1, 1)
    fine_timedelta: datetime.timedelta = datetime.timedelta(hours=7)
    fine_tuple: tuple[int] = tuple([1])
    fine_regex: re.Pattern = re.compile(r".*")
    fine_float: float = float("-inf")
    fine_int: int = int(12)
    fine_complex: complex = complex(1, 2)
    fine_str: str = str("foo")
    fine_bool: bool = bool("foo")
    fine_fraction: Fraction = Fraction(1, 2)
```

With `attrs.define`, ordinary annotated attributes are fields. Default calls are reported, while
precomputed values and field factories are accepted.

```py
DEFAULT_IMMUTABLETYPE_FOR_ALL_DATACLASSES = ImmutableType(40)
DEFAULT_A_FOR_ALL_DATACLASSES = A([1, 2, 3])


@define
class B:
    # error: 41 [function-call-in-dataclass-field-default] "Do not perform function call `default_function` in dataclass defaults"
    hidden_mutable_default: list[int] = default_function()
    # error: 28 [function-call-in-dataclass-field-default] "Do not perform function call `A` in dataclass defaults"
    another_dataclass: A = A()
    # error: 34 [function-call-in-dataclass-field-default] "Do not perform function call `ImmutableType` in dataclass defaults"
    not_optimal: ImmutableType = ImmutableType(20)
    good_variant: ImmutableType = DEFAULT_IMMUTABLETYPE_FOR_ALL_DATACLASSES
    okay_variant: A = DEFAULT_A_FOR_ALL_DATACLASSES

    fine_dataclass_function: list[int] = field(default_factory=list)
    attrs_factory: dict[str, str] = Factory(OrderedDict)
```

A descriptor remains valid on a frozen attrs class.

```py
class IntConversionDescriptor:
    def __init__(self, *, default):
        self._default = default

    def __set_name__(self, owner, name):
        self._name = "_" + name

    def __get__(self, obj, type):
        if obj is None:
            return self._default

        return getattr(obj, self._name, self._default)

    def __set__(self, obj, value):
        setattr(obj, self._name, int(value))


@frozen
class InventoryItem:
    quantity_on_hand: IntConversionDescriptor = IntConversionDescriptor(default=100)
```

Instances of frozen attrs classes can be used as defaults
([#17424](https://github.com/astral-sh/ruff/issues/17424)).

```py
@frozen
class C:
    foo: int = 1


@attr.frozen
class D:
    foo: int = 1


@define
class E:
    c: C = C()
    d: D = D()
```

Instances of mutable attrs classes are reported under the different attrs decorators.

```py
@attr.s
class F:
    foo: int = 1


@attr.mutable
class G:
    foo: int = 1


@attr.attrs
class H:
    # snapshot: function-call-in-dataclass-field-default
    f: F = F()
    # snapshot: function-call-in-dataclass-field-default
    g: G = G()


@attr.define
class I:
    # error: 12 [function-call-in-dataclass-field-default] "Do not perform function call `F` in dataclass defaults"
    f: F = F()
    # error: 12 [function-call-in-dataclass-field-default] "Do not perform function call `G` in dataclass defaults"
    g: G = G()


@attr.frozen
class J:
    # error: 12 [function-call-in-dataclass-field-default] "Do not perform function call `F` in dataclass defaults"
    f: F = F()
    # error: 12 [function-call-in-dataclass-field-default] "Do not perform function call `G` in dataclass defaults"
    g: G = G()


@attr.mutable
class K:
    # error: 12 [function-call-in-dataclass-field-default] "Do not perform function call `F` in dataclass defaults"
    f: F = F()
    # error: 12 [function-call-in-dataclass-field-default] "Do not perform function call `G` in dataclass defaults"
    g: G = G()
```

```snapshot
error[RUF009]: Do not perform function call `F` in dataclass defaults
   --> src/mdtest_snippet.py:102:12
    |
102 |     f: F = F()
    |            ^^^

error[RUF009]: Do not perform function call `G` in dataclass defaults
   --> src/mdtest_snippet.py:104:12
    |
104 |     g: G = G()
    |            ^^^
```

The attrs field and factory helpers are accepted. The `attr.attributes` decorator still identifies
a field default ([#19014](https://github.com/astral-sh/ruff/issues/19014)).

```py
@attr.define
class TestAttrField:
    attr_field_factory: list[int] = attr.field(factory=list)
    attr_field_default: list[int] = attr.field(default=attr.Factory(list))
    attr_factory: list[int] = attr.Factory(list)
    attr_ib: list[int] = attr.ib(factory=list)
    attr_attr: list[int] = attr.attr(factory=list)
    attr_attrib: list[int] = attr.attrib(factory=list)


@attr.attributes
class TestAttrAttributes:
    # snapshot: function-call-in-dataclass-field-default
    x: list[int] = list()  # RUF009
```

```snapshot
error[RUF009]: Do not perform function call `list` in dataclass defaults
   --> src/mdtest_snippet.py:142:20
    |
142 |     x: list[int] = list()  # RUF009
    |                    ^^^^^^
```

## Attrs automatic attributes

These combinations of automatic-attribute settings, explicit fields, immutable calls, and
unannotated values are accepted.

```py
import attr
from attrs import define, field, frozen, mutable


foo = int


@define  # auto_attribs = None => True
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()
```

`define` also accepts its called and explicitly inferred forms.

```py
@define()  # auto_attribs = None => True
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()


@define(auto_attribs=None)  # auto_attribs = None => True
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()
```

The corresponding `frozen` forms are accepted.

```py
@frozen  # auto_attribs = None => True
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()


@frozen()  # auto_attribs = None => True
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()


@frozen(auto_attribs=None)  # auto_attribs = None => True
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()
```

The corresponding `mutable` forms are accepted.

```py
@mutable  # auto_attribs = None => True
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()


@mutable()  # auto_attribs = None => True
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()


@mutable(auto_attribs=None)  # auto_attribs = None => True
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()
```

The `attr.s` controls exercise its default, inferred, explicit, and unrecognized `auto_attribs`
values.

```py
@attr.s  # auto_attribs = False
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()


@attr.s()  # auto_attribs = False
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()


@attr.s(auto_attribs=None)  # auto_attribs = None => True
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()


@attr.s(auto_attribs=False)  # auto_attribs = False
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()


@attr.s(auto_attribs=True)  # auto_attribs = True
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()


@attr.s(auto_attribs=[1, 2, 3])  # auto_attribs = False
class C:
    a: str = 0
    b = field()
    c: int = foo()
    d = list()
```

## Deferred ClassVar import

A `ClassVar` imported only under `TYPE_CHECKING` is resolved for the annotation.

```py
from dataclasses import dataclass
from typing import TYPE_CHECKING


def default_function() -> list[int]:
    return []
```

The ordinary field call and the unresolved qualified `typing.ClassVar` form are reported; the
deferred directly imported `ClassVar` is accepted.

```py
@dataclass()
class A:
    # error: 41 [function-call-in-dataclass-field-default] "Do not perform function call `default_function` in dataclass defaults"
    hidden_mutable_default: list[int] = default_function()
    # error: 50 [function-call-in-dataclass-field-default] "Do not perform function call `default_function` in dataclass defaults"
    class_variable: typing.ClassVar[list[int]] = default_function()
    another_class_var: ClassVar[list[int]] = default_function()


if TYPE_CHECKING:
    from typing import ClassVar
```

## Stringized annotations

Stringized `ClassVar` and immutable annotations are recognized in the same way as ordinary
annotations ([#12288](https://github.com/astral-sh/ruff/issues/12288)).

```py
from dataclasses import dataclass
from typing import ClassVar, Sequence


def make_list() -> list[int]:
    return []


@dataclass
class Stringized:
    class_variable: "ClassVar[list[int]]" = make_list()
    class_variable_without_subscript: "ClassVar" = make_list()
    immutable_annotation: "Sequence[int]" = make_list()
    # error: 36 [function-call-in-dataclass-field-default] "Do not perform function call `make_list` in dataclass defaults"
    mutable_default: "list[int]" = make_list()
    # error: 41 [function-call-in-dataclass-field-default] "Do not perform function call `make_list` in dataclass defaults"
    invalid_annotation: "not valid [" = make_list()
```
