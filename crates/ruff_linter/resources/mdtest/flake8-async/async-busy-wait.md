# `async-busy-wait` (`ASYNC110`)

```toml
target-version = "py315"
lint.select = ["ASYNC110"]
```

## Sleep loops

A `while` loop whose only body statement awaits a recognized Trio sleep is reported; an unawaited
call is outside this check.

```py
import trio
import anyio
import asyncio

async def func():
    # snapshot: async-busy-wait
    while True:
        await trio.sleep(10)

async def func():
    # error: 5 [async-busy-wait] "Use `trio.Event` instead of awaiting `trio.sleep` in a `while` loop"
    while True:
        await trio.sleep_until(10)

async def func():
    while True:
        trio.sleep(10)
```

```snapshot
error[ASYNC110]: Use `trio.Event` instead of awaiting `trio.sleep` in a `while` loop
 --> src/mdtest_snippet.py:7:5
  |
7 | /     while True:
8 | |         await trio.sleep(10)
  | |____________________________^
```

AnyIO sleep loops are reported in the same way.

```py
async def func():
    # snapshot: async-busy-wait
    while True:
        await anyio.sleep(10)

async def func():
    # error: 5 [async-busy-wait] "Use `anyio.Event` instead of awaiting `anyio.sleep` in a `while` loop"
    while True:
        await anyio.sleep_until(10)

async def func():
    while True:
        anyio.sleep(10)
```

```snapshot
error[ASYNC110]: Use `anyio.Event` instead of awaiting `anyio.sleep` in a `while` loop
  --> src/mdtest_snippet.py:20:5
   |
20 | /     while True:
21 | |         await anyio.sleep(10)
   | |_____________________________^
```

Asyncio sleep is checked, while an unknown `sleep_until` or an unawaited call is accepted.

```py
async def func():
    # snapshot: async-busy-wait
    while True:
        await asyncio.sleep(10)

async def func():
    while True:
        await asyncio.sleep_until(10)

async def func():
    while True:
        asyncio.sleep(10)

```

```snapshot
error[ASYNC110]: Use `asyncio.Event` instead of awaiting `asyncio.sleep` in a `while` loop
  --> src/mdtest_snippet.py:33:5
   |
33 | /     while True:
34 | |         await asyncio.sleep(10)
   | |_______________________________^
```
