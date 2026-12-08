# `cancel-scope-no-checkpoint` (`ASYNC100`)

```toml
target-version = "py315"
lint.select = ["ASYNC100"]
```

## Cancellation scopes

A Trio timeout without a checkpoint is reported. A body that awaits is accepted.

```py
import anyio
import asyncio
import trio
from contextlib import nullcontext

async def func():
    # snapshot: cancel-scope-no-checkpoint
    with trio.fail_after():
        ...

async def func():
    with trio.fail_at():
        await ...
```

```snapshot
error[ASYNC100]: A `with trio.fail_after(...):` context does not contain any `await` statements. This makes it pointless, as the timeout can only be triggered by a checkpoint.
 --> src/mdtest_snippet.py:8:5
  |
8 | /     with trio.fail_after():
9 | |         ...
  | |___________^
```

The same distinction applies to `move_on_after` and `move_at`.

```py
async def func():
    # snapshot: cancel-scope-no-checkpoint
    with trio.move_on_after():
        ...

async def func():
    with trio.move_at():
        await ...
```

```snapshot
error[ASYNC100]: A `with trio.move_on_after(...):` context does not contain any `await` statements. This makes it pointless, as the timeout can only be triggered by a checkpoint.
  --> src/mdtest_snippet.py:16:5
   |
16 | /     with trio.move_on_after():
17 | |         ...
   | |___________^
```

An async context manager, async iteration, or async comprehension supplies a checkpoint.

```py
async def func():
    with trio.move_at():
        async with trio.open_nursery():
            ...

async def func():
    with trio.move_at():
        async for x in ...:
            ...

async def main():
    async with asyncio.timeout(7):
        print({i async for i in long_running_range()})
```

AnyIO cancellation scopes are checked too.

```py
async def func():
    # snapshot: cancel-scope-no-checkpoint
    with anyio.move_on_after(delay=0.2):
        ...

async def func():
    # snapshot: cancel-scope-no-checkpoint
    with anyio.fail_after():
        ...

async def func():
    # snapshot: cancel-scope-no-checkpoint
    with anyio.CancelScope():
        ...
```

```snapshot
error[ASYNC100]: A `with anyio.move_on_after(...):` context does not contain any `await` statements. This makes it pointless, as the timeout can only be triggered by a checkpoint.
  --> src/mdtest_snippet.py:37:5
   |
37 | /     with anyio.move_on_after(delay=0.2):
38 | |         ...
   | |___________^


error[ASYNC100]: A `with anyio.fail_after(...):` context does not contain any `await` statements. This makes it pointless, as the timeout can only be triggered by a checkpoint.
  --> src/mdtest_snippet.py:42:5
   |
42 | /     with anyio.fail_after():
43 | |         ...
   | |___________^


error[ASYNC100]: A `with anyio.CancelScope(...):` context does not contain any `await` statements. This makes it pointless, as the timeout can only be triggered by a checkpoint.
  --> src/mdtest_snippet.py:47:5
   |
47 | /     with anyio.CancelScope():
48 | |         ...
   | |___________^
```

A cancellation scope is still reported when it shares a `with` statement with another context
manager.

```py
async def func():
    # snapshot: cancel-scope-no-checkpoint
    with anyio.CancelScope(), nullcontext():
        ...

async def func():
    # error: 5 [cancel-scope-no-checkpoint] "A `with anyio.CancelScope(...):` context does not contain any `await` statements. This makes it pointless, as the timeout can only be triggered by a checkpoint."
    with nullcontext(), anyio.CancelScope():
        ...
```

```snapshot
error[ASYNC100]: A `with anyio.CancelScope(...):` context does not contain any `await` statements. This makes it pointless, as the timeout can only be triggered by a checkpoint.
  --> src/mdtest_snippet.py:51:5
   |
51 | /     with anyio.CancelScope(), nullcontext():
52 | |         ...
   | |___________^
```

Asyncio timeout and deadline contexts also require checkpoints.

```py
async def func():
    # snapshot: cancel-scope-no-checkpoint
    async with asyncio.timeout(delay=0.2):
        ...

async def func():
    # snapshot: cancel-scope-no-checkpoint
    async with asyncio.timeout_at(when=0.2):
        ...
```

```snapshot
error[ASYNC100]: A `with asyncio.timeout(...):` context does not contain any `await` statements. This makes it pointless, as the timeout can only be triggered by a checkpoint.
  --> src/mdtest_snippet.py:60:5
   |
60 | /     async with asyncio.timeout(delay=0.2):
61 | |         ...
   | |___________^


error[ASYNC100]: A `with asyncio.timeout_at(...):` context does not contain any `await` statements. This makes it pointless, as the timeout can only be triggered by a checkpoint.
  --> src/mdtest_snippet.py:65:5
   |
65 | /     async with asyncio.timeout_at(when=0.2):
66 | |         ...
   | |___________^
```

A task group can supply a checkpoint. In a combined statement, a later timeout without one is still
reported.

```py
async def func():
    async with asyncio.timeout(delay=0.2), asyncio.TaskGroup():
        ...

async def func():
    # snapshot: cancel-scope-no-checkpoint
    async with asyncio.timeout(delay=0.2), asyncio.TaskGroup(), asyncio.timeout(delay=0.2):
        ...

async def func():
    async with asyncio.timeout(delay=0.2), asyncio.TaskGroup(), asyncio.timeout(delay=0.2), asyncio.TaskGroup():
        ...

async def func():
    # error: 5 [cancel-scope-no-checkpoint] "A `with asyncio.timeout(...):` context does not contain any `await` statements. This makes it pointless, as the timeout can only be triggered by a checkpoint."
    async with asyncio.timeout(delay=0.2), asyncio.timeout(delay=0.2):
        ...
```

```snapshot
error[ASYNC100]: A `with asyncio.timeout(...):` context does not contain any `await` statements. This makes it pointless, as the timeout can only be triggered by a checkpoint.
  --> src/mdtest_snippet.py:73:5
   |
73 | /     async with asyncio.timeout(delay=0.2), asyncio.TaskGroup(), asyncio.timeout(delay=0.2):
74 | |         ...
   | |___________^
```

A yielded value may let the caller reach a checkpoint, so a body containing a yield is accepted even
if only one branch yields.

```py
async def foo():
    with trio.fail_after(1):
        yield

async def foo(): # even if only one branch contains a yield, we skip the lint
    with trio.fail_after(1):
        if something:
            ...
        else:
            yield
```

That includes an async context manager that yields to its caller.

```py
@asynccontextmanager
async def good_code():
    with anyio.fail_after(10):
        # There's no await keyword here, but we presume that there
        # will be in the caller we yield to, so this is safe.
        yield

```
