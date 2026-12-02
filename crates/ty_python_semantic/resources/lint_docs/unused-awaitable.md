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

## Fix safety

This rule's fix adds `await` before the expression, adding parentheses where needed. The fix is
always marked as unsafe because awaiting the object runs it, which changes what the code does at
runtime.
