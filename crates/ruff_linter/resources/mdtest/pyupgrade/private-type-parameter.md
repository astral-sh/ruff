# `private-type-parameter` (`UP049`)

```toml
target-version = "py315"
lint.select = ["UP049"]
```

## Private names in signatures and uses

PEP 695 type parameters are local to their class or function. Ruff safely removes a leading
underscore and renames matching references.

```py
# snapshot: private-type-parameter
class Generic[_T]:
    buf: list[_T]

    def append(self, t: _T):
        self.buf.append(t)
```

```snapshot
error[UP049]: Generic class uses private type parameters
 --> src/mdtest_snippet.py:2:15
  |
2 | class Generic[_T]:
  |               ^^
help: Rename type parameter to remove leading underscores
  |
1 | # snapshot: private-type-parameter
  - class Generic[_T]:
  -     buf: list[_T]
2 + class Generic[T]:
3 +     buf: list[T]
4 |
  -     def append(self, t: _T):
5 +     def append(self, t: T):
6 |         self.buf.append(t)
  |
```

The same rename applies to a generic function’s argument, result, and body.

```py
# snapshot: private-type-parameter
def second[_T](var: tuple[_T]) -> _T:
    y: _T = var[1]
    return y
```

```snapshot
error[UP049]: Generic function uses private type parameters
 --> src/mdtest_snippet.py:8:12
  |
8 | def second[_T](var: tuple[_T]) -> _T:
  |            ^^
help: Rename type parameter to remove leading underscores
   |
7  | # snapshot: private-type-parameter
   - def second[_T](var: tuple[_T]) -> _T:
   -     y: _T = var[1]
8  + def second[T](var: tuple[T]) -> T:
9  +     y: T = var[1]
10 |     return y
   |
```

Each parameter is diagnosed separately, and comments beside the parameters remain in place.

```py
def many_generics[
    # snapshot: private-type-parameter
    _T,  # first generic
    # snapshot: private-type-parameter
    _U,  # second generic
](args):
    return args
```

```snapshot
error[UP049]: Generic function uses private type parameters
  --> src/mdtest_snippet.py:13:5
   |
13 |     _T,  # first generic
   |     ^^
help: Rename type parameter to remove leading underscores
   |
12 |     # snapshot: private-type-parameter
   -     _T,  # first generic
13 +     T,  # first generic
14 |     # snapshot: private-type-parameter
   |

error[UP049]: Generic function uses private type parameters
  --> src/mdtest_snippet.py:15:5
   |
15 |     _U,  # second generic
   |     ^^
help: Rename type parameter to remove leading underscores
   |
14 |     # snapshot: private-type-parameter
   -     _U,  # second generic
15 +     U,  # second generic
16 | ](args):
   |
```

Quoted type references are renamed, but the literal string inside `Literal` is preserved.

```py
from typing import Literal, cast


# snapshot: private-type-parameter
def f[_T](v):
    cast("_T", v)
    cast("Literal['_T']")
    cast("list[_T]", v)
```

```snapshot
error[UP049]: Generic function uses private type parameters
  --> src/mdtest_snippet.py:22:7
   |
22 | def f[_T](v):
   |       ^^
help: Rename type parameter to remove leading underscores
   |
21 | # snapshot: private-type-parameter
   - def f[_T](v):
   -     cast("_T", v)
22 + def f[T](v):
23 +     cast("T", v)
24 |     cast("Literal['_T']")
   -     cast("list[_T]", v)
25 +     cast("list[T]", v)
   |
```

## Bounds, defaults, variadics, and conflicts

Bounds and constraints remain unchanged while the private parameter and its uses are renamed.

```py
# snapshot: private-type-parameter
class Foo[_T: str]:
    var: _T
```

```snapshot
error[UP049]: Generic class uses private type parameters
 --> src/mdtest_snippet.py:2:11
  |
2 | class Foo[_T: str]:
  |           ^^
help: Rename type parameter to remove leading underscores
  |
1 | # snapshot: private-type-parameter
  - class Foo[_T: str]:
  -     var: _T
2 + class Foo[T: str]:
3 +     var: T
4 | # snapshot: private-type-parameter
  |
```

```py
# snapshot: private-type-parameter
class Foo[_T: (str, bytes)]:
    var: _T
```

```snapshot
error[UP049]: Generic class uses private type parameters
 --> src/mdtest_snippet.py:5:11
  |
5 | class Foo[_T: (str, bytes)]:
  |           ^^
help: Rename type parameter to remove leading underscores
  |
4 | # snapshot: private-type-parameter
  - class Foo[_T: (str, bytes)]:
  -     var: _T
5 + class Foo[T: (str, bytes)]:
6 +     var: T
7 | # snapshot: private-type-parameter
  |
```

A default type is preserved as well.

```py
# snapshot: private-type-parameter
class Foo[_T = int]:
    var: _T
```

```snapshot
error[UP049]: Generic class uses private type parameters
 --> src/mdtest_snippet.py:8:11
  |
8 | class Foo[_T = int]:
  |           ^^
help: Rename type parameter to remove leading underscores
   |
7  | # snapshot: private-type-parameter
   - class Foo[_T = int]:
   -     var: _T
8  + class Foo[T = int]:
9  +     var: T
10 | # snapshot: private-type-parameter
   |
```

Variadic tuple parameters retain their `*` marker.

```py
# snapshot: private-type-parameter
class Foo[*_Ts]:
    var: tuple[*_Ts]
```

```snapshot
error[UP049]: Generic class uses private type parameters
  --> src/mdtest_snippet.py:11:12
   |
11 | class Foo[*_Ts]:
   |            ^^^
help: Rename type parameter to remove leading underscores
   |
10 | # snapshot: private-type-parameter
   - class Foo[*_Ts]:
   -     var: tuple[*_Ts]
11 + class Foo[*Ts]:
12 +     var: tuple[*Ts]
13 | # snapshot: private-type-parameter
   |
```

A `ParamSpec` retains its `**` marker.

```py
# snapshot: private-type-parameter
class C[**_P]:
    var: _P
```

```snapshot
error[UP049]: Generic class uses private type parameters
  --> src/mdtest_snippet.py:14:11
   |
14 | class C[**_P]:
   |           ^^
help: Rename type parameter to remove leading underscores
   |
13 | # snapshot: private-type-parameter
   - class C[**_P]:
   -     var: _P
14 + class C[**P]:
15 +     var: P
16 | from typing import Callable
   |
```

Each distinct parameter in a combined declaration has its own rename and reference edits.

```py
from typing import Callable


# snapshot: private-type-parameter
# snapshot: private-type-parameter
# snapshot: private-type-parameter
# snapshot: private-type-parameter
# snapshot: private-type-parameter
class Everything[_T, _U: str, _V: (int, float), *_W, **_X]:
    @staticmethod
    def transform(t: _T, u: _U, v: _V) -> tuple[*_W] | Callable[_X, _T] | None:
        return None
```

```snapshot
error[UP049]: Generic class uses private type parameters
  --> src/mdtest_snippet.py:24:18
   |
24 | class Everything[_T, _U: str, _V: (int, float), *_W, **_X]:
   |                  ^^
help: Rename type parameter to remove leading underscores
   |
23 | # snapshot: private-type-parameter
   - class Everything[_T, _U: str, _V: (int, float), *_W, **_X]:
24 + class Everything[T, _U: str, _V: (int, float), *_W, **_X]:
25 |     @staticmethod
   -     def transform(t: _T, u: _U, v: _V) -> tuple[*_W] | Callable[_X, _T] | None:
26 +     def transform(t: T, u: _U, v: _V) -> tuple[*_W] | Callable[_X, T] | None:
27 |         return None
   |

error[UP049]: Generic class uses private type parameters
  --> src/mdtest_snippet.py:24:22
   |
24 | class Everything[_T, _U: str, _V: (int, float), *_W, **_X]:
   |                      ^^
help: Rename type parameter to remove leading underscores
   |
23 | # snapshot: private-type-parameter
   - class Everything[_T, _U: str, _V: (int, float), *_W, **_X]:
24 + class Everything[_T, U: str, _V: (int, float), *_W, **_X]:
25 |     @staticmethod
   -     def transform(t: _T, u: _U, v: _V) -> tuple[*_W] | Callable[_X, _T] | None:
26 +     def transform(t: _T, u: U, v: _V) -> tuple[*_W] | Callable[_X, _T] | None:
27 |         return None
   |

error[UP049]: Generic class uses private type parameters
  --> src/mdtest_snippet.py:24:31
   |
24 | class Everything[_T, _U: str, _V: (int, float), *_W, **_X]:
   |                               ^^
help: Rename type parameter to remove leading underscores
   |
23 | # snapshot: private-type-parameter
   - class Everything[_T, _U: str, _V: (int, float), *_W, **_X]:
24 + class Everything[_T, _U: str, V: (int, float), *_W, **_X]:
25 |     @staticmethod
   -     def transform(t: _T, u: _U, v: _V) -> tuple[*_W] | Callable[_X, _T] | None:
26 +     def transform(t: _T, u: _U, v: V) -> tuple[*_W] | Callable[_X, _T] | None:
27 |         return None
   |

error[UP049]: Generic class uses private type parameters
  --> src/mdtest_snippet.py:24:50
   |
24 | class Everything[_T, _U: str, _V: (int, float), *_W, **_X]:
   |                                                  ^^
help: Rename type parameter to remove leading underscores
   |
23 | # snapshot: private-type-parameter
   - class Everything[_T, _U: str, _V: (int, float), *_W, **_X]:
24 + class Everything[_T, _U: str, _V: (int, float), *W, **_X]:
25 |     @staticmethod
   -     def transform(t: _T, u: _U, v: _V) -> tuple[*_W] | Callable[_X, _T] | None:
26 +     def transform(t: _T, u: _U, v: _V) -> tuple[*W] | Callable[_X, _T] | None:
27 |         return None
   |

error[UP049]: Generic class uses private type parameters
  --> src/mdtest_snippet.py:24:56
   |
24 | class Everything[_T, _U: str, _V: (int, float), *_W, **_X]:
   |                                                        ^^
help: Rename type parameter to remove leading underscores
   |
23 | # snapshot: private-type-parameter
   - class Everything[_T, _U: str, _V: (int, float), *_W, **_X]:
24 + class Everything[_T, _U: str, _V: (int, float), *_W, **X]:
25 |     @staticmethod
   -     def transform(t: _T, u: _U, v: _V) -> tuple[*_W] | Callable[_X, _T] | None:
26 +     def transform(t: _T, u: _U, v: _V) -> tuple[*_W] | Callable[X, _T] | None:
27 |         return None
   |
```

A name that would become a keyword is reported without a fix.

```py
# snapshot: private-type-parameter
class F[_async]: ...
```

```snapshot
error[UP049]: Generic class uses private type parameters
  --> src/mdtest_snippet.py:29:9
   |
29 | class F[_async]: ...
   |         ^^^^^^
help: Rename type parameter to remove leading underscores
```

A conflicting name visible from the enclosing scope also prevents the fix.

```py
def f():
    type X = int

    # snapshot: private-type-parameter
    class ScopeConflict[_X]:
        var: _X
        x: X
```

```snapshot
error[UP049]: Generic class uses private type parameters
  --> src/mdtest_snippet.py:34:25
   |
34 |     class ScopeConflict[_X]:
   |                         ^^
help: Rename type parameter to remove leading underscores
```

Names made entirely of underscores, or ending in an underscore, are not reported.

```py
def f[_](x: _) -> _: ...
def g[__](x: __) -> __: ...
def h[_T_](x: _T_) -> _T_: ...
def i[__T__](x: __T__) -> __T__: ...
```

## Invalid private names and name collisions

Ruff reports a private name that cannot become a valid type parameter, or that would collide
with an existing parameter, without a fix.

```py
from typing import cast, Literal


# snapshot: private-type-parameter
class C[_0]: ...
```

```snapshot
error[UP049]: Generic class uses private type parameters
 --> src/mdtest_snippet.py:5:9
  |
5 | class C[_0]: ...
  |         ^^
help: Rename type parameter to remove leading underscores
```

Both parameter orders are checked for collisions.

```py
# snapshot: private-type-parameter
class C[T, _T]: ...


# snapshot: private-type-parameter
class C[_T, T]: ...
```

```snapshot
error[UP049]: Generic class uses private type parameters
 --> src/mdtest_snippet.py:7:12
  |
7 | class C[T, _T]: ...
  |            ^^
help: Rename type parameter to remove leading underscores

error[UP049]: Generic class uses private type parameters
  --> src/mdtest_snippet.py:11:9
   |
11 | class C[_T, T]: ...
   |         ^^
help: Rename type parameter to remove leading underscores
```

A quoted annotation inside `cast` may contain escaped single quotes.

<!-- fmt:off -->

```py
# snapshot: private-type-parameter
class C[_T]:
    v = cast('Literal[\'foo\'] | _T', ...)


```

```snapshot
error[UP049]: Generic class uses private type parameters
  --> src/mdtest_snippet.py:13:9
   |
13 | class C[_T]:
   |         ^^
help: Rename type parameter to remove leading underscores
   |
12 | # snapshot: private-type-parameter
   - class C[_T]:
   -     v = cast('Literal[\'foo\'] | _T', ...)
13 + class C[T]:
14 +     v = cast(T, ...)
15 |
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

<!-- fmt:on -->

A method type parameter cannot be renamed to a name visible in the enclosing class.

<!-- fmt:off -->

```py
class C[T]:
    # snapshot: private-type-parameter
    def f[_T](self):  # No fix, collides with `T` from outer scope
        v1 = cast(_T, ...)
        v2 = cast('_T', ...)


```

```snapshot
error[UP049]: Generic function uses private type parameters
  --> src/mdtest_snippet.py:19:11
   |
19 |     def f[_T](self):  # No fix, collides with `T` from outer scope
   |           ^^
help: Rename type parameter to remove leading underscores
```

<!-- fmt:on -->

Class variables and nested type parameters also prevent a conflicting rename.

<!-- fmt:off -->

```py
# snapshot: private-type-parameter
class C[_T]:
    T = 42

    v1 = cast(_T, ...)
    v2 = cast('_T', ...)


# snapshot: private-type-parameter
class C[_T]:
    def f[T](self):
        v1 = cast(_T, ...)
        v2 = cast('_T', ...)
```

```snapshot
error[UP049]: Generic class uses private type parameters
  --> src/mdtest_snippet.py:25:9
   |
25 | class C[_T]:
   |         ^^
help: Rename type parameter to remove leading underscores

error[UP049]: Generic class uses private type parameters
  --> src/mdtest_snippet.py:33:9
   |
33 | class C[_T]:
   |         ^^
help: Rename type parameter to remove leading underscores
```

<!-- fmt:on -->

## Escaped quoted references

Renaming the type parameter also updates quoted references whose private name uses an escape sequence.

<!-- fmt:off -->

```py
from typing import cast, Literal


# snapshot: private-type-parameter
class C[_T]:
    v1 = cast(_T, ...)
    v2 = cast('_T', ...)
    v3 = cast("\u005fT", ...)

    def _(self):
        v1 = cast(_T, ...)
        v2 = cast('_T', ...)
        v3 = cast("\u005fT", ...)
```

```snapshot
error[UP049]: Generic class uses private type parameters
 --> src/mdtest_snippet.py:5:9
  |
5 | class C[_T]:
  |         ^^
help: Rename type parameter to remove leading underscores
   |
4  | # snapshot: private-type-parameter
   - class C[_T]:
   -     v1 = cast(_T, ...)
   -     v2 = cast('_T', ...)
   -     v3 = cast("\u005fT", ...)
5  + class C[T]:
6  +     v1 = cast(T, ...)
7  +     v2 = cast('T', ...)
8  +     v3 = cast(T, ...)
9  |
10 |     def _(self):
   -         v1 = cast(_T, ...)
   -         v2 = cast('_T', ...)
   -         v3 = cast("\u005fT", ...)
11 +         v1 = cast(T, ...)
12 +         v2 = cast('T', ...)
13 +         v3 = cast(T, ...)
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

<!-- fmt:on -->

## Shadowing a module-level type variable

PEP 695 type parameters shadow module-level bindings of the same name. That remains true when
annotations are quoted or deferred, so renaming `_T` to `T` must also update those uses. See
[#21004](https://github.com/astral-sh/ruff/issues/21004).

### Immediate annotations on Python 3.13

```toml
target-version = "py313"
lint.select = ["UP049"]
```

On Python 3.13, annotations in a `.py` file are evaluated immediately, so `_T` already resolves to
the type parameter.

```py
from typing import TypeVar

_T = TypeVar("_T")


# snapshot: private-type-parameter
def immediate[_T](x: _T) -> _T:
    return x
```

```snapshot
error[UP049]: Generic function uses private type parameters
 --> src/mdtest_snippet.py:7:15
  |
7 | def immediate[_T](x: _T) -> _T:
  |               ^^
help: Rename type parameter to remove leading underscores
  |
6 | # snapshot: private-type-parameter
  - def immediate[_T](x: _T) -> _T:
7 + def immediate[T](x: T) -> T:
8 |     return x
  |
```

### Quoted annotations

Quoted annotations are forward references even on Python 3.13. The type parameter still shadows the
module-level `TypeVar`.

```py
from typing import TypeVar

_T = TypeVar("_T")


# snapshot: private-type-parameter
def quoted[_T](x: "_T") -> "_T":
    return x
```

```snapshot
error[UP049]: Generic function uses private type parameters
 --> src/mdtest_snippet.py:7:12
  |
7 | def quoted[_T](x: "_T") -> "_T":
  |            ^^
help: Rename type parameter to remove leading underscores
  |
6 | # snapshot: private-type-parameter
  - def quoted[_T](x: "_T") -> "_T":
7 + def quoted[T](x: "T") -> "T":
8 |     return x
  |
```

### `from __future__ import annotations`

```py
from __future__ import annotations

from typing import TypeVar

_T = TypeVar("_T")


# snapshot: private-type-parameter
def future[_T](x: _T) -> _T:
    return x
```

```snapshot
error[UP049]: Generic function uses private type parameters
 --> src/mdtest_snippet.py:9:12
  |
9 | def future[_T](x: _T) -> _T:
  |            ^^
help: Rename type parameter to remove leading underscores
   |
8  | # snapshot: private-type-parameter
   - def future[_T](x: _T) -> _T:
9  + def future[T](x: T) -> T:
10 |     return x
   |
```

### Stub files

```pyi
from typing import TypeVar

_T = TypeVar("_T")

def stub[_T](x: _T) -> _T: ...  # snapshot: private-type-parameter
```

```snapshot
error[UP049]: Generic function uses private type parameters
 --> src/mdtest_snippet.pyi:5:10
  |
5 | def stub[_T](x: _T) -> _T: ...  # snapshot: private-type-parameter
  |          ^^
help: Rename type parameter to remove leading underscores
  |
4 |
  - def stub[_T](x: _T) -> _T: ...  # snapshot: private-type-parameter
5 + def stub[T](x: T) -> T: ...  # snapshot: private-type-parameter
  |
```

### Python 3.14 deferred annotations

```toml
target-version = "py314"
lint.select = ["UP049"]
```

Python 3.14 defers annotation evaluation, so this is the same lookup as a stub file.

```py
from typing import TypeVar

_T = TypeVar("_T")


# snapshot: private-type-parameter
def deferred[_T](x: _T) -> _T:
    return x
```

```snapshot
error[UP049]: Generic function uses private type parameters
 --> src/mdtest_snippet.py:7:14
  |
7 | def deferred[_T](x: _T) -> _T:
  |              ^^
help: Rename type parameter to remove leading underscores
  |
6 | # snapshot: private-type-parameter
  - def deferred[_T](x: _T) -> _T:
7 + def deferred[T](x: T) -> T:
8 |     return x
  |
```

### Class type parameters in methods

A method annotation that uses a class type parameter must keep referring to that parameter after the
rename.

```pyi
from typing import TypeVar

_T = TypeVar("_T")


# snapshot: private-type-parameter
class C[_T]:
    def method(self, x: _T) -> _T: ...
```

```snapshot
error[UP049]: Generic class uses private type parameters
 --> src/mdtest_snippet.pyi:7:9
  |
7 | class C[_T]:
  |         ^^
help: Rename type parameter to remove leading underscores
  |
6 | # snapshot: private-type-parameter
  - class C[_T]:
  -     def method(self, x: _T) -> _T: ...
7 + class C[T]:
8 +     def method(self, x: T) -> T: ...
  |
```

### Nested functions

A nested function annotation can refer to an enclosing function's type parameter.

```py
from __future__ import annotations

from typing import TypeVar

_T = TypeVar("_T")


# snapshot: private-type-parameter
def outer[_T]() -> None:
    def inner(x: _T) -> _T:
        return x
```

```snapshot
error[UP049]: Generic function uses private type parameters
 --> src/mdtest_snippet.py:9:11
  |
9 | def outer[_T]() -> None:
  |           ^^
help: Rename type parameter to remove leading underscores
   |
8  | # snapshot: private-type-parameter
   - def outer[_T]() -> None:
   -     def inner(x: _T) -> _T:
9  + def outer[T]() -> None:
10 +     def inner(x: T) -> T:
11 |         return x
   |
```

### Immediate annotations on Python 3.12

```toml
target-version = "py312"
lint.select = ["UP049"]
```

```py
from typing import TypeVar

_T = TypeVar("_T")


# snapshot: private-type-parameter
def py312[_T](x: _T) -> _T:
    return x
```

```snapshot
error[UP049]: Generic function uses private type parameters
 --> src/mdtest_snippet.py:7:11
  |
7 | def py312[_T](x: _T) -> _T:
  |           ^^
help: Rename type parameter to remove leading underscores
  |
6 | # snapshot: private-type-parameter
  - def py312[_T](x: _T) -> _T:
7 + def py312[T](x: T) -> T:
8 |     return x
  |
```
