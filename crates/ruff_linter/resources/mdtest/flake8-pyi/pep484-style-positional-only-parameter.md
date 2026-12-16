# `pep484-style-positional-only-parameter` (`PYI063`)

```toml
target-version = "py315"
lint.select = ["PYI063"]
```

## Function parameters

PEP 484 used double-underscore names for positional-only parameters. Ruff recommends the `/`
separator from PEP 570 instead. A parameter after an ordinary positional parameter is not treated
as positional-only merely because its name starts with `__`.

```pyi
# See https://peps.python.org/pep-0484/#positional-only-arguments
# for the full details on which arguments using the older syntax should/shouldn't
# be considered positional-only arguments by type checkers.
from typing import Self

# snapshot: pep484-style-positional-only-parameter
def bad(__x: int) -> None: ...

# error: [pep484-style-positional-only-parameter]
def also_bad(__x: int, __y: str) -> None: ...

# error: [pep484-style-positional-only-parameter]
def still_bad(__x_: int) -> None: ...
def no_args() -> None: ...
def okay(__x__: int) -> None: ...

# The first argument isn't positional-only, so logically the second can't be either:
def also_okay(x: int, __y: str) -> None: ...
def fine(x: bytes, /) -> None: ...
def no_idea_why_youd_do_this(__x: int, /, __y: str) -> None: ...
def cool(_x__: int) -> None: ...
def also_cool(x__: int) -> None: ...
def unclear_from_pep_484_if_this_is_positional_or_not(__: str) -> None: ...
def _(_: int) -> None: ...
```

```snapshot
error[PYI063]: Use PEP 570 syntax for positional-only parameters
 --> src/mdtest_snippet.pyi:7:9
  |
7 | def bad(__x: int) -> None: ...
  |         ^^^
help: Add `/` to function signature
```

## Methods

The implicit receiver is handled separately from other parameters; static and class methods are
checked according to their signatures.

```pyi
class Foo:
    def bad(__self) -> None: ...
    @staticmethod
    # snapshot: pep484-style-positional-only-parameter
    def bad2(__self) -> None: ...
    # error: [pep484-style-positional-only-parameter]
    def bad3(__self, __x: int) -> None: ...
    # error: [pep484-style-positional-only-parameter]
    def still_bad(self, __x_: int) -> None: ...
    @staticmethod
    # error: [pep484-style-positional-only-parameter]
    def this_is_bad_too(__x: int) -> None: ...
    @classmethod
    # snapshot: pep484-style-positional-only-parameter
    def not_good(cls, __foo: int) -> None: ...

    # The first non-self argument isn't positional-only, so logically the second can't be either:
    def okay1(self, x: int, __y: int) -> None: ...
    # Same here:
    @staticmethod
    def okay2(x: int, __y_: int) -> None: ...
    @staticmethod
    def no_args() -> int: ...
    def okay3(__self__, __x__: int, __y: str) -> None: ...
    def okay4(self, /) -> None: ...
    def okay5(self, x: int, /) -> None: ...
    def okay6(__self, /) -> None: ...
    def cool(_self__: int) -> None: ...
    def also_cool(self__: int) -> None: ...
    def unclear_from_pep_484_if_this_is_positional_or_not(__: str) -> None: ...
    def _(_: int) -> None: ...
    @classmethod
    def fine(cls, foo: int, /) -> None: ...
```

```snapshot
error[PYI063]: Use PEP 570 syntax for positional-only parameters
 --> src/mdtest_snippet.pyi:5:14
  |
5 |     def bad2(__self) -> None: ...
  |              ^^^^^^
help: Add `/` to function signature


error[PYI063]: Use PEP 570 syntax for positional-only parameters
  --> src/mdtest_snippet.pyi:15:23
   |
15 |     def not_good(cls, __foo: int) -> None: ...
   |                       ^^^^^
help: Add `/` to function signature
```

## Metaclass constructors

`__new__` methods are checked with both common metaclass receiver spellings. Signatures already
using `/` are accepted.

```pyi
from typing import Self
```

<!-- fmt:off -->

```pyi
class Metaclass(type):
    @classmethod
    # snapshot: pep484-style-positional-only-parameter
    def __new__(mcls, __name: str, __bases: tuple[type, ...], __namespace: dict, **kwds) -> Self: ...

class Metaclass2(type):
    @classmethod
    # error: [pep484-style-positional-only-parameter]
    def __new__(metacls, __name: str, __bases: tuple[type, ...], __namespace: dict, **kwds) -> Self: ...
```

```snapshot
error[PYI063]: Use PEP 570 syntax for positional-only parameters
 --> src/mdtest_snippet.pyi:5:23
  |
5 |     def __new__(mcls, __name: str, __bases: tuple[type, ...], __namespace: dict, **kwds) -> Self: ...
  |                       ^^^^^^
help: Add `/` to function signature
```

<!-- fmt:on -->

```pyi
class GoodMetaclass(type):
    @classmethod
    def __new__(
        mcls, name: str, bases: tuple[type, ...], namespace: dict, /, **kwds
    ) -> Self: ...

class GoodMetaclass2(type):
    @classmethod
    def __new__(
        metacls, name: str, bases: tuple[type, ...], namespace: dict, /, **kwds
    ) -> Self: ...
```

An ordinary class’s `__new__` is checked too.

```pyi
class NewMethod:
    # snapshot: pep484-style-positional-only-parameter
    def __new__(cls, __name: str, __later: str) -> Self: ...
```

```snapshot
error[PYI063]: Use PEP 570 syntax for positional-only parameters
  --> src/mdtest_snippet.pyi:24:22
   |
24 |     def __new__(cls, __name: str, __later: str) -> Self: ...
   |                      ^^^^^^
help: Add `/` to function signature
```
