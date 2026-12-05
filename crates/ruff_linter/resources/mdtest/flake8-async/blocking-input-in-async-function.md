# `blocking-input-in-async-function` (`ASYNC250`)

```toml
target-version = "py315"
lint.select = ["ASYNC250"]
```

## User input

A builtin `input` call is accepted in a synchronous function and reported in an async function.

```py
def foo():
    k = input()  # Ok
    input("hello world")  # Ok

async def foo():
    k = input()  # snapshot: blocking-input-in-async-function
    # error: 5 [blocking-input-in-async-function] "Blocking call to `input()` in async context"
    input("hello world")
```

```snapshot
error[ASYNC250]: Blocking call to `input()` in async context
 --> src/mdtest_snippet.py:6:9
  |
6 |     k = input()  # snapshot: blocking-input-in-async-function
  |         ^^^^^
```

Qualified `builtins.input` is also reported; an unrelated object’s `input` method is accepted.

```py
import builtins

import fake

def foo():
    builtins.input("testing")  # Ok

async def foo():
    builtins.input("testing")  # snapshot: blocking-input-in-async-function
    fake.input("whatever")  # Ok
```

```snapshot
error[ASYNC250]: Blocking call to `input()` in async context
  --> src/mdtest_snippet.py:17:5
   |
17 |     builtins.input("testing")  # snapshot: blocking-input-in-async-function
   |     ^^^^^^^^^^^^^^
```

A direct call blocks the async function, while the callback passed to `asyncio.to_thread` runs on a
worker thread and is accepted.

```py
import asyncio

async def main() -> None:
    # error: 5 [blocking-input-in-async-function] "Blocking call to `input()` in async context"
    input("sync")
    await asyncio.to_thread(lambda: input("async")) # but not here

```
