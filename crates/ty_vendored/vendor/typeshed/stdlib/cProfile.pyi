import _lsprof
import sys
from _typeshed import StrOrBytesPath, Unused
from collections.abc import Callable, Mapping
from types import CodeType
from typing import Any, Literal, ParamSpec, TypeAlias, TypeVar
from typing_extensions import Self

__all__ = ["run", "runctx", "Profile"]

if sys.version_info >= (3, 13):
    _Sort: TypeAlias = str | int | tuple[str, ...] | tuple[Literal[-1, 0, 1, 2]]
else:
    _Sort: TypeAlias = str | int

def run(statement: str, filename: str | None = None, sort: _Sort = -1) -> None: ...
def runctx(
    statement: str, globals: dict[str, Any], locals: Mapping[str, Any], filename: str | None = None, sort: _Sort = -1
) -> None: ...

_T = TypeVar("_T")
_P = ParamSpec("_P")
_Label: TypeAlias = tuple[str, int, str]

class Profile(_lsprof.Profiler):
    stats: dict[_Label, tuple[int, int, int, int, dict[_Label, tuple[int, int, int, int]]]]  # undocumented
    def print_stats(self, sort: _Sort = -1) -> None: ...
    def dump_stats(self, file: StrOrBytesPath) -> None: ...
    def create_stats(self) -> None: ...
    def snapshot_stats(self) -> None: ...
    def run(self, cmd: str) -> Self: ...
    def runctx(self, cmd: str, globals: dict[str, Any], locals: Mapping[str, Any]) -> Self: ...
    def runcall(self, func: Callable[_P, _T], /, *args: _P.args, **kw: _P.kwargs) -> _T: ...
    def __enter__(self) -> Self: ...
    def __exit__(self, *exc_info: Unused) -> None: ...

if sys.version_info < (3, 15):
    def label(code: str | CodeType) -> _Label: ...  # undocumented
