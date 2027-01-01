"""Operator interface.

This module exports a set of functions implemented in C corresponding
to the intrinsic operators of Python.  For example, operator.add(x, y)
is equivalent to the expression x+y.  The function names are those
used for special methods; variants without leading and trailing
'__' are also provided for convenience.
"""

import sys
from _typeshed import (
    ReadableBuffer,
    SupportsAdd,
    SupportsGetItem,
    SupportsMul,
    SupportsRAdd,
    SupportsRMul,
    SupportsRSub,
    SupportsSub,
)
from collections.abc import Callable, Container, Iterable, MutableMapping, MutableSequence, Sequence
from operator import attrgetter as attrgetter, itemgetter as itemgetter, methodcaller as methodcaller
from typing import Any, ParamSpec, Protocol, SupportsAbs, SupportsIndex, TypeAlias, TypeVar, overload, type_check_only
from typing_extensions import TypeIs

_R = TypeVar("_R")
_T = TypeVar("_T")
_T_co = TypeVar("_T_co", covariant=True)
_T_contra = TypeVar("_T_contra", contravariant=True)
_K = TypeVar("_K")
_V = TypeVar("_V")
_P = ParamSpec("_P")

# The ordering functions in `operator` return the comparison result without testing its truth value.
# The ordering protocols in `_typeshed` require `SupportsBool`, so we use local protocols
# whose methods can return any object.
@type_check_only
class _SupportsDunderLT(Protocol[_T_contra]):
    def __lt__(self, other: _T_contra, /) -> object: ...

@type_check_only
class _SupportsDunderGT(Protocol[_T_contra]):
    def __gt__(self, other: _T_contra, /) -> object: ...

@type_check_only
class _SupportsDunderLE(Protocol[_T_contra]):
    def __le__(self, other: _T_contra, /) -> object: ...

@type_check_only
class _SupportsDunderGE(Protocol[_T_contra]):
    def __ge__(self, other: _T_contra, /) -> object: ...

_SupportsComparisonWith: TypeAlias = _SupportsDunderLT[_T] | _SupportsDunderGT[_T] | _SupportsDunderLE[_T] | _SupportsDunderGE[_T]
_SupportsComparison: TypeAlias = _SupportsComparisonWith[Any]

# _T is the argument type accepted by the other operand's ordering method.
# _SupportsComparison preserves the rule that any two operands with
# ordering methods are accepted. For example, if x.__lt__ has separate int and
# str overloads and y is int | str, neither overload accepts the whole union.
# The fallback accepts lt(x, y) because int and str each define an ordering method.
_ComparisonOperand: TypeAlias = _T | _SupportsComparison

@type_check_only
class _SupportsInversion(Protocol[_T_co]):
    def __invert__(self) -> _T_co: ...

@type_check_only
class _SupportsNeg(Protocol[_T_co]):
    def __neg__(self) -> _T_co: ...

@type_check_only
class _SupportsPos(Protocol[_T_co]):
    def __pos__(self) -> _T_co: ...

@type_check_only
class _SupportsAnd(Protocol[_T_contra, _T_co]):
    def __and__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsRAnd(Protocol[_T_contra, _T_co]):
    def __rand__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsLShift(Protocol[_T_contra, _T_co]):
    def __lshift__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsRLShift(Protocol[_T_contra, _T_co]):
    def __rlshift__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsRShift(Protocol[_T_contra, _T_co]):
    def __rshift__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsRRShift(Protocol[_T_contra, _T_co]):
    def __rrshift__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsTrueDiv(Protocol[_T_contra, _T_co]):
    def __truediv__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsRTrueDiv(Protocol[_T_contra, _T_co]):
    def __rtruediv__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsFloorDiv(Protocol[_T_contra, _T_co]):
    def __floordiv__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsRFloorDiv(Protocol[_T_contra, _T_co]):
    def __rfloordiv__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsMod(Protocol[_T_contra, _T_co]):
    def __mod__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsRMod(Protocol[_T_contra, _T_co]):
    def __rmod__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsMatMul(Protocol[_T_contra, _T_co]):
    def __matmul__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsRMatMul(Protocol[_T_contra, _T_co]):
    def __rmatmul__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsOr(Protocol[_T_contra, _T_co]):
    def __or__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsROr(Protocol[_T_contra, _T_co]):
    def __ror__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsPow(Protocol[_T_contra, _T_co]):
    def __pow__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsRPow(Protocol[_T_contra, _T_co]):
    def __rpow__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsXOr(Protocol[_T_contra, _T_co]):
    def __xor__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsRXOr(Protocol[_T_contra, _T_co]):
    def __rxor__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsIAdd(Protocol[_T_contra, _T_co]):
    def __iadd__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsIAnd(Protocol[_T_contra, _T_co]):
    def __iand__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsILShift(Protocol[_T_contra, _T_co]):
    def __ilshift__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsIMod(Protocol[_T_contra, _T_co]):
    def __imod__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsIMul(Protocol[_T_contra, _T_co]):
    def __imul__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsIMatMul(Protocol[_T_contra, _T_co]):
    def __imatmul__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsIOr(Protocol[_T_contra, _T_co]):
    def __ior__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsIPow(Protocol[_T_contra, _T_co]):
    def __ipow__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsIRShift(Protocol[_T_contra, _T_co]):
    def __irshift__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsISub(Protocol[_T_contra, _T_co]):
    def __isub__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsITrueDiv(Protocol[_T_contra, _T_co]):
    def __itruediv__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsIXOr(Protocol[_T_contra, _T_co]):
    def __ixor__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsIFloorDiv(Protocol[_T_contra, _T_co]):
    def __ifloordiv__(self, other: _T_contra, /) -> _T_co: ...

@type_check_only
class _SupportsIConcat(Protocol[_T_contra, _T_co]):
    def __iadd__(self, value: _T_contra, /) -> _T_co: ...
    def __getitem__(self, key: Any) -> Any: ...  # method needs only exist

# Either operand can implement the comparison. Keep the four ordering functions' signatures
# identical so mypy infers a common callable type when they are stored in a dictionary (see check_operator.py).
@overload
def lt(a: _SupportsComparisonWith[_T], b: _ComparisonOperand[_T], /) -> Any:
    """Same as a < b."""
@overload
def lt(a: _ComparisonOperand[_T], b: _SupportsComparisonWith[_T], /) -> Any: ...

@overload
def le(a: _SupportsComparisonWith[_T], b: _ComparisonOperand[_T], /) -> Any:
    """Same as a <= b."""
@overload
def le(a: _ComparisonOperand[_T], b: _SupportsComparisonWith[_T], /) -> Any: ...

# Note: mypy v2.5.0 combines these with the inequality ops to `function` rather
#   than Callable[[Any, Any], Any], even if we use `a: Any` and `b: Any` here.
def eq(a: object, b: object, /) -> Any:
    """Same as a == b."""

def ne(a: object, b: object, /) -> Any:
    """Same as a != b."""

@overload
def ge(a: _SupportsComparisonWith[_T], b: _ComparisonOperand[_T], /) -> Any:
    """Same as a >= b."""
@overload
def ge(a: _ComparisonOperand[_T], b: _SupportsComparisonWith[_T], /) -> Any: ...

@overload
def gt(a: _SupportsComparisonWith[_T], b: _ComparisonOperand[_T], /) -> Any:
    """Same as a > b."""
@overload
def gt(a: _ComparisonOperand[_T], b: _SupportsComparisonWith[_T], /) -> Any: ...

def not_(a: object, /) -> bool:
    """Same as not a."""

def truth(a: object, /) -> bool:
    """Return True if a is true, False otherwise."""

def is_(a: object, b: object, /) -> bool:
    """Same as a is b."""

def is_not(a: object, b: object, /) -> bool:
    """Same as a is not b."""

def abs(a: SupportsAbs[_T], /) -> _T:
    """Same as abs(a)."""

@overload
def add(a: SupportsAdd[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a + b."""
@overload
def add(a: _T_contra, b: SupportsRAdd[_T_contra, _T_co], /) -> _T_co: ...

@overload
def and_(a: _SupportsAnd[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a & b."""
@overload
def and_(a: _T_contra, b: _SupportsRAnd[_T_contra, _T_co], /) -> _T_co: ...

@overload
def floordiv(a: _SupportsFloorDiv[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a // b."""
@overload
def floordiv(a: _T_contra, b: _SupportsRFloorDiv[_T_contra, _T_co], /) -> _T_co: ...

def index(a: SupportsIndex, /) -> int:
    """Same as a.__index__()"""

def inv(a: _SupportsInversion[_T_co], /) -> _T_co:
    """Same as ~a."""

def invert(a: _SupportsInversion[_T_co], /) -> _T_co:
    """Same as ~a."""

@overload
def lshift(a: _SupportsLShift[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a << b."""
@overload
def lshift(a: _T_contra, b: _SupportsRLShift[_T_contra, _T_co], /) -> _T_co: ...

@overload
def mod(a: _SupportsMod[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a % b."""
@overload
def mod(a: _T_contra, b: _SupportsRMod[_T_contra, _T_co], /) -> _T_co: ...

@overload
def mul(a: SupportsMul[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a * b."""
@overload
def mul(a: _T_contra, b: SupportsRMul[_T_contra, _T_co], /) -> _T_co: ...

@overload
def matmul(a: _SupportsMatMul[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a @ b."""
@overload
def matmul(a: _T_contra, b: _SupportsRMatMul[_T_contra, _T_co], /) -> _T_co: ...

def neg(a: _SupportsNeg[_T_co], /) -> _T_co:
    """Same as -a."""

@overload
def or_(a: _SupportsOr[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a | b."""
@overload
def or_(a: _T_contra, b: _SupportsROr[_T_contra, _T_co], /) -> _T_co: ...

def pos(a: _SupportsPos[_T_co], /) -> _T_co:
    """Same as +a."""

@overload
def pow(a: _SupportsPow[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a ** b."""
@overload
def pow(a: _T_contra, b: _SupportsRPow[_T_contra, _T_co], /) -> _T_co: ...

@overload
def rshift(a: _SupportsRShift[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a >> b."""
@overload
def rshift(a: _T_contra, b: _SupportsRRShift[_T_contra, _T_co], /) -> _T_co: ...

@overload
def sub(a: SupportsSub[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a - b."""
@overload
def sub(a: _T_contra, b: SupportsRSub[_T_contra, _T_co], /) -> _T_co: ...

@overload
def truediv(a: _SupportsTrueDiv[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a / b."""
@overload
def truediv(a: _T_contra, b: _SupportsRTrueDiv[_T_contra, _T_co], /) -> _T_co: ...

@overload
def xor(a: _SupportsXOr[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a ^ b."""
@overload
def xor(a: _T_contra, b: _SupportsRXOr[_T_contra, _T_co], /) -> _T_co: ...

def concat(a: Sequence[_T], b: Sequence[_T], /) -> Sequence[_T]:
    """Same as a + b, for a and b sequences."""

def contains(a: Container[object], b: object, /) -> bool:
    """Same as b in a (note reversed operands)."""

def countOf(a: Iterable[object], b: object, /) -> int:
    """Return the number of items in a which are, or which equal, b."""

@overload
def delitem(a: MutableSequence[Any], b: int, /) -> None:
    """Same as del a[b]."""
@overload
def delitem(a: MutableSequence[Any], b: slice[int | None], /) -> None: ...
@overload
def delitem(a: MutableMapping[_K, Any], b: _K, /) -> None: ...

@overload
def getitem(a: Sequence[_T], b: slice[int | None], /) -> Sequence[_T]:
    """Same as a[b]."""
@overload
def getitem(a: SupportsGetItem[_K, _V], b: _K, /) -> _V: ...

def indexOf(a: Iterable[_T], b: _T, /) -> int:
    """Return the first index of b in a."""

@overload
def setitem(a: MutableSequence[_T], b: int, c: _T, /) -> None:
    """Same as a[b] = c."""
@overload
def setitem(a: MutableSequence[_T], b: slice[int | None], c: Sequence[_T], /) -> None: ...
@overload
def setitem(a: MutableMapping[_K, _V], b: _K, c: _V, /) -> None: ...

def length_hint(obj: object, default: int = 0, /) -> int:
    """Return an estimate of the number of items in obj.

    This is useful for presizing containers when building from an iterable.

    If the object supports len(), the result will be exact.
    Otherwise, it may over- or under-estimate by an arbitrary amount.
    The result will be an integer >= 0.
    """

@overload
def iadd(a: _SupportsIAdd[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a += b."""
@overload
def iadd(a: SupportsAdd[_T_contra, _T_co], b: _T_contra, /) -> _T_co: ...
@overload
def iadd(a: _T_contra, b: SupportsRAdd[_T_contra, _T_co], /) -> _T_co: ...

@overload
def iand(a: _SupportsIAnd[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a &= b."""
@overload
def iand(a: _SupportsAnd[_T_contra, _T_co], b: _T_contra, /) -> _T_co: ...
@overload
def iand(a: _T_contra, b: _SupportsRAnd[_T_contra, _T_co], /) -> _T_co: ...

def iconcat(a: _SupportsIConcat[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a += b, for a and b sequences."""

@overload
def ifloordiv(a: _SupportsIFloorDiv[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a //= b."""
@overload
def ifloordiv(a: _SupportsFloorDiv[_T_contra, _T_co], b: _T_contra, /) -> _T_co: ...
@overload
def ifloordiv(a: _T_contra, b: _SupportsRFloorDiv[_T_contra, _T_co], /) -> _T_co: ...

@overload
def ilshift(a: _SupportsILShift[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a <<= b."""
@overload
def ilshift(a: _SupportsLShift[_T_contra, _T_co], b: _T_contra, /) -> _T_co: ...
@overload
def ilshift(a: _T_contra, b: _SupportsRLShift[_T_contra, _T_co], /) -> _T_co: ...

@overload
def imod(a: _SupportsIMod[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a %= b."""
@overload
def imod(a: _SupportsMod[_T_contra, _T_co], b: _T_contra, /) -> _T_co: ...
@overload
def imod(a: _T_contra, b: _SupportsRMod[_T_contra, _T_co], /) -> _T_co: ...

@overload
def imul(a: _SupportsIMul[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a *= b."""
@overload
def imul(a: SupportsMul[_T_contra, _T_co], b: _T_contra, /) -> _T_co: ...
@overload
def imul(a: _T_contra, b: SupportsRMul[_T_contra, _T_co], /) -> _T_co: ...

@overload
def imatmul(a: _SupportsIMatMul[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a @= b."""
@overload
def imatmul(a: _SupportsMatMul[_T_contra, _T_co], b: _T_contra, /) -> _T_co: ...
@overload
def imatmul(a: _T_contra, b: _SupportsRMatMul[_T_contra, _T_co], /) -> _T_co: ...

@overload
def ior(a: _SupportsIOr[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a |= b."""
@overload
def ior(a: _SupportsOr[_T_contra, _T_co], b: _T_contra, /) -> _T_co: ...
@overload
def ior(a: _T_contra, b: _SupportsROr[_T_contra, _T_co], /) -> _T_co: ...

@overload
def ipow(a: _SupportsIPow[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a **= b."""
@overload
def ipow(a: _SupportsPow[_T_contra, _T_co], b: _T_contra, /) -> _T_co: ...
@overload
def ipow(a: _T_contra, b: _SupportsRPow[_T_contra, _T_co], /) -> _T_co: ...

@overload
def irshift(a: _SupportsIRShift[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a >>= b."""
@overload
def irshift(a: _SupportsRShift[_T_contra, _T_co], b: _T_contra, /) -> _T_co: ...
@overload
def irshift(a: _T_contra, b: _SupportsRRShift[_T_contra, _T_co], /) -> _T_co: ...

@overload
def isub(a: _SupportsISub[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a -= b."""
@overload
def isub(a: SupportsSub[_T_contra, _T_co], b: _T_contra, /) -> _T_co: ...
@overload
def isub(a: _T_contra, b: SupportsRSub[_T_contra, _T_co], /) -> _T_co: ...

@overload
def itruediv(a: _SupportsITrueDiv[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a /= b."""
@overload
def itruediv(a: _SupportsTrueDiv[_T_contra, _T_co], b: _T_contra, /) -> _T_co: ...
@overload
def itruediv(a: _T_contra, b: _SupportsRTrueDiv[_T_contra, _T_co], /) -> _T_co: ...

@overload
def ixor(a: _SupportsIXOr[_T_contra, _T_co], b: _T_contra, /) -> _T_co:
    """Same as a ^= b."""
@overload
def ixor(a: _SupportsXOr[_T_contra, _T_co], b: _T_contra, /) -> _T_co: ...
@overload
def ixor(a: _T_contra, b: _SupportsRXOr[_T_contra, _T_co], /) -> _T_co: ...

if sys.version_info >= (3, 11):
    def call(obj: Callable[_P, _R], /, *args: _P.args, **kwargs: _P.kwargs) -> _R:
        """Same as obj(*args, **kwargs)."""

@overload
def _compare_digest(a: ReadableBuffer, b: ReadableBuffer, /) -> bool:
    """Return 'a == b'.

    This function uses an approach designed to prevent
    timing analysis, making it appropriate for cryptography.

    a and b must both be of the same type: either str (ASCII only),
    or any bytes-like object.

    Note: If a and b are of different lengths, or if an error occurs,
    a timing attack could theoretically reveal information about the
    types and lengths of a and b--but not their values.
    """
@overload
def _compare_digest(a: str, b: str, /) -> bool: ...

if sys.version_info >= (3, 14):
    def is_none(a: object, /) -> TypeIs[None]:
        """Same as a is None."""

    def is_not_none(a: _T | None, /) -> TypeIs[_T]:
        """Same as a is not None."""
