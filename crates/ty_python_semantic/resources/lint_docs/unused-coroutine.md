## What it does

Checks for coroutines that are used as expression statements without being awaited.

## Why is this bad?

Calling an `async def` function returns a coroutine object. If the coroutine is never awaited, the
body of the async function will never execute, which is almost always a bug. Python emits a
`RuntimeWarning: coroutine was never awaited` at runtime in this case.

## Examples

```python
async def fetch_data() -> str:
    return "data"


async def main() -> None:
    # Warning: coroutine is not awaited
    fetch_data()  # error
    await fetch_data()  # OK
```

## Rule history

- v1.4.0: Renamed from `unused-awaitable` to `unused-coroutine`.

    `unused-awaitable` remains as a compatibility alias for this rule.
