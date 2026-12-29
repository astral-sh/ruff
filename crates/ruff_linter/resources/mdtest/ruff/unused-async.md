# `unused-async` (`RUF029`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["RUF029"]
```

## Async functions

An `async` function is accepted when it awaits, uses an asynchronous context manager or loop, is defined on a class, or has a stub body.

```py
import time


import asyncio


async def pass_1a():  # OK: awaits a coroutine
    await asyncio.sleep(1)


async def pass_1b():  # OK: awaits a coroutine
    def foo(optional_arg=await bar()):
        pass


async def pass_2():  # OK: uses an async context manager
    async with None as i:
        pass


async def pass_3():  # OK: uses an async loop
    async for i in []:
        pass


class Foo:
    async def pass_4(self):  # OK: method of a class
        pass


def foo():
    async def pass_5():  # OK: uses an await
        await bla


async def pass_6():  # OK: just a stub
    ...
```

A function that performs only synchronous work does not need to be `async`.

```py
# snapshot: unused-async
async def fail_1a():  # RUF029
    time.sleep(1)
```

```snapshot
error[RUF029]: Function `fail_1a` is declared `async`, but doesn't `await` or use `async` features.
  --> src/mdtest_snippet.py:39:11
   |
39 | async def fail_1a():  # RUF029
   |           ^^^^^^^
```

A synchronous generator, ordinary context manager, or ordinary loop does not require `async`. An `await` inside a nested function or method does not count for the outer function.

```py
# error: 11 [unused-async] "Function `fail_1b` is declared `async`, but doesn't `await` or use `async` features."
async def fail_1b():  # RUF029: yield does not require async
    yield "hello"


# error: 11 [unused-async] "Function `fail_2` is declared `async`, but doesn't `await` or use `async` features."
async def fail_2():  # RUF029
    with None as i:
        pass


# error: 11 [unused-async] "Function `fail_3` is declared `async`, but doesn't `await` or use `async` features."
async def fail_3():  # RUF029
    for i in []:
        pass

    return foo


# error: 11 [unused-async] "Function `fail_4a` is declared `async`, but doesn't `await` or use `async` features."
async def fail_4a():  # RUF029: the /outer/ function does not await
    async def foo():
        await bla


# error: 11 [unused-async] "Function `fail_4b` is declared `async`, but doesn't `await` or use `async` features."
async def fail_4b():  # RUF029: the /outer/ function does not await
    class Foo:
        async def foo(self):
            await bla
```

An async function with a stub body is accepted even when nested inside a synchronous function. Asynchronous comprehensions are also accepted.

```py
def foo():
    async def fail_4c():
        pass


async def test():
    return [check async for check in async_func()]


async def test() -> str:
    vals = [str(val) for val in await async_func(1)]
    return ",".join(vals)
```

FastAPI routes may be asynchronous without awaiting, including routes registered through a function argument.

```py
from fastapi import FastAPI


app = FastAPI()


@app.post("/count")
async def fastapi_route():
    return 1


def setup_app(app_arg: FastAPI, non_app: str) -> None:
    @app_arg.get("/")
    async def get_root() -> str:
        return "Hello World!"
```

An `asynccontextmanager`-decorated generator must also remain asynchronous.

```py
from contextlib import asynccontextmanager


@asynccontextmanager
async def pass_7():  # OK: decorated with asynccontextmanager
    yield
```
