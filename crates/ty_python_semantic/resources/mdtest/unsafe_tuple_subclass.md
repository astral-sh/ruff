# Unsafe `tuple` subclass overrides

## Unconditionally prohibited dunder overrides

Overriding `__eq__`, `__ne__`, `__lt__`, `__le__`, `__gt__`, `__ge__`, `__contains__`, or
`__getitem__` in any `tuple` subclass is flagged as `unsafe-tuple-subclass`, even if unannotated,
because ty special-cases these operations on `tuple` subclasses.

```py
from typing import Any, NamedTuple

class Unspecialized(tuple):  # error: [missing-type-argument]
    def __eq__(self, other: object) -> bool:  # error: [unsafe-tuple-subclass]
        return False

    def __ne__(self, other: object) -> bool:  # error: [unsafe-tuple-subclass]
        return False

    def __lt__(self, other: tuple[Any, ...]) -> bool:  # error: [unsafe-tuple-subclass]
        return False

    def __le__(self, other: tuple[Any, ...]) -> bool:  # error: [unsafe-tuple-subclass]
        return False

    def __gt__(self, other: tuple[Any, ...]) -> bool:  # error: [unsafe-tuple-subclass]
        return False

    def __ge__(self, other: tuple[Any, ...]) -> bool:  # error: [unsafe-tuple-subclass]
        return False

    def __contains__(self, value: object) -> bool:  # error: [unsafe-tuple-subclass]
        return False

    def __getitem__(self, index: Any) -> Any:  # error: [unsafe-tuple-subclass]
        return None

class Variadic(tuple[int, ...]):
    def __eq__(self, other):  # error: [unsafe-tuple-subclass]
        return True

    def __getitem__(self, index):  # error: [unsafe-tuple-subclass]
        return 0

class Indirect(Variadic):
    def __contains__(self, value: object) -> bool:  # error: [unsafe-tuple-subclass]
        return True

class Fixed(tuple[int, str]):
    def __lt__(self, other: tuple[Any, ...]) -> bool:  # error: [unsafe-tuple-subclass]
        return True

class MyNamedTuple(NamedTuple):
    x: int

    def __eq__(self, other: object) -> bool:  # error: [unsafe-tuple-subclass]
        return True

# Non-tuple classes are unaffected:
class NonTuple:
    def __eq__(self, other: object) -> bool:
        return True

    def __getitem__(self, index: int) -> int:
        return index
```

## Liskov deduplication and non-method assignments

If an override already triggers a Liskov violation (`incompatible-method-override`),
`unsafe-tuple-subclass` is not emitted for the same definition. Non-method assignments such as
`__len__ = None` are also ignored by `unsafe-tuple-subclass`.

```py
def custom_eq(self, other: object) -> bool:
    return False

class LiskovOverrides(tuple[int, ...]):
    # Only `incompatible-method-override` is emitted here:
    def __eq__(self, other: int) -> bool:  # error: [incompatible-method-override]
        return False

    def __getitem__(self, index: int) -> int:  # error: [incompatible-method-override]
        return index

class NonMethodAssignments(tuple[int, ...]):
    # Non-method assignments are not FunctionLiterals, so `unsafe-tuple-subclass` is not emitted:
    __len__ = None
    __eq__ = None

    # Assigning a function directly still triggers `unsafe-tuple-subclass`:
    __ne__ = custom_eq  # error: [unsafe-tuple-subclass]

class BaseWithKeywordEq:
    def __eq__(self, other: object) -> bool:
        return True

class SubWithDroppedKeyword(tuple[int, ...], BaseWithKeywordEq):
    # Only `lost-keyword-for-regular-parameter` is emitted here:
    def __eq__(self, other_: object) -> bool:  # error: [lost-keyword-for-regular-parameter]
        return True
```

## `__bool__` overrides

```toml
[environment]
python-version = "3.11"
```

```py
from typing import Any, Literal, NamedTuple
from typing_extensions import Never

class EmptyGoodLiteral(tuple[()]):
    def __bool__(self) -> Literal[False]:
        return False

class EmptyGoodUnannotated(tuple[()]):
    def __bool__(self):
        return False

class EmptyGoodNever(tuple[()]):
    def __bool__(self) -> Never:
        raise RuntimeError()

class EmptyBadTrue(tuple[()]):
    def __bool__(self) -> Literal[True]:  # error: [unsafe-tuple-subclass]
        return True

class EmptyBadBool(tuple[()]):
    def __bool__(self) -> bool:  # error: [unsafe-tuple-subclass]
        return False

class EmptyBadAny(tuple[()]):
    def __bool__(self) -> Any:  # error: [unsafe-tuple-subclass]
        return False

class EmptyBadStr(tuple[()]):
    def __bool__(self) -> str:  # error: [unsafe-tuple-subclass]
        return ""

class NonEmptyGoodLiteral(tuple[int, int]):
    def __bool__(self) -> Literal[True]:
        return True

class NonEmptyGoodUnannotated(tuple[int, int]):
    def __bool__(self):
        return True

class NonEmptyGoodNever(tuple[int, int]):
    def __bool__(self) -> Never:
        raise RuntimeError()

class NonEmptyBadFalse(tuple[int, int]):
    def __bool__(self) -> Literal[False]:  # error: [unsafe-tuple-subclass]
        return False

class NonEmptyBadBool(tuple[int, int]):
    def __bool__(self) -> bool:  # error: [unsafe-tuple-subclass]
        return True

class NonEmptyBadInt(tuple[int, int]):
    def __bool__(self) -> int:  # error: [unsafe-tuple-subclass]
        return 1

class NonEmptyBadStr(tuple[int, int]):
    def __bool__(self) -> str:  # error: [unsafe-tuple-subclass]
        return "yes"

class ParentWithBool(tuple[int, int]):
    def __bool__(self) -> Literal[True]:
        return True

class ChildBoolLiskov(ParentWithBool):
    def __bool__(self) -> bool:  # error: [incompatible-method-override]
        return False

class MixedPrefixGood(tuple[int, *tuple[int, ...]]):
    def __bool__(self) -> Literal[True]:
        return True

class MixedPrefixBad(tuple[int, *tuple[int, ...]]):
    def __bool__(self) -> Literal[False]:  # error: [unsafe-tuple-subclass]
        return False

class MixedSuffixBad(tuple[*tuple[int, ...], str]):
    def __bool__(self) -> bool:  # error: [unsafe-tuple-subclass]
        return True

class VariadicAllowed(tuple[int, ...]):
    def __bool__(self) -> Literal[True]:
        return True

class VariadicAllowedFalse(tuple[int, ...]):
    def __bool__(self) -> Literal[False]:
        return False

class UnspecializedAllowed(tuple):  # error: [missing-type-argument]
    def __bool__(self) -> Literal[False]:
        return False

class EmptyNamedTupleBad(NamedTuple):
    def __bool__(self) -> Literal[True]:  # error: [unsafe-tuple-subclass]
        return True

class NonEmptyNamedTupleBad(NamedTuple):
    x: int

    def __bool__(self) -> bool:  # error: [unsafe-tuple-subclass]
        return True
```

## `__len__` overrides on mixed tuples

```toml
[environment]
python-version = "3.11"
```

```py
from typing import Literal
from typing_extensions import Never

class MixedPrefixLenInt(tuple[int, *tuple[int, ...]]):
    def __len__(self) -> int:  # error: [unsafe-tuple-subclass]
        return 1

class MixedPrefixLenLiteral(tuple[int, *tuple[int, ...]]):
    def __len__(self) -> Literal[2]:  # error: [unsafe-tuple-subclass]
        return 2

class MixedSuffixLenInt(tuple[*tuple[int, ...], str]):
    def __len__(self) -> int:  # error: [unsafe-tuple-subclass]
        return 1

class MixedLenUnannotated(tuple[int, *tuple[int, ...]]):
    def __len__(self):
        return 1

class MixedLenNever(tuple[int, *tuple[int, ...]]):
    def __len__(self) -> Never:
        raise RuntimeError()

class MixedLenLiskov(tuple[int, *tuple[int, ...]]):
    def __len__(self) -> str:  # error: [incompatible-method-override]
        return "1"

class VariadicLenAllowed(tuple[int, ...]):
    def __len__(self) -> Literal[2]:
        return 2

class UnspecializedLenAllowed(tuple):  # error: [missing-type-argument]
    def __len__(self) -> int:
        return 0

class FixedLenMatching(tuple[int]):
    def __len__(self) -> Literal[1]:
        return 1

class FixedLenMismatch(tuple[int]):
    def __len__(self) -> int:  # error: [incompatible-method-override]
        return 1
```

## Stub files (`.pyi`) and overloads

Stub files are not exempted from `unsafe-tuple-subclass`, and all overloads of `__bool__` and
`__len__` are checked.

```toml
[environment]
python-version = "3.11"
```

```pyi
from typing import Literal, overload

class StubEq(tuple[int, ...]):
    def __eq__(self, other: object) -> bool: ...  # error: [unsafe-tuple-subclass]

class StubOverloadedBoolOk(tuple[int, int]):
    @overload
    def __bool__(self: StubOverloadedBoolOk) -> Literal[True]: ...
    @overload
    def __bool__(self: StubOverloadedBoolOk) -> Literal[True]: ...

class StubOverloadedBoolBad(tuple[int, int]):
    @overload
    def __bool__(self: StubOverloadedBoolBad) -> Literal[True]: ...
    @overload
    def __bool__(self: StubOverloadedBoolBad) -> Literal[False]: ...  # error: [unsafe-tuple-subclass]

class StubOverloadedLenBad(tuple[int, *tuple[int, ...]]):
    @overload
    def __len__(self: StubOverloadedLenBad) -> int: ...
    @overload
    def __len__(self: StubOverloadedLenBad) -> Literal[2]: ...  # error: [unsafe-tuple-subclass]
```
