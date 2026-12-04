# Yielding in a context manager in an async generator (`ASYNC119`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["ASYNC119"]
```

## Active context managers

Yielding while a synchronous or asynchronous context manager is active can prevent its cleanup from
running. Ruff reports each yield, including yields in nested context managers.

```py
async def unsafe_yield():
    with open(""):
        yield  # snapshot: yield-in-context-manager-in-async-generator
```

```snapshot
error[ASYNC119]: Yield in context manager in async generator may not trigger cleanup
 --> src/mdtest_snippet.py:3:9
  |
3 |         yield  # snapshot: yield-in-context-manager-in-async-generator
  |         ^^^^^
help: Use `@asynccontextmanager` if appropriate, or refactor
```

```py
async def async_with():
    async with open(""):
        yield  # error: [yield-in-context-manager-in-async-generator]


async def warn_on_each_yield():
    with open(""):
        yield  # error: [yield-in-context-manager-in-async-generator]
        yield  # error: [yield-in-context-manager-in-async-generator]
    with open(""):
        yield  # error: [yield-in-context-manager-in-async-generator]
        yield  # error: [yield-in-context-manager-in-async-generator]


async def yield_in_nested_with():
    with open(""):
        with open(""):
            yield  # error: [yield-in-context-manager-in-async-generator]
```

## Nested functions and surrounding yields

Yields outside a context manager are accepted. A yield in a nested function belongs to that
function; a later yield in the surrounding async generator still belongs to its active manager.

```py
async def yield_not_in_context_manager():
    yield
    with open(""):
        ...
    yield


async def yield_in_nested_sync_function():
    with open(""):

        def foo():
            yield


async def yield_in_nested_async_function():
    with open(""):

        async def foo():
            yield


async def yield_after_nested_function():
    with open(""):

        async def foo():
            yield

        yield  # error: [yield-in-context-manager-in-async-generator]
```

## Decorators and synchronous generators

Context manager and fixture decorators establish an intentional lifetime around the yield. Ruff
also accepts a synchronous generator.

```py
import contextlib
from contextlib import asynccontextmanager

import pytest
import pytest_asyncio
from trio import as_safe_channel
import trio


@asynccontextmanager
async def safe_with_decorator():
    with open(""):
        yield


@contextlib.asynccontextmanager
async def safe_with_qualified_decorator():
    with open(""):
        yield


def sync_generator():
    with open(""):
        yield


@pytest.fixture
async def safe_pytest_fixture():
    with open(""):
        yield


@pytest_asyncio.fixture
async def safe_pytest_asyncio_fixture():
    with open(""):
        yield


@as_safe_channel
async def safe_trio_as_safe_channel():
    with open(""):
        yield


@trio.as_safe_channel
async def safe_trio_as_safe_channel_qualified():
    with open(""):
        yield
```
