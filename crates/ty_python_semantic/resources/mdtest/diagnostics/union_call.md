# Calling a union of function types

```toml
[environment]
python-version = "3.12"
```

## A smaller scale example

```py
def f1() -> int:
    return 0

def f2(name: str) -> int:
    return 0

def _(flag: bool):
    if flag:
        f = f1
    else:
        f = f2
    # snapshot: too-many-positional-arguments
    # snapshot: invalid-argument-type
    x = f(3)
```

```snapshot
error[invalid-argument-type]: Argument to function `f2` is incorrect
  --> src/mdtest_snippet.py:14:11
   |
14 |     x = f(3)
   |           ^ Expected `str`, found `Literal[3]`
info: Function defined here
 --> src/mdtest_snippet.py:4:5
  |
4 | def f2(name: str) -> int:
  |     ^^ --------- Parameter declared here
info: Union variant `def f2(name: str) -> int` is incompatible with this call site
info: Attempted to call union type `(def f1() -> int) | (def f2(name: str) -> int)`


error[too-many-positional-arguments]: Too many positional arguments to function `f1`: expected 0, got 1
  --> src/mdtest_snippet.py:14:11
   |
14 |     x = f(3)
   |           ^
info: Union variant `def f1() -> int` is incompatible with this call site
info: Attempted to call union type `(def f1() -> int) | (def f2(name: str) -> int)`
```

## Multiple variants but only one is invalid

This test in particular demonstrates some of the smarts of this diagnostic. Namely, since only one
variant is invalid, additional context specific to that variant is added to the diagnostic output.
(If more than one variant is invalid, then this additional context is elided to avoid overwhelming
the end user.)

```py
def f1(a: int) -> int:
    return 0

def f2(name: str) -> int:
    return 0

def _(flag: bool):
    if flag:
        f = f1
    else:
        f = f2
    # snapshot: invalid-argument-type
    x = f(3)
```

```snapshot
error[invalid-argument-type]: Argument to function `f2` is incorrect
  --> src/mdtest_snippet.py:13:11
   |
13 |     x = f(3)
   |           ^ Expected `str`, found `Literal[3]`
info: Function defined here
 --> src/mdtest_snippet.py:4:5
  |
4 | def f2(name: str) -> int:
  |     ^^ --------- Parameter declared here
info: Union variant `def f2(name: str) -> int` is incompatible with this call site
info: Attempted to call union type `(def f1(a: int) -> int) | (def f2(name: str) -> int)`
```

## Try to cover all possible reasons

These tests is likely to become stale over time, but this was added when the union-specific
diagnostic was initially created. In each test, we try to cover as much as we can. This is mostly
just ensuring that we get test coverage for each of the possible diagnostic messages.

### Cover non-keyword related reasons

```py
from inspect import getattr_static
from typing import overload

def f1() -> int:
    return 0

def f2(name: str) -> int:
    return 0

def f3(a: int, b: int) -> int:
    return 0

def f4[T: str](x: T) -> int:
    return 0

@overload
def f5() -> None: ...
@overload
def f5(x: str) -> str: ...
def f5(x: str | None = None) -> str | None:
    return x

@overload
def f6() -> None: ...
@overload
def f6(x: str, y: str) -> str: ...
def f6(x: str | None = None, y: str | None = None) -> str | None:
    return x + y if x is not None and y is not None else None

def _(n: int):
    class PossiblyNotCallable:
        if n == 0:
            def __call__(self) -> int:
                return 0

    if n == 0:
        f = f1
    elif n == 1:
        f = f2
    elif n == 2:
        f = f3
    elif n == 3:
        f = f4
    elif n == 4:
        f = 5
    elif n == 5:
        f = f5
    elif n == 6:
        f = f6
    else:
        f = PossiblyNotCallable()
    # snapshot: too-many-positional-arguments
    # snapshot: invalid-argument-type
    # snapshot: missing-argument
    # snapshot: invalid-argument-type
    # snapshot: invalid-argument-type
    # snapshot: no-matching-overload
    # snapshot: not-callable
    # snapshot: not-callable
    x = f(3)
```

```snapshot
error[missing-argument]: No argument provided for required parameter `b` of function `f3`
  --> src/mdtest_snippet.py:60:9
   |
60 |     x = f(3)
   |         ^^^^
info: Union variant `def f3(a: int, b: int) -> int` is incompatible with this call site
info: Attempted to call union type `(def f1() -> int) | (def f2(name: str) -> int) | (def f3(a: int, b: int) -> int) | ... omitted 5 union elements`


error[no-matching-overload]: No overload of function `f6` matches arguments
  --> src/mdtest_snippet.py:60:9
   |
60 |     x = f(3)
   |         ^^^^
info: First overload defined here
  --> src/mdtest_snippet.py:23:1
   |
23 | / @overload
24 | | def f6() -> None: ...
   | |_____________________^ First overload defined here
info: Possible overloads for function `f6`:
info:   () -> None
info:   (x: str, y: str) -> str
info: Overload implementation defined here
  --> src/mdtest_snippet.py:27:5
   |
27 | def f6(x: str | None = None, y: str | None = None) -> str | None:
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
info: Union variant `Overload[() -> None, (x: str, y: str) -> str]` is incompatible with this call site
info: Attempted to call union type `(def f1() -> int) | (def f2(name: str) -> int) | (def f3(a: int, b: int) -> int) | ... omitted 5 union elements`


error[not-callable]: Object of type `Literal[5]` is not callable
  --> src/mdtest_snippet.py:60:9
   |
60 |     x = f(3)
   |         ^^^^
info: Union variant `Literal[5]` is incompatible with this call site
info: Attempted to call union type `(def f1() -> int) | (def f2(name: str) -> int) | (def f3(a: int, b: int) -> int) | ... omitted 5 union elements`


error[not-callable]: Object of type `PossiblyNotCallable` is not callable (possibly missing `__call__` method)
  --> src/mdtest_snippet.py:60:9
   |
60 |     x = f(3)
   |         ^^^^
info: Union variant `PossiblyNotCallable` is incompatible with this call site
info: Attempted to call union type `(def f1() -> int) | (def f2(name: str) -> int) | (def f3(a: int, b: int) -> int) | ... omitted 5 union elements`


error[invalid-argument-type]: Argument to function `f2` is incorrect
  --> src/mdtest_snippet.py:60:11
   |
60 |     x = f(3)
   |           ^ Expected `str`, found `Literal[3]`
info: Function defined here
 --> src/mdtest_snippet.py:7:5
  |
7 | def f2(name: str) -> int:
  |     ^^ --------- Parameter declared here
info: Union variant `def f2(name: str) -> int` is incompatible with this call site
info: Attempted to call union type `(def f1() -> int) | (def f2(name: str) -> int) | (def f3(a: int, b: int) -> int) | ... omitted 5 union elements`


error[invalid-argument-type]: Argument to function `f4` is incorrect
  --> src/mdtest_snippet.py:60:11
   |
60 |     x = f(3)
   |           ^ Argument type `Literal[3]` does not satisfy upper bound `str` of type variable `T`
info: Type variable defined here
  --> src/mdtest_snippet.py:13:8
   |
13 | def f4[T: str](x: T) -> int:
   |        ^^^^^^
info: Union variant `def f4[T](x: T) -> int` is incompatible with this call site
info: Attempted to call union type `(def f1() -> int) | (def f2(name: str) -> int) | (def f3(a: int, b: int) -> int) | ... omitted 5 union elements`


error[invalid-argument-type]: Argument to function `f5` is incorrect
  --> src/mdtest_snippet.py:60:11
   |
60 |     x = f(3)
   |           ^ Expected `str`, found `Literal[3]`
info: Matching overload defined here
  --> src/mdtest_snippet.py:19:5
   |
19 | def f5(x: str) -> str: ...
   |     ^^ ------ Parameter declared here
info: Non-matching overloads for function `f5`:
info:   () -> None
info: Union variant `Overload[() -> None, (x: str) -> str]` is incompatible with this call site
info: Attempted to call union type `(def f1() -> int) | (def f2(name: str) -> int) | (def f3(a: int, b: int) -> int) | ... omitted 5 union elements`


error[too-many-positional-arguments]: Too many positional arguments to function `f1`: expected 0, got 1
  --> src/mdtest_snippet.py:60:11
   |
60 |     x = f(3)
   |           ^
info: Union variant `def f1() -> int` is incompatible with this call site
info: Attempted to call union type `(def f1() -> int) | (def f2(name: str) -> int) | (def f3(a: int, b: int) -> int) | ... omitted 5 union elements`
```

### Cover keyword argument related reasons

```py
def any(*args, **kwargs) -> int:
    return 0

def f1(name: str) -> int:
    return 0

def _(n: int):
    if n == 0:
        f = f1
    else:
        f = any
    # snapshot: parameter-already-assigned
    # snapshot: unknown-argument
    y = f("foo", name="bar", unknown="quux")
```

```snapshot
error[parameter-already-assigned]: Multiple values provided for parameter `name` of function `f1`
  --> src/mdtest_snippet.py:14:18
   |
14 |     y = f("foo", name="bar", unknown="quux")
   |                  ^^^^^^^^^^
info: Union variant `def f1(name: str) -> int` is incompatible with this call site
info: Attempted to call union type `(def f1(name: str) -> int) | (def any(...) -> int)`


error[unknown-argument]: Argument `unknown` does not match any known parameter of function `f1`
  --> src/mdtest_snippet.py:14:30
   |
14 |     y = f("foo", name="bar", unknown="quux")
   |                              ^^^^^^^^^^^^^^
info: Union variant `def f1(name: str) -> int` is incompatible with this call site
info: Attempted to call union type `(def f1(name: str) -> int) | (def any(...) -> int)`
```

### Truncation for long unions and literals

This test demonstrates a call where the expected type is a large mixed union. The diagnostic must
therefore truncate the long expected union type to avoid overwhelming output.

```py
from typing import Literal, Union

class A: ...
class B: ...
class C: ...
class D: ...
class E: ...
class F: ...

def f1(x: Union[Literal[1, 2, 3, 4, 5, 6, 7, 8], A, B, C, D, E, F]) -> int:
    return 0

def _(n: int):
    x = n
    # snapshot: invalid-argument-type
    f1(x)
```

```snapshot
error[invalid-argument-type]: Argument to function `f1` is incorrect
  --> src/mdtest_snippet.py:16:8
   |
16 |     f1(x)
   |        ^ Expected `Literal[1, 2, 3, 4, 5, ... omitted 3 literals] | A | B | ... omitted 4 union elements`, found `int`
info: Function defined here
  --> src/mdtest_snippet.py:10:5
   |
10 | def f1(x: Union[Literal[1, 2, 3, 4, 5, 6, 7, 8], A, B, C, D, E, F]) -> int:
   |     ^^ ----------------------------------------------------------- Parameter declared here
```

### Attribute access on a typevar with multiple bounds

```py
from typing import TypeVar, Self

class A:
    def foo(self, x: int) -> Self:
        return self

class B:
    def foo(self, x: str) -> Self:
        return self

T = TypeVar("T", A, B)

def _(x: T, y: int) -> T:
    # snapshot: invalid-argument-type
    return x.foo(y)
```

```snapshot
error[invalid-argument-type]: Argument to bound method `B.foo` is incorrect
  --> src/mdtest_snippet.py:15:18
   |
15 |     return x.foo(y)
   |                  ^ Expected `str`, found `int`
info: Method defined here
 --> src/mdtest_snippet.py:8:9
  |
8 |     def foo(self, x: str) -> Self:
  |         ^^^       ------ Parameter declared here
info: Union variant `bound method T@_ when B.foo(x: str) -> T@_` is incompatible with this call site
info: Attempted to call union type `(bound method T@_ when A.foo(x: int) -> T@_) | (bound method T@_ when B.foo(x: str) -> T@_)`
```

## Union with overloaded method and incompatible variant

When calling a method on a union type where:

- One variant has the method with compatible arguments (`str.split`)
- Another variant has the method but with incompatible arguments (`bytes.split` expects `Buffer`,
    not `str`)
- Other variants don't have the method at all (contributing `Unknown` to the callable)

We should only report the specific error for the incompatible variant (`invalid-argument-type` for
`bytes.split`), not a spurious `no-matching-overload` for the compatible variant.

```py
def _(x: bytes | str | int):
    # snapshot: invalid-argument-type
    # snapshot: missing-union-attribute
    x.split(" ")
```

```snapshot
error[missing-union-attribute]: Attribute `split` is not defined on `int` in union `bytes | str | int`
 --> src/mdtest_snippet.py:4:5
  |
4 |     x.split(" ")
  |     ^^^^^^^


error[invalid-argument-type]: Argument to bound method `bytes.split` is incorrect
 --> src/mdtest_snippet.py:4:13
  |
4 |     x.split(" ")
  |             ^^^ Expected `Buffer | None`, found `Literal[" "]`
info: type `Literal[" "]` is not assignable to any element of the union `Buffer | None`
info: ├── type `Literal[" "]` is not assignable to protocol `Buffer`
info: │   └── protocol member `__buffer__` is not defined on type `Literal[" "]`
info: └── ... omitted 1 union element without additional context
info: Method defined here
    --> stdlib/builtins.pyi:1875:9
     |
1875 |     def split(self, sep: ReadableBuffer | None = None, maxsplit: SupportsIndex = -1) -> list[bytes]:
     |         ^^^^^       --------------------------------- Parameter declared here
info: Union variant `bound method bytes.split(sep: Buffer | None = None, maxsplit: SupportsIndex = -1) -> list[bytes]` is incompatible with this call site
info: Attempted to call union type `(bound method bytes.split(sep: Buffer | None = None, maxsplit: SupportsIndex = -1) -> list[bytes]) | (bound method str.split(sep: str | None = None, maxsplit: SupportsIndex = -1) -> list[str])`
```
