# Unused coroutine

## Basic coroutine not awaited

Calling an `async def` function produces a coroutine. If that coroutine is discarded without being
awaited, ty reports an `unused-coroutine` diagnostic. Inside an asynchronous function, this
diagnostic includes an autofix that adds `await`. The fix is marked unsafe because awaiting the
coroutine executes its body and can suspend the calling function.

```py
async def fetch() -> int:
    return 42

async def fetch_complex(x) -> int:
    return 42

async def main():
    fetch()  # snapshot: unused-coroutine
    fetch_complex(lambda: None)  # error: [unused-coroutine]
```

```snapshot
warning[unused-coroutine]: Object of type `CoroutineType[Any, Any, int]` is not awaited
 --> src/mdtest_snippet.py:8:5
  |
8 |     fetch()  # snapshot: unused-coroutine
  |     ^^^^^^^
help: Did you mean to `await` this expression?
  |
7 | async def main():
  -     fetch()  # snapshot: unused-coroutine
8 +     await fetch()  # snapshot: unused-coroutine
9 |     fetch_complex(lambda: None)  # error: [unused-coroutine]
  |
note: This is an unsafe fix and may change runtime behavior
```

## Awaited coroutine is fine

```py
async def fetch() -> int:
    return 42

async def main():
    await fetch()
```

## Assigned coroutine is fine

```py
async def fetch() -> int:
    return 42

async def main():
    # TODO: ty should eventually warn about unused coroutines assigned to variables
    coro = fetch()
```

## Coroutine passed to a function

When a coroutine is passed as an argument rather than used as an expression statement, no diagnostic
should be emitted.

```py
async def fetch() -> int:
    return 42

async def main():
    print(fetch())
```

## Top-level coroutine call

The lint fires even outside of `async def`, since the coroutine is still discarded. No fix is
offered because Python modules do not allow top-level `await`.

```py
async def fetch() -> int:
    return 42

fetch()  # snapshot: unused-coroutine
```

```snapshot
warning[unused-coroutine]: Object of type `CoroutineType[Any, Any, int]` is not awaited
 --> src/mdtest_snippet.py:4:1
  |
4 | fetch()  # snapshot: unused-coroutine
  | ^^^^^^^
```

## Synchronous function nested in an asynchronous function

A synchronous function cannot use `await`, even when it is defined inside an asynchronous function.
This diagnostic therefore has no fix.

```py
async def fetch() -> int:
    return 42

async def main():
    def inner():
        fetch()  # snapshot: unused-coroutine
```

```snapshot
warning[unused-coroutine]: Object of type `CoroutineType[Any, Any, int]` is not awaited
 --> src/mdtest_snippet.py:6:9
  |
6 |         fetch()  # snapshot: unused-coroutine
  |         ^^^^^^^
```

## Class nested in an asynchronous function

A class body cannot use `await`, even when the class is defined inside an asynchronous function.
This diagnostic therefore has no fix.

```py
async def fetch() -> int:
    return 42

async def main():
    class Inner:
        fetch()  # snapshot: unused-coroutine
```

```snapshot
warning[unused-coroutine]: Object of type `CoroutineType[Any, Any, int]` is not awaited
 --> src/mdtest_snippet.py:6:9
  |
6 |         fetch()  # snapshot: unused-coroutine
  |         ^^^^^^^
```

## Coroutine variables

A fix is also offered when a coroutine variable is used as an expression statement.

```py
from types import CoroutineType
from typing import Any

async def main(value: CoroutineType[Any, Any, int]):
    value  # snapshot: unused-coroutine
```

```snapshot
warning[unused-coroutine]: Object of type `CoroutineType[Any, Any, int]` is not awaited
 --> src/mdtest_snippet.py:5:5
  |
5 |     value  # snapshot: unused-coroutine
  |     ^^^^^
help: Did you mean to `await` this expression?
  |
4 | async def main(value: CoroutineType[Any, Any, int]):
  -     value  # snapshot: unused-coroutine
5 +     await value  # snapshot: unused-coroutine
  |
note: This is an unsafe fix and may change runtime behavior
```

## Conditional expressions

When a conditional expression returns an unused coroutine, ty offers an autofix that awaits the
selected coroutine. The fix parenthesizes the expression so that `await` applies to either branch.
Existing parentheses and comments are preserved.

```py
async def fetch() -> int:
    return 42

async def main(flag: bool):
    (  # Keep the expression on multiple lines.
        fetch() if flag else fetch()  # snapshot: unused-coroutine
    )
```

```snapshot
warning[unused-coroutine]: Object of type `CoroutineType[Any, Any, int]` is not awaited
 --> src/mdtest_snippet.py:6:9
  |
6 |         fetch() if flag else fetch()  # snapshot: unused-coroutine
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Did you mean to `await` this expression?
  |
5 |     (  # Keep the expression on multiple lines.
  -         fetch() if flag else fetch()  # snapshot: unused-coroutine
6 +         await (fetch() if flag else fetch())  # snapshot: unused-coroutine
7 |     )
  |
note: This is an unsafe fix and may change runtime behavior
```

## Already-awaited expressions

Awaiting a coroutine can return another coroutine that is then discarded. In this case, ty reports
`unused-coroutine` and offers an autofix that awaits the returned coroutine. The fix parenthesizes
the existing `await` expression before adding the second `await`.

```py
from types import CoroutineType
from typing import Any

async def fetch() -> CoroutineType[Any, Any, int]:
    raise NotImplementedError

async def main():
    await fetch()  # snapshot: unused-coroutine
```

```snapshot
warning[unused-coroutine]: Object of type `CoroutineType[Any, Any, int]` is not awaited
 --> src/mdtest_snippet.py:8:5
  |
8 |     await fetch()  # snapshot: unused-coroutine
  |     ^^^^^^^^^^^^^
help: Did you mean to `await` this expression?
  |
7 | async def main():
  -     await fetch()  # snapshot: unused-coroutine
8 +     await (await fetch())  # snapshot: unused-coroutine
  |
note: This is an unsafe fix and may change runtime behavior
```

## Coroutine aliases

The rule also applies when the return annotation is an alias for `CoroutineType`.

```toml
[environment]
python-version = "3.13"
```

```py
from types import CoroutineType
from typing import Any

LegacyJob = CoroutineType[Any, Any, int]
type Job = CoroutineType[Any, Any, int]
type Result[T] = CoroutineType[Any, Any, T]

async def work() -> int:
    return 1

def direct() -> LegacyJob:
    return work()

def start() -> Job:
    return work()

def load() -> Result[int]:
    return work()

direct()  # error: [unused-coroutine]
start()  # error: [unused-coroutine]
load()  # error: [unused-coroutine]
```

The result of `batch` might be a list, so we can't assume it's a coroutine.

```py
type Jobs = Job | list[Jobs]

def batch() -> Jobs:
    return []

batch()  # ok
```

## Expressions typed as `Coroutine`

The rule recognizes both `collections.abc.Coroutine` and `typing.Coroutine`, including aliases.

```toml
[environment]
python-version = "3.13"
```

```py
import typing
from collections.abc import Coroutine
from typing import Any

type Job[T] = Coroutine[Any, Any, T]

def check(a: Coroutine[Any, Any, int], b: typing.Coroutine[str, bytes, int], job: Job[int]):
    a  # error: [unused-coroutine]
    b  # error: [unused-coroutine]
    job  # error: [unused-coroutine]
```

## Explicit subclasses of `Coroutine`

The rule recognizes classes and protocols that inherit from `Coroutine`, directly or indirectly.

```toml
[environment]
python-version = "3.13"
```

```py
from collections.abc import Coroutine
from typing import Protocol

class Request[T](Coroutine[None, None, T]): ...
class CachedRequest(Request[int]): ...
class RequestProtocol(Coroutine[None, None, int], Protocol): ...

type IntRequest = Request[int]

def get() -> IntRequest:
    raise NotImplementedError

def check(request: Request[str], cached: CachedRequest, protocol: RequestProtocol):
    request  # error: [unused-coroutine]
    cached  # error: [unused-coroutine]
    protocol  # error: [unused-coroutine]
    get()  # error: [unused-coroutine]
```

## Structural implementations of `Coroutine`

`Job` satisfies the `Coroutine` protocol without inheriting from it. The rule only flags the
discarded job when the return annotation identifies it as a coroutine.

```py
from collections.abc import Coroutine, Generator

class Job:
    def __await__(self) -> Generator[None, None, int]:
        yield
        return 1

    def send(self, value: object) -> None: ...
    def throw(self, *args: object) -> None: ...
    def close(self) -> None: ...

def start() -> Coroutine[None, None, int]:
    return Job()

Job()  # ok
start()  # error: [unused-coroutine]
```

## Other awaitables

An awaitable need not be a coroutine. In particular, tasks can run without being awaited.

```py
from asyncio import Future, Task
from collections.abc import Awaitable, Generator
from typing import Any

class CustomAwaitable:
    def __await__(self) -> Generator[Any, Any, int]:
        yield
        return 1

def check(value: Awaitable[int], future: Future[int], task: Task[int]):
    value  # ok
    future  # ok
    task  # ok
    CustomAwaitable()  # ok
```

## Union of coroutines

We report a discarded union if every member is a recognized coroutine type.

```toml
[environment]
python-version = "3.13"
```

```py
from collections.abc import Coroutine
from types import CoroutineType
from typing import Any

type Job = Coroutine[Any, Any, str]

def get_coroutine() -> CoroutineType[Any, Any, int] | CoroutineType[Any, Any, str]:
    raise NotImplementedError

async def main(job: CoroutineType[Any, Any, int] | Job):
    get_coroutine()  # error: [unused-coroutine]
    job  # error: [unused-coroutine]
```

## Union with a non-coroutine

If the result could be something other than a coroutine, we don't suggest awaiting it.

```py
from types import CoroutineType
from typing import Any

def get_maybe_coroutine() -> CoroutineType[Any, Any, int] | int:
    raise NotImplementedError

async def main(unknown: CoroutineType[Any, Any, int] | Any):
    get_maybe_coroutine()  # ok
    unknown  # ok
```

## Intersection with a coroutine

One positive member of an intersection is enough to establish that the result is a coroutine.

```py
from collections.abc import Coroutine
from types import CoroutineType
from ty_extensions import Intersection

class Foo: ...
class Bar: ...

def get_coroutine() -> Intersection[Coroutine[Foo, Foo, Foo], CoroutineType[Bar, Bar, Bar]]:
    raise NotImplementedError

async def main(job: Intersection[Foo, Coroutine[str, bytes, int]]):
    get_coroutine()  # error: [unused-coroutine]
    job  # error: [unused-coroutine]
```

## `reveal_type` and `assert_type` are not flagged

Calls to `reveal_type` and `assert_type` should not trigger this lint, even when their argument is a
coroutine.

```py
from typing_extensions import assert_type
from types import CoroutineType
from typing import Any

async def fetch() -> int:
    return 42

async def main():
    reveal_type(fetch())  # revealed: CoroutineType[Any, Any, int]
    assert_type(fetch(), CoroutineType[Any, Any, int])
```

## Non-coroutine expression statement

Regular non-coroutine expression statements should not trigger this lint.

```py
def compute() -> int:
    return 42

def main():
    compute()
```

## Dynamic and bottom types

Neither a dynamic type nor `Never` establishes that the expression produces a coroutine.

```toml
[environment]
python-version = "3.13"
```

```py
from typing import Any, Never

type Bottom = Never

def check(value: Any, unknown, bottom: Never, alias: Bottom):
    value  # ok
    unknown  # ok
    bottom  # ok
    alias  # ok
```

## Notebook cells

Notebook cells allow top-level `await`, so ty can offer an `await` autofix for unused coroutines at
module scope.

```toml
[environment]
python-version = "3.13"
```

```ipynb
{
  "cells": [
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": [
        "async def fetch() -> int:\n",
        "    return 42\n",
        "\n",
        "fetch()  # snapshot: unused-coroutine\n"
      ]
    },
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": [
        "from types import CoroutineType\n",
        "from typing import Any\n",
        "type Job = CoroutineType[Any, Any, int]\n",
        "def start() -> Job:\n",
        "    return fetch()\n",
        "start()  # error: [unused-coroutine]\n"
      ]
    }
  ],
  "metadata": {},
  "nbformat": 4,
  "nbformat_minor": 4
}
```

```snapshot
warning[unused-coroutine]: Object of type `CoroutineType[Any, Any, int]` is not awaited
 --> src/mdtest_snippet.ipynb:cell 1:4:1
  |
4 | fetch()  # snapshot: unused-coroutine
  | ^^^^^^^
help: Did you mean to `await` this expression?
 ::: cell 1
  |
3 |
  - fetch()  # snapshot: unused-coroutine
4 + await fetch()  # snapshot: unused-coroutine
5 |
  |
note: This is an unsafe fix and may change runtime behavior
```
