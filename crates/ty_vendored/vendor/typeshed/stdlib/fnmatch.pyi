"""Filename matching with shell patterns.

fnmatch(FILENAME, PATTERN) matches according to the local convention.
fnmatchcase(FILENAME, PATTERN) always takes case in account.

The functions operate by translating the pattern into a regular
expression.  They cache the compiled regular expressions for speed.

The function translate(PATTERN) returns a regular expression
corresponding to PATTERN.  (It does not compile it.)
"""

import sys
from collections.abc import Iterable
from os import PathLike
from typing import AnyStr, TypeVar, overload

__all__ = ["filter", "fnmatch", "fnmatchcase", "translate"]
if sys.version_info >= (3, 14):
    __all__ += ["filterfalse"]

_PathT_str = TypeVar("_PathT_str", bound=str | PathLike[str])
_PathT_bytes = TypeVar("_PathT_bytes", bound=bytes | PathLike[bytes])
_T_str = TypeVar("_T_str", bound=str)
_T_bytes = TypeVar("_T_bytes", bound=bytes)

def fnmatch(name: AnyStr | PathLike[AnyStr], pat: AnyStr | PathLike[AnyStr]) -> bool:
    """Test whether FILENAME matches PATTERN.

    Patterns are Unix shell style:

    *       matches everything
    ?       matches any single character
    [seq]   matches any character in seq
    [!seq]  matches any char not in seq

    An initial period in FILENAME is not special.
    Both FILENAME and PATTERN are first case-normalized
    if the operating system requires it.
    If you don't want this, use fnmatchcase(FILENAME, PATTERN).
    """

def fnmatchcase(name: AnyStr, pat: AnyStr) -> bool:
    """Test whether FILENAME matches PATTERN, including case.

    This is a version of fnmatch() which doesn't case-normalize
    its arguments.
    """

if sys.platform == "win32":
    @overload
    def filter(names: Iterable[_PathT_str], pat: str | PathLike[str]) -> list[_PathT_str]:
        """Construct a list from those elements of the iterable NAMES that match PAT."""
    @overload
    def filter(names: Iterable[_PathT_bytes], pat: bytes | PathLike[bytes]) -> list[_PathT_bytes]: ...
else:
    @overload
    def filter(names: Iterable[_T_str], pat: str | PathLike[str]) -> list[_T_str]:
        """Construct a list from those elements of the iterable NAMES that match PAT."""
    @overload
    def filter(names: Iterable[_T_bytes], pat: bytes | PathLike[bytes]) -> list[_T_bytes]: ...

def translate(pat: str) -> str:
    """Translate a shell PATTERN to a regular expression.

    There is no way to quote meta-characters.
    """

if sys.version_info >= (3, 14):
    if sys.platform == "win32":
        @overload
        def filterfalse(names: Iterable[_PathT_str], pat: str | PathLike[str]) -> list[_PathT_str]:
            """Construct a list from those elements of the iterable NAMES that do not match PAT."""
        @overload
        def filterfalse(names: Iterable[_PathT_bytes], pat: bytes | PathLike[bytes]) -> list[_PathT_bytes]: ...
    else:
        @overload
        def filterfalse(names: Iterable[_T_str], pat: str | PathLike[str]) -> list[_T_str]:
            """Construct a list from those elements of the iterable NAMES that do not match PAT."""
        @overload
        def filterfalse(names: Iterable[_T_bytes], pat: bytes | PathLike[bytes]) -> list[_T_bytes]: ...
