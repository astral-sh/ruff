# Unused call result

```toml
[environment]
python-version = "3.12"

[rules]
unused-call-result = "warn"
```

## Discarding a return value

`combine` returns a new list. Calling it without using the result leaves `items` unchanged.

```py
def combine(items: list[int], new_item: int) -> list[int]:
    return [*items, new_item]

items = [1, 2]
combine(items, 3)  # snapshot: unused-call-result
```

```snapshot
warning[unused-call-result]: Unused call result of type `list[int]`
 --> src/mdtest_snippet.py:5:1
  |
5 | combine(items, 3)  # snapshot: unused-call-result
  | ^^^^^^^^^^^^^^^^^
help: Assign the result to `_` to discard it explicitly
```

Assigning the result, even to `_`, or passing it to another function counts as a use.

```py
items = combine(items, 3)
_ = items.pop()
print(combine(items, 4))
```

## Result types

We allow discarding `None`, `Never`, and dynamic results. For a dictionary with values of type
`Any`, `pop` returns `Any`. The return type of `get` includes `None` for a missing key, so we report
its unused result.

```py
import sys
from typing import Any

def f(numbers: dict[str, int], values: dict[str, Any], unknown):
    numbers.get("key")  # error: [unused-call-result] "`int | None`"
    values.get("key")  # error: [unused-call-result] "`Any | None`"
    values.pop("key")  # ok
    print()  # ok
    unknown()  # ok
    sys.exit()  # ok
```

## Singleton results

A singleton return type tells us exactly which object a call will return. We allow discarding that
result. Both `bool` and `Literal[True] | None` leave two possibilities, so we warn for those.

```py
from typing import Literal

def finish() -> Literal[True]:
    return True

def ready() -> bool:
    return True

def try_finish() -> Literal[True] | None: ...

finish()  # ok
ready()  # error: [unused-call-result]
try_finish()  # error: [unused-call-result]
```

Type guards also return a boolean that can be either `True` or `False`.

```py
from typing import TypeGuard

def is_int(value: object) -> TypeGuard[int]:
    return isinstance(value, int)

def check(value: object):
    is_int(value)  # error: [unused-call-result]
```

## Intersections with singletons

After narrowing `items` to a list, ty infers `Any & None` for the result of `clear`. The only
possible result is still `None`, so we allow discarding it.

```py
from typing import Any

def clear_items(items: Any):
    if isinstance(items, list):
        items.clear()  # ok
```

An unknown base class can similarly give `super().__init__()` the return type `None & Unknown`.

```py
def make_child(base):
    class Child(base):
        def __init__(self):
            super().__init__()  # ok
```

The same applies to `Any & Literal[True]`.

```py
from typing import Literal

class Task:
    def finish(self) -> Literal[True]:
        return True

def finish_task(task: Any):
    if isinstance(task, Task):
        task.finish()  # ok
```

## Recursive inference

Writing `node` back into `stack` makes its inferred type depend on the previous loop iteration. ty
uses `Divergent` as a placeholder for that cycle. Ignoring the placeholder leaves `None` for
`visit`, `Unknown` for `update`, and `int` for `size`. Only the last call warrants a warning.

```py
class Node:
    def visit(self) -> None: ...
    def update(self): ...
    def size(self) -> int:
        return 1

def walk(stack: list[tuple[Node]]):
    for _ in stack:
        (node,) = stack[0]
        node.visit()  # ok
        node.update()  # ok
        node.size()  # error: [unused-call-result]
        stack[0] = (node,)
```

## Type aliases

We expand aliases before checking the result, so `NoResult | None` simplifies to `None` here. The
diagnostic for `start()` keeps the alias name `MaybeJob`. We omit the suggestion to assign to `_`
because the result might be a coroutine.

```py
from collections.abc import Coroutine
from typing import Any

type NoResult = None
type MaybeJob = Coroutine[Any, Any, int] | None

def save() -> NoResult | None: ...
def start() -> MaybeJob: ...

save()  # ok
start()  # snapshot: unused-call-result
```

```snapshot
warning[unused-call-result]: Unused call result of type `MaybeJob`
  --> src/mdtest_snippet.py:11:1
   |
11 | start()  # snapshot: unused-call-result
   | ^^^^^^^
```

## Typing directives

`reveal_type` and `assert_type` return their arguments, but their purpose is to inspect types.

```py
from typing import assert_type as check

reveal_type(1)  # revealed: Literal[1]
check(len([]), int)
```

An unrelated function with the same name still triggers the rule.

```py
def assert_type() -> int:
    return 1

assert_type()  # error: [unused-call-result]
```

## Awaited calls

For an awaited call, we check the value produced by `await`.

```py
async def fetch() -> int:
    return 1

async def save() -> None: ...
async def main():
    await fetch()  # error: [unused-call-result] "`int`"
    await save()  # ok
```

`asyncio.Event.wait` always returns `True` when it completes, so there's no need to use the result.

```py
import asyncio

async def wait_for_start(start: asyncio.Event):
    await start.wait()  # ok
```

## Discarded coroutines

Only `unused-coroutine` reports a discarded coroutine. Awaiting the call runs `save` and produces
`None`, which we can discard.

```py
async def save() -> None: ...
async def main():
    save()  # snapshot: unused-coroutine
```

```snapshot
warning[unused-coroutine]: Object of type `CoroutineType[Any, Any, None]` is not awaited
 --> src/mdtest_snippet.py:3:5
  |
3 |     save()  # snapshot: unused-coroutine
  |     ^^^^^^
help: Did you mean to `await` this expression?
  |
2 | async def main():
  -     save()  # snapshot: unused-coroutine
3 +     await save()  # snapshot: unused-coroutine
  |
note: This is an unsafe fix and may change runtime behavior
```

## Suppressing unused-coroutine

Suppressing `unused-coroutine` doesn't cause `unused-call-result` to report the same call.

```py
async def save() -> None: ...

save()  # ty: ignore[unused-coroutine]
```

## Calls that may return a coroutine

A call that can also return an integer still triggers `unused-call-result`.

```py
async def fetch() -> int:
    return 1

def run(immediate: bool):
    get = int if immediate else fetch
    get()  # error: [unused-call-result]
```

## Disabled unused-coroutine rule

```toml
[rules]
unused-call-result = "warn"
unused-coroutine = "ignore"
```

```py
async def save() -> None: ...

save()  # ok
len([])  # error: [unused-call-result]
```

## Notebook output

A notebook can display a cell's final expression if it's at the top level. Displaying a coroutine
still leaves it unawaited.

```ipynb
{
  "cells": [
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": ["len([])  # error: [unused-call-result]\n", "len([])  # ok\n"]
    },
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": ["if True:\n", "    len([])  # error: [unused-call-result]\n"]
    },
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": ["async def save() -> None: ...\n", "save()  # error: [unused-coroutine]\n"]
    }
  ],
  "metadata": {},
  "nbformat": 4,
  "nbformat_minor": 4
}
```
