# Exhaustiveness checking

```toml
[environment]
python-version = "3.11"
```

## Checks on literals

```py
from typing import Literal, assert_never

def if_else_exhaustive(x: Literal[0, 1, "a"]):
    if x == 0:
        pass
    elif x == 1:
        pass
    elif x == "a":
        pass
    else:
        no_diagnostic_here

        assert_never(x)

def if_else_exhaustive_no_assertion(x: Literal[0, 1, "a"]) -> int:
    if x == 0:
        return 0
    elif x == 1:
        return 1
    elif x == "a":
        return 2

def if_else_non_exhaustive(x: Literal[0, 1, "a"]):
    if x == 0:
        pass
    elif x == "a":
        pass
    else:
        this_should_be_an_error  # error: [unresolved-reference]

        # this diagnostic is correct: the inferred type of `x` is `Literal[1]`
        assert_never(x)  # error: [type-assertion-failure]

def match_exhaustive(x: Literal[0, 1, "a"]):
    match x:
        case 0:
            pass
        case 1:
            pass
        case "a":
            pass
        case _:
            no_diagnostic_here

            assert_never(x)

def match_exhaustive_no_assertion(x: Literal[0, 1, "a"]) -> int:
    match x:
        case 0:
            return 0
        case 1:
            return 1
        case "a":
            return 2

def match_non_exhaustive(x: Literal[0, 1, "a"]):
    match x:
        case 0:
            pass
        case "a":
            pass
        case _:
            this_should_be_an_error  # error: [unresolved-reference]

            # this diagnostic is correct: the inferred type of `x` is `Literal[1]`
            assert_never(x)  # error: [type-assertion-failure]

# This is based on real-world code:
# https://github.com/scipy/scipy/blob/99c0ef6af161a4d8157cae5276a20c30b7677c6f/scipy/linalg/tests/test_lapack.py#L147-L171
def exhaustiveness_using_containment_checks():
    for norm_str in "Mm1OoIiFfEe":
        if norm_str in "FfEe":
            return
        else:
            if norm_str in "Mm":
                return
            elif norm_str in "1Oo":
                return
            elif norm_str in "Ii":
                return

        assert_never(norm_str)
```

## Checks on fixed-length tuples

Finite tuple elements are expanded into their Cartesian product when checking whether a `match`
statement is exhaustive. The expansion is used only for reachability; it does not affect the
inferred type of the subject or pattern captures.

```py
def constructed_bool_tuple(b_1: bool, b_2: bool) -> int:
    match (b_1, b_2):
        case (True, True):
            return 0
        case (False, _):
            return 1
        case (_, False):
            return 2

def direct_bool_tuple(pair: tuple[bool, bool]) -> int:
    match pair:
        case (True, True):
            return 0
        case (False, _):
            return 1
        case (_, False):
            return 2

def non_exhaustive_bool_tuple(pair: tuple[bool, bool]) -> int:  # error: [invalid-implicit-return]
    match pair:
        case (True, True):
            return 0
        case (False, _):
            return 1

def guarded_bool_tuple(pair: tuple[bool, bool], flag: bool) -> int:  # error: [invalid-implicit-return]
    match pair:
        case (True, True) if flag:
            return 0
        case (False, _):
            return 1
        case (_, False):
            return 2
```

Although this tuple has 128 possible value combinations, the patterns only constrain the first two
positions. Tuple-pattern fallthrough only expands positions that can fail, so it can prove the match
exhaustive without enumerating the remaining elements.

```py
def tuple_expands_only_constrained_positions(
    value: tuple[bool, bool, bool, bool, bool, bool, bool],
) -> int:
    match value:
        case (True, True, _, _, _, _, _):
            return 0
        case (False, _, _, _, _, _, _):
            return 1
        case (_, False, _, _, _, _, _):
            return 2
```

Tuple length alone does not prevent exhaustive sequence-pattern checking. The patterns below
constrain only the first element, and together they cover every possible value of the tuple.

```py
# fmt: off
LongBoolTuple = tuple[
    bool, bool, bool, bool, bool, bool, bool, bool, bool, bool,
    bool, bool, bool, bool, bool, bool, bool, bool, bool, bool,
    bool, bool, bool, bool, bool, bool, bool, bool, bool, bool,
    bool, bool, bool, bool, bool, bool, bool, bool, bool, bool,
    bool, bool, bool, bool, bool, bool, bool, bool, bool, bool,
    bool, bool, bool, bool, bool, bool, bool, bool, bool, bool,
    bool, bool, bool, bool, bool,
]

def long_tuple_with_one_constrained_position(value: LongBoolTuple) -> int:
    match value:
        case (
            True, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _,
            _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _,
            _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _,
        ):
            return 0
        case (
            False, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _,
            _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _,
            _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _, _,
        ):
            return 1
# fmt: on
```

## Checks on enum literals

```py
from enum import Enum
from typing import assert_never

class Color(Enum):
    RED = 1
    GREEN = 2
    BLUE = 3

def if_else_exhaustive(x: Color):
    if x == Color.RED:
        pass
    elif x == Color.GREEN:
        pass
    elif x == Color.BLUE:
        pass
    else:
        no_diagnostic_here

        assert_never(x)

def if_else_exhaustive_no_assertion(x: Color) -> int:
    if x == Color.RED:
        return 1
    elif x == Color.GREEN:
        return 2
    elif x == Color.BLUE:
        return 3

def if_else_non_exhaustive(x: Color):
    if x == Color.RED:
        pass
    elif x == Color.BLUE:
        pass
    else:
        this_should_be_an_error  # error: [unresolved-reference]

        # this diagnostic is correct: inferred type of `x` is `Literal[Color.GREEN]`
        assert_never(x)  # error: [type-assertion-failure]

def match_exhaustive(x: Color):
    match x:
        case Color.RED:
            pass
        case Color.GREEN:
            pass
        case Color.BLUE:
            pass
        case _:
            no_diagnostic_here

            assert_never(x)

def match_exhaustive_2(x: Color):
    match x:
        case Color.RED:
            pass
        case Color.GREEN | Color.BLUE:
            pass
        case _:
            no_diagnostic_here

            assert_never(x)

def match_exhaustive_no_assertion(x: Color) -> int:
    match x:
        case Color.RED:
            return 1
        case Color.GREEN:
            return 2
        case Color.BLUE:
            return 3

def match_exhaustive_through_instance(x: Color) -> int:
    match x:
        case x.RED:
            reveal_type(x)  # revealed: Literal[Color.RED]
            return 1
        case x.GREEN:
            reveal_type(x)  # revealed: Literal[Color.GREEN]
            return 2
        case x.BLUE:
            reveal_type(x)  # revealed: Literal[Color.BLUE]
            return 3

def match_non_exhaustive(x: Color):
    match x:
        case Color.RED:
            pass
        case Color.BLUE:
            pass
        case _:
            this_should_be_an_error  # error: [unresolved-reference]

            # this diagnostic is correct: inferred type of `x` is `Literal[Color.GREEN]`
            assert_never(x)  # error: [type-assertion-failure]
```

Matching every named member is not exhaustive for `Flag` classes.

Custom `_missing_` methods technically could create a new undeclared member via `object.__new__`,
but this is also possible outside a `_missing_` method. We choose to in general ignore this
possibility; we don't assume that a `_missing_` method will do this.

```py
from enum import Enum, Flag

class Permission(Flag):
    READ = 1

class MissingValueEnum(Enum):
    ONLY = 1

    @classmethod
    def _missing_(cls, value: object) -> "MissingValueEnum":
        return cls.ONLY

def match_flag(value: Permission) -> int:  # error: [invalid-implicit-return]
    match value:
        case Permission.READ:
            return 1

def match_custom_missing_enum(value: MissingValueEnum) -> int:
    match value:
        case MissingValueEnum.ONLY:
            return 1
```

## Checks on enums with custom missing methods

An enum remains exhaustive when it overrides `_missing_`, even if its value comes from a function
with the enum as its return type.

```py
from enum import Enum
from typing import assert_never

class FallbackColor(Enum):
    RED = 1
    BLUE = 2

    @classmethod
    def _missing_(cls, value: object) -> "FallbackColor":
        return FallbackColor.RED

def get_color() -> FallbackColor:
    return FallbackColor.BLUE

color = get_color()
match color:
    case FallbackColor.RED:
        pass
    case FallbackColor.BLUE:
        pass
    case _:
        assert_never(color)
```

## Checks on enum literal subsets

```py
from enum import Enum
from typing import Literal, assert_never

class Color(Enum):
    RED = 1
    GREEN = 2
    BLUE = 3
    ORANGE = 4

def match_exhaustive_literal_or_pattern(v: Literal[Color.RED, Color.GREEN, Color.BLUE]) -> None:
    match v:
        case Color.RED | Color.GREEN | Color.BLUE:
            pass
        case _:
            assert_never(v)

def match_exhaustive_literal_or_non_enum_pattern(v: Literal[Color.RED, Color.GREEN, Color.BLUE]) -> None:
    match v:
        case Color.RED | Color.GREEN | Color.BLUE | int():
            pass
        case _:
            assert_never(v)

def match_exhaustive_literal_grouped_or_pattern(v: Literal[Color.RED, Color.GREEN, Color.BLUE]) -> None:
    match v:
        case (Color.RED | Color.GREEN) | Color.BLUE:
            pass
        case _:
            assert_never(v)

def match_exhaustive_literal_or_as_pattern(v: Literal[Color.RED, Color.GREEN]) -> None:
    match v:
        case (Color.RED | Color.GREEN) as selected:
            pass
        case _:
            assert_never(v)

def match_overlapping_or_arm_is_reachable(v: Literal[Color.RED, Color.GREEN, Color.BLUE]) -> None:
    match v:
        case Color.RED:
            pass
        case Color.RED | Color.GREEN | Color.BLUE:
            assert_never(v)  # error: [type-assertion-failure]

def match_class_pattern_arm_is_reachable(v: Literal[Color.RED, Color.GREEN, Color.BLUE]) -> None:
    match v:
        case Color.RED | Color.GREEN:
            pass
        case Color():
            assert_never(v)  # error: [type-assertion-failure]

def match_mixed_or_arm_is_reachable(v: Literal[Color.RED]) -> None:
    match v:
        case Color.BLUE | Color():
            assert_never(v)  # error: [type-assertion-failure]

def match_non_exhaustive_literal_or_pattern(v: Literal[Color.RED, Color.GREEN, Color.BLUE]) -> None:
    match v:
        case Color.RED | Color.GREEN:
            pass
        case _:
            # this diagnostic is correct: inferred type of `v` is `Literal[Color.BLUE]`
            assert_never(v)  # error: [type-assertion-failure]
```

Here, `case _ if value is Color.RED` handles `Color.RED`. The second pattern covers both remaining
members, so the function always returns an integer.

```py
def match_guarded_subset(value: Literal[Color.RED, Color.GREEN, Color.BLUE]) -> int:
    match value:
        case _ if value is Color.RED:
            return 1
        case Color.GREEN | Color.BLUE:
            return 2
```

If we also guard `Color.GREEN | Color.BLUE`, either member can reach the end of the function when
`flag` is false. The function then implicitly returns `None`.

```py
# error: [invalid-implicit-return]
def match_guarded_remainder(value: Literal[Color.RED, Color.GREEN, Color.BLUE], flag: bool) -> int:
    match value:
        case _ if value is Color.RED:
            return 1
        case Color.GREEN | Color.BLUE if flag:
            return 2
```

## `isinstance` checks

```toml
[environment]
python-version = "3.12"
```

```py
from typing import assert_never

class A: ...
class B: ...
class C: ...

class GenericClass[T]:
    x: T

def if_else_exhaustive(x: A | B | C):
    if isinstance(x, A):
        pass
    elif isinstance(x, B):
        pass
    elif isinstance(x, C):
        pass
    else:
        no_diagnostic_here

        assert_never(x)

def if_else_exhaustive_no_assertion(x: A | B | C) -> int:
    if isinstance(x, A):
        return 0
    elif isinstance(x, B):
        return 1
    elif isinstance(x, C):
        return 2

def if_else_non_exhaustive(x: A | B | C):
    if isinstance(x, A):
        pass
    elif isinstance(x, C):
        pass
    else:
        this_should_be_an_error  # error: [unresolved-reference]

        # this diagnostic is correct: the inferred type of `x` is `B & ~A & ~C`
        assert_never(x)  # error: [type-assertion-failure]

def match_exhaustive(x: A | B | C):
    match x:
        case A():
            pass
        case B():
            pass
        case C():
            pass
        case _:
            no_diagnostic_here

            assert_never(x)

def match_exhaustive_no_assertion(x: A | B | C) -> int:
    match x:
        case A():
            return 0
        case B():
            return 1
        case C():
            return 2

def match_non_exhaustive(x: A | B | C):
    match x:
        case A():
            pass
        case C():
            pass
        case _:
            this_should_be_an_error  # error: [unresolved-reference]

            # this diagnostic is correct: the inferred type of `x` is `B & ~A & ~C`
            assert_never(x)  # error: [type-assertion-failure]

# The exhaustive `match` ensures that every path returns a value.
def match_exhaustive_generic[T](obj: GenericClass[T]) -> GenericClass[T]:
    match obj:
        case GenericClass(x=42):
            reveal_type(obj)  # revealed: GenericClass[T@match_exhaustive_generic]
            return obj
        case GenericClass(x=x):
            reveal_type(x)  # revealed: T@match_exhaustive_generic
            reveal_type(obj)  # revealed: GenericClass[T@match_exhaustive_generic]
            return obj
```

## `isinstance` checks with generics

```toml
[environment]
python-version = "3.12"
```

```py
from typing import assert_never

class A[T]:
    value: T

class ASub[T](A[T]): ...

class B[T]:
    value: T

class C[T]:
    value: T

class D: ...
class E: ...
class F: ...

def if_else_exhaustive(x: A[D] | B[E] | C[F]):
    if isinstance(x, A):
        pass
    elif isinstance(x, B):
        pass
    elif isinstance(x, C):
        pass
    else:
        no_diagnostic_here
        assert_never(x)

def if_else_exhaustive_no_assertion(x: A[D] | B[E] | C[F]) -> int:
    if isinstance(x, A):
        return 0
    elif isinstance(x, B):
        return 1
    elif isinstance(x, C):
        return 2

def if_else_non_exhaustive(x: A[D] | B[E] | C[F]):
    if isinstance(x, A):
        pass
    elif isinstance(x, C):
        pass
    else:
        this_should_be_an_error  # error: [unresolved-reference]

        # this diagnostic is correct: the inferred type of `x` is `B[E] & ~A[D] & ~C[F]`
        assert_never(x)  # error: [type-assertion-failure]

def match_exhaustive(x: A[D] | B[E] | C[F]):
    match x:
        case A():
            pass
        case B():
            pass
        case C():
            pass
        case _:
            no_diagnostic_here
            assert_never(x)

def match_exhaustive_no_assertion(x: A[D] | B[E] | C[F]) -> int:
    match x:
        case A():
            return 0
        case B():
            return 1
        case C():
            return 2

def match_non_exhaustive(x: A[D] | B[E] | C[F]):
    match x:
        case A():
            pass
        case C():
            pass
        case _:
            this_should_be_an_error  # error: [unresolved-reference]

            # this diagnostic is correct: the inferred type of `x` is `B[E] & ~A[D] & ~C[F]`
            assert_never(x)  # error: [type-assertion-failure]

# This function might seem a bit silly, but it's a pattern that exists in real-world code!
# see https://github.com/bokeh/bokeh/blob/adef0157284696ce86961b2089c75fddda53c15c/src/bokeh/core/property/container.py#L130-L140
def no_invalid_return_diagnostic_here_either[T](x: A[T]) -> ASub[T]:
    if isinstance(x, A):
        if isinstance(x, ASub):
            return x
        else:
            return ASub()
    else:
        # We *would* emit a diagnostic here complaining that it's an invalid `return` statement
        # ...except that we (correctly) infer that this branch is unreachable, so the complaint
        # is null and void (and therefore we don't emit a diagnostic)
        return x
```

## Class patterns with variadic generics

A class pattern matches every specialization of its variadic generic class, including a symbolic
type variable tuple.

```py
from typing import Generic, TypeVarTuple, assert_never

Ts = TypeVarTuple("Ts")

class Variadic(Generic[*Ts]): ...

def symbolic(value: Variadic[*Ts]) -> None:
    match value:
        case Variadic():
            reveal_type(value)  # revealed: Variadic[*tuple[*Ts@symbolic]]
        case _:
            assert_never(value)
```

The same pattern is exhaustive when the type variable tuple has an empty specialization.

```py
def empty(value: Variadic[()]) -> None:
    match value:
        case Variadic():
            reveal_type(value)  # revealed: Variadic[()]
        case _:
            assert_never(value)
```

A nonempty specialization must also remain reachable and exhaustive.

```py
def nonempty(value: Variadic[int]) -> None:
    match value:
        case Variadic():
            reveal_type(value)  # revealed: Variadic[int]
        case _:
            assert_never(value)
```

## More `match` pattern types

### `as` patterns

```py
from typing import assert_never

def as_pattern_exhaustive(subject: int | str):
    match subject:
        case int() as x:
            pass
        case str() as y:
            pass
        case _:
            no_diagnostic_here

            assert_never(subject)

def as_pattern_non_exhaustive(subject: int | str):
    match subject:
        case int() as x:
            pass
        case _:
            this_should_be_an_error  # error: [unresolved-reference]

            # this diagnostic is correct: the inferred type of `subject` is `str`
            assert_never(subject)  # error: [type-assertion-failure]
```

## Exhaustiveness checking for methods of enums

```py
from enum import Enum

class Answer(Enum):
    YES = "yes"
    NO = "no"

    def is_yes(self) -> bool:
        reveal_type(self)  # revealed: Self@is_yes

        match self:
            case Answer.YES:
                return True
            case Answer.NO:
                return False
```

Two OR patterns can cover every member of an enum when matching on `self`. Repeating a member across
cases still leaves an implicit return if another member is missing. Matching an alias also excludes
the member under its original name.

```py
from enum import StrEnum

class Status(StrEnum):
    NEW = "new"
    PENDING = "pending"
    QUEUED = "pending"
    SUCCEEDED = "succeeded"
    FAILED = "failed"

    def is_terminal(self) -> bool:
        match self:
            case Status.NEW | Status.PENDING:
                return False
            case Status.SUCCEEDED | Status.FAILED:
                return True

    def incomplete(self) -> bool:  # error: [invalid-implicit-return]
        match self:
            case Status.NEW | Status.QUEUED:
                return False
            case Status.NEW | Status.SUCCEEDED:
                return True

        # revealed: Self@incomplete & ~Literal[Status.NEW] & ~Literal[Status.PENDING] & ~Literal[Status.SUCCEEDED]
        reveal_type(self)
```

## Enum value patterns with custom equality

Listing every member can leave an implicit return when the enum's `__eq__` rejects a match.

```py
from enum import Enum
from typing import Literal

class Unmatchable(Enum):
    A = 1
    B = 2

    def __eq__(self, other: object) -> Literal[False]:
        return False

    def matches(self) -> bool:  # error: [invalid-implicit-return]
        match self:
            case Unmatchable.A | Unmatchable.B:
                return True

        reveal_type(self)  # revealed: Self@matches
```

A value pattern matches when the subject compares equal to the value, so a case can match even if it
names a different member. Every member of `AlwaysEqual` compares equal to every other, so
`case AlwaysEqual.B` matches `AlwaysEqual.A`:

```py
class AlwaysEqual(Enum):
    A = 1
    B = 2

    def __eq__(self, other: object) -> Literal[True]:
        return True

def always_equal(x: Literal[AlwaysEqual.A]) -> int:
    match x:
        case AlwaysEqual.B:
            return "matched"  # error: [invalid-explicit-return]
        case _:
            return 0
```

Likewise, a case that names the subject's own member doesn't match when `__eq__` rejects it:

```py
def never_equal(x: Literal[Unmatchable.A]) -> int:
    match x:
        case Unmatchable.A:
            return 0
        case _:
            return "unmatched"  # error: [invalid-explicit-return]
```

## Enum value patterns with members that may be aliases

We can't always tell whether two members are aliases. Here both values come from `str.lower()`, so
`Code.B` may be an alias of `Code.A`, and a case naming `Code.B` may match `Code.A`. (At runtime,
both values are `"a"`, so it does.)

```py
from enum import StrEnum
from typing import Literal

class Code(StrEnum):
    A = "A".lower()
    B = "a".lower()

def possible_alias(x: Literal[Code.A]) -> int:
    match x:
        case Code.B:
            return "matched"  # error: [invalid-explicit-return]
        case _:
            return 0
```

We can rule out `case Mixed.B` for `Mixed.A` because `"a" != "b"`, regardless of the value of
`Mixed.C`.

```py
from typing import assert_never

class Mixed(StrEnum):
    A = "a"
    B = "b"
    C = "A".lower()

def known_values(x: Literal[Mixed.A]) -> None:
    reveal_type(x == Mixed.B)  # revealed: Literal[False]
    reveal_type(x != Mixed.B)  # revealed: Literal[True]
    reveal_type(x == Mixed.C)  # revealed: bool

    match x:
        case Mixed.B:
            assert_never(x)
```

## Exhaustiveness checking for type variables with bounds or constraints

```toml
[environment]
python-version = "3.12"
```

```py
from typing import assert_never, Literal

def f[T: bool](x: T) -> T:
    match x:
        case True:
            return x
        case False:
            return x
        case _:
            reveal_type(x)  # revealed: Never
            assert_never(x)

def g[T: Literal["foo", "bar"]](x: T) -> T:
    match x:
        case "foo":
            return x
        case "bar":
            return x
        case _:
            reveal_type(x)  # revealed: Never
            assert_never(x)

def h[T: int | str](x: T) -> T:
    if isinstance(x, int):
        return x
    elif isinstance(x, str):
        return x
    else:
        reveal_type(x)  # revealed: Never
        assert_never(x)

def i[T: (int, str)](x: T) -> T:
    match x:
        case int():
            pass
        case str():
            pass
        case _:
            assert_never(x)

    return x

def eq_narrow_match_constrained[T: (Literal["foo"], Literal["bar"])](x: T) -> T:
    match x:
        case "foo":
            pass
        case "bar":
            pass
        case _:
            assert_never(x)

    return x

def eq_narrow_if_bounded[T: Literal["foo", "bar"]](x: T) -> T:
    if x == "foo":
        pass
    elif x == "bar":
        pass
    else:
        assert_never(x)

    return x

def eq_narrow_if_constrained[T: (Literal["foo"], Literal["bar"])](x: T) -> T:
    if x == "foo":
        pass
    elif x == "bar":
        pass
    else:
        assert_never(x)

    return x
```

In these examples, no `invalid-implicit-return` diagnostics are emitted, despite the fact there are
no `else` clauses. Note that these examples deliberately also do *not* have any `assert_never` or
`assert_type` calls, since these call expressions can create their own `IsNonTerminalCall`
predicates in our reachability infrastructure!

```py
class A: ...
class B: ...

def j[T: A | B](x: T) -> bool:
    if isinstance(x, A):
        return True
    elif isinstance(x, B):
        return False

def k[T: (A, B)](x: T) -> bool:
    if isinstance(x, A):
        return True
    elif isinstance(x, B):
        return False

def l[T](x: T) -> bool:
    if isinstance(x, int):
        return True
    elif not isinstance(x, int):
        return False

def m[T: A | B](x: T) -> bool:
    match x:
        case A():
            return True
        case B():
            return False

def n[T: (A, B)](x: T) -> bool:
    match x:
        case A():
            return True
        case B():
            return False

def o[T: Literal["foo", "bar"]](x: T) -> bool:
    if x == "foo":
        return True
    elif x == "bar":
        return False

def p[T: Literal["foo", "bar"]](x: T) -> bool:
    match x:
        case "foo":
            return True
        case "bar":
            return False

def q[T: (Literal["foo"], Literal["bar"])](x: T) -> bool:
    if x == "foo":
        return True
    elif x == "bar":
        return False

def r[T: (Literal["foo"], Literal["bar"])](x: T) -> bool:
    match x:
        case "foo":
            return True
        case "bar":
            return False
```

Literal patterns are also exhaustive for bounded type variables whose bounds are `IntEnum` or
`StrEnum` classes. Enum members compare equal to their underlying integer or string values. An
`isinstance` check can intersect a bounded type variable with the enum's underlying type, and an OR
pattern can still cover all the enum members.

```py
from enum import IntEnum, StrEnum
from typing import Literal

class Code(IntEnum):
    ONE = 1
    TWO = 2

class Status(StrEnum):
    READY = "ready"
    DONE = "done"

def int_enum[T: Code](value: T) -> int:
    match value:
        case 1:
            return 1
        case 2:
            return 2

def str_enum[T: Status](value: T) -> int:
    match value:
        case "ready":
            return 1
        case "done":
            return 2

def int_enum_intersection[T: Code](value: T) -> int:
    if isinstance(value, int):
        match value:
            case 1 | 2:
                return 1
    else:
        return 0

def enum_member_union(value: Literal[Code.ONE, Code.TWO]) -> int:
    match value:
        case 1:
            return 1
        case 2:
            return 2

def concrete_enum(value: Code) -> int:
    match value:
        case 1:
            return 1
        case 2:
            return 2

def enum_literal(value: Literal[Code.ONE]) -> int:
    match value:
        case 1:
            return 1

def incomplete[T: Code](value: T) -> int:  # error: [invalid-implicit-return]
    match value:
        case 1:
            return 1
```

## Exhaustiveness checking for `NewType`s of `float` and `complex`

```py
from typing_extensions import NewType, assert_never

FloatN = NewType("FloatN", float)
ComplexN = NewType("ComplexN", complex)

def f(x: FloatN) -> bool:
    if isinstance(x, int):
        return True
    elif isinstance(x, float):
        return False
    else:
        assert_never(x)

def g(x: ComplexN) -> bool:
    if isinstance(x, int):
        return True
    elif isinstance(x, float):
        return True
    elif isinstance(x, complex):
        return False
    else:
        assert_never(x)

# the same version of the above tests, but isolated
# from the fact that `assert_never` creates its own
# reachability constraint:

# no `invalid-implicit-return` diagnostic
def h(x: FloatN) -> bool:
    if isinstance(x, int):
        return True
    elif isinstance(x, float):
        return False

# no `invalid-implicit-return` diagnostic
def i(x: ComplexN) -> bool:
    if isinstance(x, int):
        return True
    elif isinstance(x, float):
        return True
    elif isinstance(x, complex):
        return False
```

## `isinstance` checks with `Callable`

```toml
[environment]
python-version = "3.12"

[rules]
possibly-unresolved-reference = "error"
```

The final `Callable` check is exhaustive. These examples deliberately omit an `else` branch and any
terminal-call assertions so that reachability is determined by the `isinstance` checks alone.

```py
from collections.abc import Callable
from typing import Callable as TypingCallable

def assigned(x: Callable[[int], int] | dict[str, int]) -> int:
    if isinstance(x, dict):
        result = 1
    elif isinstance(x, Callable):
        result = 2
    return result

def returns(x: Callable[[int], int] | dict[str, int]) -> int:
    if isinstance(x, dict):
        return 1
    elif isinstance(x, TypingCallable):
        return 2

def match_exhaustive(x: Callable[[int], int] | dict[str, int]) -> int:
    match x:
        case dict():
            return 1
        case Callable():
            return 2
```
