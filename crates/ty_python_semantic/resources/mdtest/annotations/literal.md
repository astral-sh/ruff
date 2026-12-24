# Literal

<https://typing.python.org/en/latest/spec/literal.html#literals>

## Parameterization

```py
from typing import Literal
from enum import Enum

mode: Literal["w", "r"]
a1: Literal[26]
a2: Literal[0x1A]
a3: Literal[-4]
a4: Literal["hello world"]
a5: Literal[b"hello world"]
a6: Literal[True]
a7: Literal[None]
a8: Literal[Literal[1]]

class Color(Enum):
    RED = 0
    GREEN = 1
    BLUE = 2

b1: Literal[Color.RED]

MissingT = Enum("MissingT", {"MISSING": "MISSING"})
b2: Literal[MissingT.MISSING]

def f():
    reveal_type(mode)  # revealed: Literal["w", "r"]
    reveal_type(a1)  # revealed: Literal[26]
    reveal_type(a2)  # revealed: Literal[26]
    reveal_type(a3)  # revealed: Literal[-4]
    reveal_type(a4)  # revealed: Literal["hello world"]
    reveal_type(a5)  # revealed: Literal[b"hello world"]
    reveal_type(a6)  # revealed: Literal[True]
    reveal_type(a7)  # revealed: None
    reveal_type(a8)  # revealed: Literal[1]
    reveal_type(b1)  # revealed: Literal[Color.RED]
    reveal_type(b2)  # revealed: MissingT

# error: [invalid-type-form]
invalid1: Literal[3 + 4]
# error: [invalid-type-form]
invalid2: Literal[4 + 3j]
# error: [invalid-type-form]
invalid3: Literal[(3, 4)]
# error: [invalid-type-form]
invalid4: Literal[-3.14]
# error: [invalid-type-form]
invalid5: Literal[-3j]

hello = "hello"
invalid4: Literal[
    1 + 2,  # error: [invalid-type-form]
    "foo",
    hello,  # error: [invalid-type-form]
    (1, 2, 3),  # error: [invalid-type-form]
]

class NotAnEnum:
    x: int = 1

# error: [invalid-type-form]
invalid5: Literal[NotAnEnum.x]

a_list: list[int] = [1, 2, 3]
# error: [invalid-type-form]
invalid6: Literal[a_list[0]]
```

## Large integers

Even for integers larger than 64 bits, a function parameter annotated with `Literal[...]` accepts
only the specified value, up to 4,300 decimal digits. ty stores large integer literals as decimal
strings so it can recognize equivalent spellings across bases.

Converting integers from other bases to decimal can take quadratic time in the number of digits. To
bound that cost, ty infers `int` for both integer expressions and `Literal[...]` annotations above
the limit. Silently widening an explicit annotation to `int` can hide type errors because ty then
accepts any integer in place of the one specified. However, we don't expect this to matter in
practice because integers this large are exceedingly unlikely to appear in `Literal[...]`
annotations.

```py
from typing import Literal

def f(x: Literal[18446744073709551616]) -> None: ...

f(0x_1_0000_0000_0000_0000)  # ok
f(18446744073709551617)  # error: [invalid-argument-type]
f(0)  # error: [invalid-argument-type]
```

An integer written in both decimal and hexadecimal appears only once in a union. An equality check
can narrow the union to that value.

```py
def g(x: Literal[-340282366920938463463374607431768211456, 0, -0x100000000000000000000000000000000]):
    reveal_type(x)  # revealed: Literal[-340282366920938463463374607431768211456, 0]
    if x == -340282366920938463463374607431768211456:
        reveal_type(x)  # revealed: Literal[-340282366920938463463374607431768211456]
```

In diagnostics, ty normally abbreviates integers longer than 40 decimal digits, showing the first
and last eight digits and the total digit count. `reveal_type` shows the full value.

```py
def h(x: Literal[99999999999999999999999999999999999999999999999999999999999999]):
    reveal_type(x)  # revealed: Literal[99999999999999999999999999999999999999999999999999999999999999]

# error: [invalid-argument-type] "Expected `Literal[99999999…99999999 (62 digits)]`, found `Literal[-1111111111111111111111111111111111111111]`"
h(-1111111111111111111111111111111111111111)
```

`reveal_type` also shows the full value when passed the annotation itself.

```py
First = Literal[10000000000000000000100000000000000000001]
reveal_type(First)  # revealed: <special-form 'Literal[10000000000000000000100000000000000000001]'>
```

The integers in `First` and `Second` differ only in the omitted digits, so ty displays both in full.

```py
Second = Literal[10000000000000000000200000000000000000001]

def incompatible(value: First):
    other: Second = value  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Object of type `Literal[10000000000000000000100000000000000000001]` is not assignable to `Literal[10000000000000000000200000000000000000001]`
  --> src/mdtest_snippet.py:22:21
   |
22 |     other: Second = value  # snapshot: invalid-assignment
   |            ------   ^^^^^ Incompatible value of type `Literal[10000000000000000000100000000000000000001]`
   |            |
   |            Declared type
```

## Parameterizing with a type alias

`typing.Literal` can also be parameterized with a type alias for any literal type or union of
literal types.

### PEP 695 type alias

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Literal
from enum import Enum

import mod

class E(Enum):
    A = 1
    B = 2

type SingleInt = Literal[1]
type SingleStr = Literal["foo"]
type SingleBytes = Literal[b"bar"]
type SingleBool = Literal[True]
type SingleNone = Literal[None]
type SingleEnum = Literal[E.A]
type UnionLiterals = Literal[1, "foo", b"bar", True, None, E.A]
# We support this because it is an equivalent type to the following union of literals, but maybe
# we should not, because it doesn't use `Literal` form? Other type checkers do not.
type AnEnum1 = E
type AnEnum2 = Literal[E.A, E.B]
# Similarly, we support this because it is equivalent to `Literal[True, False]`.
type Bool1 = bool
type Bool2 = Literal[True, False]

def _(
    single_int: Literal[SingleInt],
    single_str: Literal[SingleStr],
    single_bytes: Literal[SingleBytes],
    single_bool: Literal[SingleBool],
    single_none: Literal[SingleNone],
    single_enum: Literal[SingleEnum],
    union_literals: Literal[UnionLiterals],
    an_enum1: Literal[AnEnum1],
    an_enum2: Literal[AnEnum2],
    bool1: Literal[Bool1],
    bool2: Literal[Bool2],
    multiple: Literal[SingleInt, SingleStr, SingleEnum],
    single_int_other_module: Literal[mod.SingleInt],
):
    reveal_type(single_int)  # revealed: Literal[1]
    reveal_type(single_str)  # revealed: Literal["foo"]
    reveal_type(single_bytes)  # revealed: Literal[b"bar"]
    reveal_type(single_bool)  # revealed: Literal[True]
    reveal_type(single_none)  # revealed: None
    reveal_type(single_enum)  # revealed: Literal[E.A]
    reveal_type(union_literals)  # revealed: Literal[1, "foo", b"bar", True, E.A] | None
    reveal_type(an_enum1)  # revealed: E
    reveal_type(an_enum2)  # revealed: E
    reveal_type(bool1)  # revealed: bool
    reveal_type(bool2)  # revealed: bool
    reveal_type(multiple)  # revealed: Literal[1, "foo", E.A]
    reveal_type(single_int_other_module)  # revealed: Literal[2]
```

`mod.py`:

```py
from typing import Literal

type SingleInt = Literal[2]
```

### PEP 613 type alias

```py
from typing import Literal, TypeAlias
from enum import Enum

class E(Enum):
    A = 1
    B = 2

SingleInt: TypeAlias = Literal[1]
SingleStr: TypeAlias = Literal["foo"]
SingleBytes: TypeAlias = Literal[b"bar"]
SingleBool: TypeAlias = Literal[True]
SingleNone: TypeAlias = Literal[None]
SingleEnum: TypeAlias = Literal[E.A]
UnionLiterals: TypeAlias = Literal[1, "foo", b"bar", True, None, E.A]
AnEnum1: TypeAlias = E
AnEnum2: TypeAlias = Literal[E.A, E.B]
Bool1: TypeAlias = bool
Bool2: TypeAlias = Literal[True, False]

def _(
    single_int: Literal[SingleInt],
    single_str: Literal[SingleStr],
    single_bytes: Literal[SingleBytes],
    single_bool: Literal[SingleBool],
    single_none: Literal[SingleNone],
    single_enum: Literal[SingleEnum],
    union_literals: Literal[UnionLiterals],
    # Could also not error
    an_enum1: Literal[AnEnum1],  # error: [invalid-type-form]
    an_enum2: Literal[AnEnum2],
    # Could also not error
    bool1: Literal[Bool1],  # error: [invalid-type-form]
    bool2: Literal[Bool2],
    multiple: Literal[SingleInt, SingleStr, SingleEnum],
):
    reveal_type(single_int)  # revealed: Literal[1]
    reveal_type(single_str)  # revealed: Literal["foo"]
    reveal_type(single_bytes)  # revealed: Literal[b"bar"]
    reveal_type(single_bool)  # revealed: Literal[True]
    reveal_type(single_none)  # revealed: None
    reveal_type(single_enum)  # revealed: Literal[E.A]
    reveal_type(union_literals)  # revealed: Literal[1, "foo", b"bar", True, E.A] | None
    # Could also be `E`
    reveal_type(an_enum1)  # revealed: Unknown
    reveal_type(an_enum2)  # revealed: E
    # Could also be `bool`
    reveal_type(bool1)  # revealed: Unknown
    reveal_type(bool2)  # revealed: bool
    reveal_type(multiple)  # revealed: Literal[1, "foo", E.A]
```

### Implicit type alias

```py
from typing import Literal
from enum import Enum

class E(Enum):
    A = 1
    B = 2

SingleInt = Literal[1]
SingleStr = Literal["foo"]
SingleBytes = Literal[b"bar"]
SingleBool = Literal[True]
SingleNone = Literal[None]
SingleEnum = Literal[E.A]
UnionLiterals = Literal[1, "foo", b"bar", True, None, E.A]
# For implicit type aliases, we may not want to support this. It's simpler not to, and no other
# type checker does.
AnEnum1 = E
AnEnum2 = Literal[E.A, E.B]
# For implicit type aliases, we may not want to support this.
Bool1 = bool
Bool2 = Literal[True, False]

def _(
    single_int: Literal[SingleInt],
    single_str: Literal[SingleStr],
    single_bytes: Literal[SingleBytes],
    single_bool: Literal[SingleBool],
    single_none: Literal[SingleNone],
    single_enum: Literal[SingleEnum],
    union_literals: Literal[UnionLiterals],
    an_enum1: Literal[AnEnum1],  # error: [invalid-type-form]
    an_enum2: Literal[AnEnum2],
    bool1: Literal[Bool1],  # error: [invalid-type-form]
    bool2: Literal[Bool2],
    multiple: Literal[SingleInt, SingleStr, SingleEnum],
):
    reveal_type(single_int)  # revealed: Literal[1]
    reveal_type(single_str)  # revealed: Literal["foo"]
    reveal_type(single_bytes)  # revealed: Literal[b"bar"]
    reveal_type(single_bool)  # revealed: Literal[True]
    reveal_type(single_none)  # revealed: None
    reveal_type(single_enum)  # revealed: Literal[E.A]
    reveal_type(union_literals)  # revealed: Literal[1, "foo", b"bar", True, E.A] | None
    reveal_type(an_enum1)  # revealed: Unknown
    reveal_type(an_enum2)  # revealed: E
    reveal_type(bool1)  # revealed: Unknown
    reveal_type(bool2)  # revealed: bool
    reveal_type(multiple)  # revealed: Literal[1, "foo", E.A]
```

## Shortening unions of literals

When a Literal is parameterized with more than one value, it’s treated as exactly to equivalent to
the union of those types.

```py
from typing import Literal

def x(
    a1: Literal[Literal[Literal[1, 2, 3], "foo"], 5, None],
    a2: Literal["w"] | Literal["r"],
    a3: Literal[Literal["w"], Literal["r"], Literal[Literal["w+"]]],
    a4: Literal[True] | Literal[1, 2] | Literal["foo"],
):
    reveal_type(a1)  # revealed: Literal[1, 2, 3, 5, "foo"] | None
    reveal_type(a2)  # revealed: Literal["w", "r"]
    reveal_type(a3)  # revealed: Literal["w", "r", "w+"]
    reveal_type(a4)  # revealed: Literal[True, 1, 2, "foo"]
```

## Display of heterogeneous unions of literals

```py
from typing import Literal, Union

def foo(x: int) -> int:
    return x + 1

def bar(s: str) -> str:
    return s

class A: ...
class B: ...

def union_example(
    x: Union[
        # unknown type
        # error: [unresolved-reference]
        y,
        Literal[-1],
        Literal["A"],
        Literal[b"A"],
        Literal[b"\x00"],
        Literal[b"\x07"],
        Literal[0],
        Literal[1],
        Literal["B"],
        Literal["foo"],
        Literal["bar"],
        Literal["B"],
        Literal[True],
        None,
    ],
):
    reveal_type(x)  # revealed: Unknown | Literal[-1, 0, 1, "A", "B", "foo", "bar", b"A", b"\x00", b"\x07", True] | None
```

## Detecting Literal outside typing and typing_extensions

Only Literal that is defined in typing and typing_extension modules is detected as the special
Literal.

`other.pyi`:

```pyi
from typing import _SpecialForm

Literal: _SpecialForm
```

```py
from other import Literal

# TODO: can we add a subdiagnostic here saying something like:
#
#     `other.Literal` and `typing.Literal` have similar names, but are different symbols and don't have the same semantics
#
# ?
#
# error: [invalid-type-form] "Invalid subscript of object of type `_SpecialForm` in a type expression"
a1: Literal[26]

def f():
    reveal_type(a1)  # revealed: Unknown
```

## Detecting typing_extensions.Literal

```py
from typing_extensions import Literal

a1: Literal[26]

def f():
    reveal_type(a1)  # revealed: Literal[26]
```

## Invalid

```py
from typing import Literal

# error: [invalid-type-form] "`typing.Literal` requires at least one argument when used in a parameter annotation"
def _(x: Literal):
    reveal_type(x)  # revealed: Unknown
```

## Invalid expressions in string annotations

Invalid `Literal` arguments in string annotations are checked without looking up assignment
expressions that are absent from the semantic index. Missing names retain their diagnostics.

`runtime.py`:

```py
from typing import Literal

# error: [invalid-type-form]
# error: [unresolved-reference] "Name `missing` used when not defined"
a: "Literal[int[(name := missing)]]"
b: "Literal[(name := int)[0]]"  # error: [invalid-type-form]
c: "Literal[(name := 0).real]"  # error: [invalid-type-form]

# error: [invalid-type-form]
# error: [unresolved-reference] "Name `missing_nested` used when not defined"
value: "Literal[int[missing_nested]]"

# error: [invalid-type-form]
# error: [unresolved-reference] "Name `missing_call` used when not defined"
call: "Literal[int[missing_call()]]"

# error: [invalid-type-form]
# error: [unresolved-reference] "Name `missing_left` used when not defined"
# error: [unresolved-reference] "Name `missing_right` used when not defined"
arguments: "Literal[int[(missing_left, missing_right)]]"

def valid(value: "Literal[Literal[1], None]"):
    reveal_type(value)  # revealed: Literal[1] | None
```

The same error recovery applies in stub files.

`stub.pyi`:

```pyi
from typing import Literal

# error: [invalid-type-form]
# error: [unresolved-reference] "Name `missing` used when not defined"
a: "Literal[int[(name := missing)]]"

# error: [invalid-type-form]
# error: [unresolved-reference] "Name `missing_nested` used when not defined"
b: "Literal[int[missing_nested]]"
```

## Invalid expressions in evaluated annotations

When an annotation is evaluated, errors in its invalid arguments are still reported.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import Literal

# error: [invalid-type-form]
# error: [unresolved-reference] "Name `missing` used when not defined"
value: Literal[int[(name := missing)]]
```
