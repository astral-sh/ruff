# Expression statements

## Parentheses

In preview, redundant parentheses around a whole statement can be removed.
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

In preview, we drop the outer parentheses around `await` even when formatting adds a pair
around the generator. We keep the outer parentheses around the unary expression `-await ...`.

```py
async def f(xs):
    (await (x for x in xs))
    (-await (x for x in xs))
```

```py {data-mdtest="snapshot"}
# --- stable
async def f(xs):
    (await ((x for x in xs)))
    (-await ((x for x in xs)))

# --- preview
async def f(xs):
    await ((x for x in xs))
    (-await ((x for x in xs)))
```

## Comments after keywords

The outer parentheses keep each operand in the same statement as its keyword.

```py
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

## Line breaks

In preview, we can break a long `await` expression across lines by wrapping just its operand.

```toml
line-width = 24
```

```py
async def fetch():
    (await pending_response)
```

```py {data-mdtest="snapshot"}
# --- stable
async def fetch():
    (
        await pending_response
    )

# --- preview
async def fetch():
    await (
        pending_response
    )
```

The parentheses around the entire `not` expression let us break before `==`.

```py
(
    not first_value
    == second_value
)
```
