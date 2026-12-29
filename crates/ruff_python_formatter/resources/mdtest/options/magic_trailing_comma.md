# Magic trailing commas

```toml
[[case]]
name = "respect"
magic-trailing-comma = "respect"

[[case]]
name = "ignore"
magic-trailing-comma = "ignore"
```

When we ignore the trailing comma, the surrounding expression can stay on one line if it fits.

## A tuple that fits on one line

```py
(
    "First entry",
    "Second entry",
    "last with trailing comma",
)

(
    "First entry",
    "Second entry",
    "last without trailing comma"
)
```

```py {data-mdtest="snapshot"}
# --- respect
(
    "First entry",
    "Second entry",
    "last with trailing comma",
)

("First entry", "Second entry", "last without trailing comma")

# --- ignore
("First entry", "Second entry", "last with trailing comma")

("First entry", "Second entry", "last without trailing comma")
```

## A tuple that needs to break

Ignoring the trailing comma still leaves the tuple too long for one line. Both settings put each
item on its own line and keep the final comma.

```py
(
    "First entry",
    "Second entry",
    "third entry",
    "fourth entry",
    "fifth entry",
    "sixt entry",
    "seventh entry",
    "eighth entry",
)
```

## Function and lambda parameters

The comma after `a` in `g` expands the parameter list only in `respect` mode. Both settings keep
the comma after the lambda parameter on the same line.

```py
def f(a): pass
def g(a,): pass

x1 = lambda y: 1
x2 = lambda y,: 1
```

```py {data-mdtest="snapshot"}
# --- respect
def f(a):
    pass


def g(
    a,
):
    pass


x1 = lambda y: 1
x2 = lambda y,: 1

# --- ignore
def f(a):
    pass


def g(a):
    pass


x1 = lambda y: 1
x2 = lambda y,: 1
```

## Context managers

With `respect`, the comma expands the context manager list even though it contains only `a`.
With `ignore`, we can drop both the comma and the parentheses.

```py
with (a,):  # magic trailing comma
    ...
```

```py {data-mdtest="snapshot"}
# --- respect
with (
    a,
):  # magic trailing comma
    ...

# --- ignore
with a:  # magic trailing comma
    ...
```

## Wrapped calls

The internal `multiline-trailing-commas` option has no effect outside preview or when
respecting magic trailing commas.

```toml
line-width = 20

[[case]]
name = "respect"
magic-trailing-comma = "respect"

[[case]]
name = "ignore"
magic-trailing-comma = "ignore"

[[case]]
name = "respect in preview"
magic-trailing-comma = "respect"
multiline-trailing-commas = true
preview = "enabled"

[[case]]
name = "ignore in stable"
magic-trailing-comma = "ignore"
multiline-trailing-commas = true
preview = "disabled"
```

### With a trailing comma

Ignoring the comma lets the first two arguments share a line. The single argument still wraps.

```py
client.send(
    key,
    value,
)
client.send(
    document,
)
```

```py {data-mdtest="snapshot"}
# --- ignore, ignore in stable
client.send(
    key, value
)
client.send(
    document
)
```

### Without a trailing comma

Both modes keep the arguments together, even when `headers, payload` uses all 20 columns
including indentation.

```py
client.send(key, value)
client.send(headers, payload)
client.send(document)
```

```py {data-mdtest="snapshot"}
client.send(
    key, value
)
client.send(
    headers, payload
)
client.send(
    document
)
```
