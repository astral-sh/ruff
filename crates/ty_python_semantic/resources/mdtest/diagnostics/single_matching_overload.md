# Single matching overload

## Limited number of overloads

`overloaded.pyi`:

```pyi
from typing import overload

@overload
def f() -> None: ...
@overload
def f(x: int) -> int: ...
@overload
def f(x: int, y: int) -> int: ...
```

```py
from overloaded import f

f("a")  # snapshot: invalid-argument-type
```

```snapshot
error[invalid-argument-type]: Argument to function `f` is incorrect
 --> src/mdtest_snippet.py:3:3
  |
3 | f("a")  # snapshot: invalid-argument-type
  |   ^^^ Expected `int`, found `Literal["a"]`
info: Matching overload defined here
 --> src/overloaded.pyi:6:5
  |
6 | def f(x: int) -> int: ...
  |     ^ ------ Parameter declared here
info: Non-matching overloads for function `f`:
info:   () -> None
info:   (x: int, y: int) -> int
```

## Bound method overloads preserve original positions

When binding `Base().f`, the first overload is filtered out because its `self` parameter only
accepts `Other`. The remaining overloads keep their original source indexes so diagnostics can point
at the matching declaration and list the original non-matching overloads correctly.

```py
from typing import overload

class Other:
    pass

class Base:
    @overload
    def f(self: Other, x: bytes) -> bytes: ...  # snapshot: inconsistent-overload-implementation
    @overload
    def f(self, x: int) -> int: ...
    @overload
    def f(self, x: str, y: int) -> str: ...
    def f(
        self,
        x: bytes | int | str,
        y: int = 0,
    ) -> bytes | int | str:
        return x

Base().f("ok", "bad")  # snapshot: invalid-argument-type
```

```snapshot
error[inconsistent-overload-implementation]: Implementation does not accept all arguments of this overload
  --> src/mdtest_snippet.py:8:9
   |
 8 |     def f(self: Other, x: bytes) -> bytes: ...  # snapshot: inconsistent-overload-implementation
   |         ^
 9 |     @overload
10 |     def f(self, x: int) -> int: ...
11 |     @overload
12 |     def f(self, x: str, y: int) -> str: ...
13 |     def f(
   |         - Implementation defined here
info: Implementation signature `(self, x: bytes | int | str, y: int = 0) -> bytes | int | str` is not assignable to overload signature `(self: Other, x: bytes) -> bytes`
info: parameter `self` has an incompatible type: `Other` is not assignable to `Base`


error[invalid-argument-type]: Argument to bound method `Base.f` is incorrect
  --> src/mdtest_snippet.py:20:16
   |
20 | Base().f("ok", "bad")  # snapshot: invalid-argument-type
   |                ^^^^^ Expected `int`, found `Literal["bad"]`
info: Matching overload defined here
  --> src/mdtest_snippet.py:12:9
   |
12 |     def f(self, x: str, y: int) -> str: ...
   |         ^               ------ Parameter declared here
info: Non-matching overloads for bound method `f`:
info:   (self: Other, x: bytes) -> bytes
info:   (self, x: int) -> int
```

## Call to function with too many unmatched overloads

This has an excessive number of overloads to the point that ty will cut off the list in the
diagnostic and emit a message stating the number of omitted overloads.

`overloaded.pyi`:

```pyi
from typing import overload

@overload
def foo(a: int): ...
@overload
def foo(a: int, b: int, c: int): ...
@overload
def foo(a: str, b: int, c: int): ...
@overload
def foo(a: int, b: str, c: int): ...
@overload
def foo(a: int, b: int, c: str): ...
@overload
def foo(a: str, b: str, c: int): ...
@overload
def foo(a: int, b: str, c: str): ...
@overload
def foo(a: str, b: str, c: str): ...
@overload
def foo(a: int, b: int, c: int): ...
@overload
def foo(a: float, b: int, c: int): ...
@overload
def foo(a: int, b: float, c: int): ...
@overload
def foo(a: int, b: int, c: float): ...
@overload
def foo(a: float, b: float, c: int): ...
@overload
def foo(a: int, b: float, c: float): ...
@overload
def foo(a: float, b: float, c: float): ...
@overload
def foo(a: str, b: str, c: str): ...
@overload
def foo(a: float, b: str, c: str): ...
@overload
def foo(a: str, b: float, c: str): ...
@overload
def foo(a: str, b: str, c: float): ...
@overload
def foo(a: float, b: float, c: str): ...
@overload
def foo(a: str, b: float, c: float): ...
@overload
def foo(a: float, b: float, c: float): ...
@overload
def foo(a: list[int], b: list[int], c: list[int]): ...
@overload
def foo(a: list[str], b: list[int], c: list[int]): ...
@overload
def foo(a: list[int], b: list[str], c: list[int]): ...
@overload
def foo(a: list[int], b: list[int], c: list[str]): ...
@overload
def foo(a: list[str], b: list[str], c: list[int]): ...
@overload
def foo(a: list[int], b: list[str], c: list[str]): ...
@overload
def foo(a: list[str], b: list[str], c: list[str]): ...
@overload
def foo(a: list[int], b: list[int], c: list[int]): ...
@overload
def foo(a: list[float], b: list[int], c: list[int]): ...
@overload
def foo(a: list[int], b: list[float], c: list[int]): ...
@overload
def foo(a: list[int], b: list[int], c: list[float]): ...
@overload
def foo(a: list[float], b: list[float], c: list[int]): ...
@overload
def foo(a: list[int], b: list[float], c: list[float]): ...
@overload
def foo(a: list[float], b: list[float], c: list[float]): ...
@overload
def foo(a: list[str], b: list[str], c: list[str]): ...
@overload
def foo(a: list[float], b: list[str], c: list[str]): ...
@overload
def foo(a: list[str], b: list[float], c: list[str]): ...
@overload
def foo(a: list[str], b: list[str], c: list[float]): ...
@overload
def foo(a: list[float], b: list[float], c: list[str]): ...
@overload
def foo(a: list[str], b: list[float], c: list[float]): ...
@overload
def foo(a: list[float], b: list[float], c: list[float]): ...
@overload
def foo(a: bool, b: bool, c: bool): ...
@overload
def foo(a: str, b: bool, c: bool): ...
@overload
def foo(a: bool, b: str, c: bool): ...
@overload
def foo(a: bool, b: bool, c: str): ...
@overload
def foo(a: str, b: str, c: bool): ...
@overload
def foo(a: bool, b: str, c: str): ...
@overload
def foo(a: str, b: str, c: str): ...
@overload
def foo(a: int, b: int, c: int): ...
@overload
def foo(a: bool, b: int, c: int): ...
@overload
def foo(a: int, b: bool, c: int): ...
@overload
def foo(a: int, b: int, c: bool): ...
@overload
def foo(a: bool, b: bool, c: int): ...
@overload
def foo(a: int, b: bool, c: bool): ...
@overload
def foo(a: str, b: str, c: str): ...
@overload
def foo(a: float, b: bool, c: bool): ...
@overload
def foo(a: bool, b: float, c: bool): ...
@overload
def foo(a: bool, b: bool, c: float): ...
@overload
def foo(a: float, b: float, c: bool): ...
@overload
def foo(a: bool, b: float, c: float): ...
```

```py
from typing import overload

from overloaded import foo

foo("foo")  # snapshot: invalid-argument-type
```

```snapshot
error[invalid-argument-type]: Argument to function `foo` is incorrect
 --> src/mdtest_snippet.py:5:5
  |
5 | foo("foo")  # snapshot: invalid-argument-type
  |     ^^^^^ Expected `int`, found `Literal["foo"]`
info: Matching overload defined here
 --> src/overloaded.pyi:4:5
  |
4 | def foo(a: int): ...
  |     ^^^ ------ Parameter declared here
info: Non-matching overloads for function `foo`:
info:   (a: int, b: int, c: int) -> Unknown
info:   (a: str, b: int, c: int) -> Unknown
info:   (a: int, b: str, c: int) -> Unknown
info:   (a: int, b: int, c: str) -> Unknown
info:   (a: str, b: str, c: int) -> Unknown
info:   (a: int, b: str, c: str) -> Unknown
info:   (a: str, b: str, c: str) -> Unknown
info:   (a: int, b: int, c: int) -> Unknown
info:   (a: float, b: int, c: int) -> Unknown
info:   (a: int, b: float, c: int) -> Unknown
info:   (a: int, b: int, c: float) -> Unknown
info:   (a: float, b: float, c: int) -> Unknown
info:   (a: int, b: float, c: float) -> Unknown
info:   (a: float, b: float, c: float) -> Unknown
info:   (a: str, b: str, c: str) -> Unknown
info:   (a: float, b: str, c: str) -> Unknown
info:   (a: str, b: float, c: str) -> Unknown
info:   (a: str, b: str, c: float) -> Unknown
info:   (a: float, b: float, c: str) -> Unknown
info:   (a: str, b: float, c: float) -> Unknown
info:   (a: float, b: float, c: float) -> Unknown
info:   (a: list[int], b: list[int], c: list[int]) -> Unknown
info:   (a: list[str], b: list[int], c: list[int]) -> Unknown
info:   (a: list[int], b: list[str], c: list[int]) -> Unknown
info:   (a: list[int], b: list[int], c: list[str]) -> Unknown
info:   (a: list[str], b: list[str], c: list[int]) -> Unknown
info:   (a: list[int], b: list[str], c: list[str]) -> Unknown
info:   (a: list[str], b: list[str], c: list[str]) -> Unknown
info:   (a: list[int], b: list[int], c: list[int]) -> Unknown
info:   (a: list[float], b: list[int], c: list[int]) -> Unknown
info:   (a: list[int], b: list[float], c: list[int]) -> Unknown
info:   (a: list[int], b: list[int], c: list[float]) -> Unknown
info:   (a: list[float], b: list[float], c: list[int]) -> Unknown
info:   (a: list[int], b: list[float], c: list[float]) -> Unknown
info:   (a: list[float], b: list[float], c: list[float]) -> Unknown
info:   (a: list[str], b: list[str], c: list[str]) -> Unknown
info:   (a: list[float], b: list[str], c: list[str]) -> Unknown
info:   (a: list[str], b: list[float], c: list[str]) -> Unknown
info:   (a: list[str], b: list[str], c: list[float]) -> Unknown
info:   (a: list[float], b: list[float], c: list[str]) -> Unknown
info:   (a: list[str], b: list[float], c: list[float]) -> Unknown
info:   (a: list[float], b: list[float], c: list[float]) -> Unknown
info:   (a: bool, b: bool, c: bool) -> Unknown
info:   (a: str, b: bool, c: bool) -> Unknown
info:   (a: bool, b: str, c: bool) -> Unknown
info:   (a: bool, b: bool, c: str) -> Unknown
info:   (a: str, b: str, c: bool) -> Unknown
info:   (a: bool, b: str, c: str) -> Unknown
info:   (a: str, b: str, c: str) -> Unknown
info: ... omitted 12 overloads
```
