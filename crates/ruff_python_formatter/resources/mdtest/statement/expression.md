# Expression statements

## Parentheses

In preview, redundant parentheses can be removed around a whole statement.
Assignment expressions still require parentheses, and the parentheses around
the inner `yield` belong to the call argument.

```py
def generate():
    (x := 1)
    (yield x)
    (consume((yield x)))
```

```py {data-mdtest="snapshot"}
# --- preview
def generate():
    (x := 1)
    yield x
    consume((yield x))
```

## Comments after keywords

The outer parentheses keep each operand in the same statement as its keyword.

```py
def generate():
    (yield  # Return the value.
        (x))
    (yield from  # Delegate to another iterator.
        (items))


async def fetch():
    (await  # Wait for the result.
        (task))
```

```py {data-mdtest="snapshot"}
def generate():
    (
        yield # Return the value.
        (x)
    )
    (
        yield from # Delegate to another iterator.
        (items)
    )


async def fetch():
    (
        await # Wait for the result.
        (task)
    )
```

## Splitting the operand

```toml
line-width = 24
```

```py
async def fetch():
    (await pending_response)
    (-pending_response ** 2)
```

```py {data-mdtest="snapshot"}
# --- stable
async def fetch():
    (
        await pending_response
    )
    (
        -(
            pending_response
            ** 2
        )
    )

# --- preview
async def fetch():
    await (
        pending_response
    )
    -(
        pending_response
        **2
    )
```
