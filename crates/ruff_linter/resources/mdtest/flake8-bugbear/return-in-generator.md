# `return-in-generator` (`B901`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["B901"]
```

## Generator returns

Returning a value from a generator is reported. A bare return, an ordinary function returning a generator, and a coroutine without `yield` are accepted.

```py
def broken():
    if True:
        # snapshot: return-in-generator
        return [1, 2, 3]

    yield 3
    yield 2
    yield 1
```

```snapshot
error[B901]: Using `yield` and `return {value}` in a generator function can lead to confusing behavior
 --> src/mdtest_snippet.py:4:9
  |
4 |         return [1, 2, 3]
  |         ^^^^^^^^^^^^^^^^
```

```py
def not_broken():
    if True:
        return

    yield 3
    yield 2
    yield 1


def not_broken2():
    return not_broken()


def not_broken3():
    return

    yield from not_broken()


def broken2():
    # error: 5 [return-in-generator] "Using `yield` and `return {value}` in a generator function can lead to confusing behavior"
    return [3, 2, 1]

    yield from not_broken()
```

```py
async def not_broken4():
    import asyncio

    await asyncio.sleep(1)
    return 1


def not_broken5():
    def inner():
        return 2

    yield inner()
```

## Yield expressions and nested functions

`yield from` makes the enclosing function a generator, including when the expression appears inside a return or a call. A return in a nested function does not count as a return from the generator.

```py
def broken3():
    # snapshot: return-in-generator
    return (yield from [])
```

```snapshot
error[B901]: Using `yield` and `return {value}` in a generator function can lead to confusing behavior
 --> src/mdtest_snippet.py:3:5
  |
3 |     return (yield from [])
  |     ^^^^^^^^^^^^^^^^^^^^^^
```

```py
def broken4():
    x = yield from []
    # error: 5 [return-in-generator] "Using `yield` and `return {value}` in a generator function can lead to confusing behavior"
    return x


def broken5():
    x = None

    def inner(ex):
        nonlocal x
        x = ex

    inner((yield from []))
    # error: 5 [return-in-generator] "Using `yield` and `return {value}` in a generator function can lead to confusing behavior"
    return x
```

## Awaitables and async generators

An `__await__` implementation may return a value. An async generator that returns a value is still reported.

```py
class NotBroken9(object):
    def __await__(self):
        yield from function()
        return 42


async def broken6():
    yield 1
    # snapshot: return-in-generator
    return foo()
```

```snapshot
error[B901]: Using `yield` and `return {value}` in a generator function can lead to confusing behavior
  --> src/mdtest_snippet.py:10:5
   |
10 |     return foo()
   |     ^^^^^^^^^^^^
```

```py
async def broken7():
    yield 1
    # error: 5 [return-in-generator] "Using `yield` and `return {value}` in a generator function can lead to confusing behavior"
    return [1, 2, 3]
```

## Pytest hooks

Pytest hook wrappers may yield a result and return it. Other hooks and fixtures have no such exception.

```py
import pytest


@pytest.hookimpl(wrapper=True)
def pytest_runtest_makereport():
    result = yield
    return result


@pytest.hookimpl(wrapper=True)
def pytest_fixture_setup():
    result = yield
    result.some_attr = "modified"
    return result


@pytest.hookimpl(hookwrapper=True)
def pytest_runtest_call():
    result = yield
    return result


@pytest.hookimpl()
def pytest_configure():
    yield
    # snapshot: return-in-generator
    return "should error"
```

```snapshot
error[B901]: Using `yield` and `return {value}` in a generator function can lead to confusing behavior
  --> src/mdtest_snippet.py:27:5
   |
27 |     return "should error"
   |     ^^^^^^^^^^^^^^^^^^^^^
```

```py
@pytest.hookimpl(wrapper=False)
def pytest_unconfigure():
    yield
    # error: 5 [return-in-generator] "Using `yield` and `return {value}` in a generator function can lead to confusing behavior"
    return "should error"


@pytest.fixture()
def my_fixture():
    yield
    # error: 5 [return-in-generator] "Using `yield` and `return {value}` in a generator function can lead to confusing behavior"
    return "should error"
```
