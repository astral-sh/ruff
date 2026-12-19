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

```snapshot
--- respect
(
    "First entry",
    "Second entry",
    "last with trailing comma",
)

("First entry", "Second entry", "last without trailing comma")

--- ignore
("First entry", "Second entry", "last with trailing comma")

("First entry", "Second entry", "last without trailing comma")
```

## A tuple that needs to break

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

```py
def f(a): pass
def g(a,): pass

x1 = lambda y: 1
x2 = lambda y,: 1
```

```snapshot
--- respect
def f(a):
    pass


def g(
    a,
):
    pass


x1 = lambda y: 1
x2 = lambda y,: 1

--- ignore
def f(a):
    pass


def g(a):
    pass


x1 = lambda y: 1
x2 = lambda y,: 1
```

## Context managers

```py
with (a,):  # magic trailing comma
    ...
```

```snapshot
--- respect
with (
    a,
):  # magic trailing comma
    ...

--- ignore
with a:  # magic trailing comma
    ...
```
