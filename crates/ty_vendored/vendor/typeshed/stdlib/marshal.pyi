import builtins
import sys
import types
from _typeshed import ReadableBuffer, SupportsRead, SupportsWrite
from typing import Any, Final, TypeAlias

version: Final[int]

if sys.version_info >= (3, 15):
    _MarshallableMapping: TypeAlias = dict[Any, Any] | builtins.frozendict[Any, Any]
else:
    _MarshallableMapping: TypeAlias = dict[Any, Any]

_Marshallable: TypeAlias = (
    # handled in w_complex_object() in marshal.c
    int
    | float
    | complex
    | bytes
    | str
    | tuple[_Marshallable, ...]
    | list[Any]
    | _MarshallableMapping
    | set[Any]
    | frozenset[_Marshallable]
    | types.CodeType
    | ReadableBuffer
    # handled in w_object() in marshal.c
    | type[StopIteration]
    | types.EllipsisType
    | bool
    | None
)

if sys.version_info >= (3, 15):
    def dump(value: _Marshallable, file: SupportsWrite[bytes], version: int = 6, /, *, allow_code: bool = True) -> None: ...
    def dumps(value: _Marshallable, version: int = 6, /, *, allow_code: bool = True) -> bytes: ...

elif sys.version_info >= (3, 14):
    def dump(value: _Marshallable, file: SupportsWrite[bytes], version: int = 5, /, *, allow_code: bool = True) -> None: ...
    def dumps(value: _Marshallable, version: int = 5, /, *, allow_code: bool = True) -> bytes: ...

elif sys.version_info >= (3, 13):
    def dump(value: _Marshallable, file: SupportsWrite[bytes], version: int = 4, /, *, allow_code: bool = True) -> None: ...
    def dumps(value: _Marshallable, version: int = 4, /, *, allow_code: bool = True) -> bytes: ...

else:
    def dump(value: _Marshallable, file: SupportsWrite[bytes], version: int = 4, /) -> None: ...
    def dumps(value: _Marshallable, version: int = 4, /) -> bytes: ...

if sys.version_info >= (3, 13):
    def load(file: SupportsRead[bytes], /, *, allow_code: bool = True) -> Any: ...
    def loads(bytes: ReadableBuffer, /, *, allow_code: bool = True) -> Any: ...

else:
    def load(file: SupportsRead[bytes], /) -> Any: ...
    def loads(bytes: ReadableBuffer, /) -> Any: ...
