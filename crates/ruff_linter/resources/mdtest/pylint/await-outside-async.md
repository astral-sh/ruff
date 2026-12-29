# `await-outside-async` (`PLE1142`)

```toml
target-version = "py315"
lint.select = ["PLE1142"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Asynchronous expressions and statements

An `await` expression is accepted inside an async function.

```py
import asyncio


async def nested():
    return 42


async def main():
    nested()
    print(await nested())  # This is okay
```

Ruff reports `await` when it appears in an ordinary function.

```py
def not_async():
    # snapshot: await-outside-async
    print(await nested())
```

```snapshot
error[PLE1142]: `await` should be used within an async function
  --> src/mdtest_snippet.py:13:11
   |
13 |     print(await nested())
   |           ^^^^^^^^^^^^^^
```

Awaiting elements inside a comprehension is accepted in an async function.

```py
async def func(i):
    return i**2


async def okay_function():
    var = [await func(i) for i in range(5)]  # This should be okay
```

The innermost function determines the context: a synchronous inner function cannot use `await`, but
an async inner function can.

```py
async def func2():
    def inner_func():
        # snapshot: await-outside-async
        await asyncio.sleep(1)


def outer_func():
    async def inner_func():
        await asyncio.sleep(1)
```

```snapshot
error[PLE1142]: `await` should be used within an async function
  --> src/mdtest_snippet.py:23:9
   |
23 |         await asyncio.sleep(1)
   |         ^^^^^^^^^^^^^^^^^^^^^^
```

An `async for` statement is reported in a synchronous function.

```py
def async_for_loop():
    # snapshot: await-outside-async
    async for x in foo():
        pass
```

```snapshot
error[PLE1142]: `await` should be used within an async function
  --> src/mdtest_snippet.py:31:5
   |
31 | /     async for x in foo():
32 | |         pass
   | |____________^
```

The same applies to `async with`.

```py
def async_with():
    # snapshot: await-outside-async
    async with foo():
        pass
```

```snapshot
error[PLE1142]: `await` should be used within an async function
  --> src/mdtest_snippet.py:35:5
   |
35 | /     async with foo():
36 | |         pass
   | |____________^
```

An await in a generator expression can establish its asynchronous generator context, while an await
in a list comprehension is reported ([#14167](https://github.com/astral-sh/ruff/issues/14167)).

```py
def async_for_generator_elt():
    (await x for x in foo())


def async_for_list_comprehension_elt():
    # snapshot: await-outside-async
    [await x for x in foo()]
```

```snapshot
error[PLE1142]: `await` should be used within an async function
  --> src/mdtest_snippet.py:43:6
   |
43 |     [await x for x in foo()]
   |      ^^^^^^^
```

An asynchronous list-comprehension clause is also reported.

```py
def async_for_list_comprehension():
    # snapshot: await-outside-async
    [x async for x in foo()]
```

```snapshot
error[PLE1142]: `await` should be used within an async function
  --> src/mdtest_snippet.py:46:8
   |
46 |     [x async for x in foo()]
   |        ^^^^^^^^^^^^^^^^^^^^
```

Awaiting the iterable expression is reported in generator and list comprehensions; an asynchronous
generator clause itself is accepted.

```py
def await_generator_iter():
    # snapshot: await-outside-async
    (x for x in await foo())


def await_generator_target():
    (x async for x in foo())


def async_for_list_comprehension_target():
    # error: 17 [await-outside-async] "`await` should be used within an async function"
    [x for x in await foo()]
```

```snapshot
error[PLE1142]: `await` should be used within an async function
  --> src/mdtest_snippet.py:49:17
   |
49 |     (x for x in await foo())
   |                 ^^^^^^^^^^^
```

Await expressions in dictionary keys and values are reported.

```py
def async_for_dictionary_comprehension_key():
    # error: 6 [await-outside-async] "`await` should be used within an async function"
    {await x: y for x, y in foo()}


def async_for_dictionary_comprehension_value():
    # error: 9 [await-outside-async] "`await` should be used within an async function"
    {y: await x for x, y in foo()}
```

An asynchronous dictionary-comprehension clause is reported too.

```py
def async_for_dict_comprehension():
    # snapshot: await-outside-async
    {x: y async for x, y in foo()}
```

```snapshot
error[PLE1142]: `await` should be used within an async function
  --> src/mdtest_snippet.py:69:11
   |
69 |     {x: y async for x, y in foo()}
   |           ^^^^^^^^^^^^^^^^^^^^^^^
```
