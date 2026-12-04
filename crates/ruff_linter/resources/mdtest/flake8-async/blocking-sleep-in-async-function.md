# `blocking-sleep-in-async-function` (`ASYNC251`)

```toml
target-version = "py315"
lint.select = ["ASYNC251"]
```

## Blocking sleep

`time.sleep` blocks an async function. The synchronous use and the nonblocking `asyncio.sleep` call
are accepted.

```py
import time
import asyncio

async def func():
    time.sleep(1)  # snapshot: blocking-sleep-in-async-function

def func():
    time.sleep(1)  # OK

async def func():
    asyncio.sleep(1)  # OK

```

```snapshot
error[ASYNC251]: Async functions should not call `time.sleep`
 --> src/mdtest_snippet.py:5:5
  |
5 |     time.sleep(1)  # snapshot: blocking-sleep-in-async-function
  |     ^^^^^^^^^^
```
