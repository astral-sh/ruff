# Invalid await diagnostics

## Basic

This is a test showcasing a primitive case where an object is not awaitable.

```py
async def main() -> None:
    await 1  # snapshot: invalid-await
```

```snapshot
error[invalid-await]: `Literal[1]` is not awaitable
   --> src/mdtest_snippet.py:2:11
    |
  2 |     await 1  # snapshot: invalid-await
    |           ^
    |
   ::: stdlib/builtins.pyi:378:7
    |
378 | class int:
    |       --- type defined here
info: `__await__` is missing
```

## Custom type with missing `__await__`

This diagnostic also points to the class definition if available.

```py
class MissingAwait:
    pass

async def main() -> None:
    await MissingAwait()  # snapshot: invalid-await
```

```snapshot
error[invalid-await]: `MissingAwait` is not awaitable
 --> src/mdtest_snippet.py:5:11
  |
5 |     await MissingAwait()  # snapshot: invalid-await
  |           ^^^^^^^^^^^^^^
  |
 ::: src/mdtest_snippet.py:1:7
  |
1 | class MissingAwait:
  |       ------------ type defined here
info: `__await__` is missing
```

## Custom type with possibly missing `__await__`

This diagnostic also points to the method definition if available.

```py
from datetime import datetime

class PossiblyUnbound:
    if datetime.today().weekday() == 0:
        def __await__(self):
            yield

async def main() -> None:
    await PossiblyUnbound()  # snapshot: invalid-await
```

```snapshot
error[invalid-await]: `PossiblyUnbound` is not awaitable
 --> src/mdtest_snippet.py:9:11
  |
9 |     await PossiblyUnbound()  # snapshot: invalid-await
  |           ^^^^^^^^^^^^^^^^^
  |
 ::: src/mdtest_snippet.py:5:13
  |
5 |         def __await__(self):
  |             --------------- method defined here
info: `__await__` may be missing
```

## Union type where one member lacks `__await__`

```py
class Awaitable:
    def __await__(self):
        yield

class NotAwaitable: ...

async def _(x: Awaitable | NotAwaitable) -> None:
    await x  # snapshot: invalid-await
```

```snapshot
error[invalid-await]: `Awaitable | NotAwaitable` is not awaitable
 --> src/mdtest_snippet.py:8:11
  |
8 |     await x  # snapshot: invalid-await
  |           ^
  |
 ::: src/mdtest_snippet.py:2:9
  |
2 |     def __await__(self):
  |         --------------- method defined here
info: `__await__` may be missing
info: `NotAwaitable` does not implement `__await__`
```

## `__await__` definition with extra arguments

Currently, the signature of `__await__` isn't checked for conformity with the `Awaitable` protocol
directly. Instead, individual anomalies are reported, such as the following. Here, the diagnostic
reports that the object is not implicitly awaitable, while also pointing at the function parameters.

```py
class InvalidAwaitArgs:
    def __await__(self, value: int):
        yield value

async def main() -> None:
    await InvalidAwaitArgs()  # snapshot: invalid-await
```

```snapshot
error[invalid-await]: `InvalidAwaitArgs` is not awaitable
 --> src/mdtest_snippet.py:6:11
  |
6 |     await InvalidAwaitArgs()  # snapshot: invalid-await
  |           ^^^^^^^^^^^^^^^^^^
  |
 ::: src/mdtest_snippet.py:2:18
  |
2 |     def __await__(self, value: int):
  |                  ------------------ parameters here
info: `__await__` requires arguments and cannot be called implicitly
```

## Non-callable `__await__`

This diagnostic points at the binding site of `__await__` when it can be resolved statically.

```py
class NonCallableAwait:
    __await__ = 42

async def main() -> None:
    await NonCallableAwait()  # snapshot: invalid-await
```

```snapshot
error[invalid-await]: `NonCallableAwait` is not awaitable
 --> src/mdtest_snippet.py:5:11
  |
2 |     __await__ = 42
  |     --------- attribute defined here
3 |
4 | async def main() -> None:
5 |     await NonCallableAwait()  # snapshot: invalid-await
  |           ^^^^^^^^^^^^^^^^^^
info: `__await__` is not callable
```

If `__await__` is inherited from a base class, the diagnostic follows the MRO and points at the base
class's assignment — including through deeper inheritance chains.

```py
class BaseWithBadAwait:
    __await__ = 42

class IntermediateAwait(BaseWithBadAwait): ...
class DeepInheritedNonCallableAwait(IntermediateAwait): ...

async def main() -> None:
    await DeepInheritedNonCallableAwait()  # snapshot: invalid-await
```

```snapshot
error[invalid-await]: `DeepInheritedNonCallableAwait` is not awaitable
  --> src/mdtest_snippet.py:13:11
   |
13 |     await DeepInheritedNonCallableAwait()  # snapshot: invalid-await
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
  ::: src/mdtest_snippet.py:7:5
   |
 7 |     __await__ = 42
   |     --------- attribute defined here
info: `__await__` is not callable
```

When multiple union members contribute different binding sites, the diagnostic does not include a
secondary annotation. ty does not currently preserve which union member caused the call to fail, so
pointing at any one member's binding site could be misleading.

```py
class A:
    __await__ = 42

class B:
    __await__ = "hello"

x: A | B

async def main() -> None:
    await x  # snapshot: invalid-await
```

```snapshot
error[invalid-await]: `A | B` is not awaitable
  --> src/mdtest_snippet.py:23:11
   |
23 |     await x  # snapshot: invalid-await
   |           ^
info: `__await__` is not callable
```

## Non-callable `__await__` on a re-exported class

When `__await__` is defined on a class that is re-exported from another module, the diagnostic
follows the import to the attribute's binding in the source module.

`other.py`:

```py
class HasBadAwait:
    __await__ = 42
```

`main.py`:

```py
from other import HasBadAwait

async def main() -> None:
    await HasBadAwait()  # snapshot: invalid-await
```

```snapshot
error[invalid-await]: `HasBadAwait` is not awaitable
 --> src/main.py:4:11
  |
4 |     await HasBadAwait()  # snapshot: invalid-await
  |           ^^^^^^^^^^^^^
  |
 ::: src/other.py:2:5
  |
2 |     __await__ = 42
  |     --------- attribute defined here
info: `__await__` is not callable
```

## `__await__` definition with explicit invalid return type

`__await__` must return a valid iterator. This diagnostic also points to the method definition if
available.

```py
class InvalidAwaitReturn:
    def __await__(self) -> int:
        return 5

async def main() -> None:
    await InvalidAwaitReturn()  # snapshot: invalid-await
```

```snapshot
error[invalid-await]: `InvalidAwaitReturn` is not awaitable
 --> src/mdtest_snippet.py:6:11
  |
6 |     await InvalidAwaitReturn()  # snapshot: invalid-await
  |           ^^^^^^^^^^^^^^^^^^^^
  |
 ::: src/mdtest_snippet.py:2:9
  |
2 |     def __await__(self) -> int:
  |         ---------------------- method defined here
info: `__await__` returns `int`, which is not a valid iterator
```

## Invalid union return type

When multiple potential definitions of `__await__` exist, all of them must be proper in order for an
instance to be awaitable. In this specific case, no specific function definition is highlighted.

```py
import typing
from datetime import datetime

class UnawaitableUnion:
    if datetime.today().weekday() == 6:
        def __await__(self) -> typing.Generator[typing.Any, None, None]:
            yield

    else:
        def __await__(self) -> int:
            return 5

async def main() -> None:
    await UnawaitableUnion()  # snapshot: invalid-await
```

```snapshot
error[invalid-await]: `UnawaitableUnion` is not awaitable
  --> src/mdtest_snippet.py:14:11
   |
14 |     await UnawaitableUnion()  # snapshot: invalid-await
   |           ^^^^^^^^^^^^^^^^^^
info: `__await__` returns `Generator[Any, None, None] | int`, which is not a valid iterator
```
