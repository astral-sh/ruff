# `yield-from-in-async-function` (`PLE1700`)

```toml
target-version = "py315"
lint.select = ["PLE1700"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

Python permits `yield` in an async generator, but rejects `yield from` in an async function. Ruff
reports the complete `yield from` expression and recommends `async for` instead.

```py
async def success():
    yield 42


async def fail():
    l = (1, 2, 3)
    # snapshot: yield-from-in-async-function
    yield from l
```

```snapshot
error[PLE1700]: `yield from` statement in async function; use `async for` instead
 --> src/mdtest_snippet.py:8:5
  |
8 |     yield from l
  |     ^^^^^^^^^^^^
```
