"""Support for template string literals (t-strings)."""

from collections.abc import Iterator
from types import GenericAlias
from typing import Any, Generic, Literal, TypeVar, final, overload

_T = TypeVar("_T")
_T_co = TypeVar("_T_co", covariant=True)

@final
class Template:  # TODO: consider making `Template` generic on `TypeVarTuple`
    """Template object"""

    @property
    def strings(self) -> tuple[str, ...]:
        """Strings"""

    @property
    def interpolations(self) -> tuple[Interpolation[object], ...]:
        """Interpolations"""

    def __new__(cls, *args: str | Interpolation[object]) -> Template: ...
    def __iter__(self) -> Iterator[str | Interpolation[object]]:
        """Implement iter(self)."""

    def __add__(self, other: Template, /) -> Template:
        """Return self+value."""

    def __class_getitem__(cls, item: Any, /) -> GenericAlias:
        """Template supports [] for generic usage"""

    @property
    def values(self) -> tuple[object, ...]:
        """Values of interpolations"""

@final
class Interpolation(Generic[_T_co]):
    """Interpolation object"""

    @property
    def value(self) -> _T_co:
        """Value"""

    @property
    def expression(self) -> str:
        """Expression"""

    @property
    def conversion(self) -> Literal["a", "r", "s"] | None:
        """Conversion"""

    @property
    def format_spec(self) -> str:
        """Format specifier"""

    __match_args__ = ("value", "expression", "conversion", "format_spec")

    def __new__(
        cls, value: _T_co, expression: str = "", conversion: Literal["a", "r", "s"] | None = None, format_spec: str = ""
    ) -> Interpolation[_T_co]: ...
    def __class_getitem__(cls, item: Any, /) -> GenericAlias:
        """Interpolations are generic over the types of their values"""

@overload
def convert(obj: _T, /, conversion: None) -> _T:
    """Convert *obj* using formatted string literal semantics."""
@overload
def convert(obj: object, /, conversion: Literal["r", "s", "a"]) -> str: ...
