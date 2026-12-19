# Assignment expressions

We need to keep parentheses around an assignment expression in positions where a bare `:=`
would be invalid.

```py
y = 1

if (
    # 1
    x # 2
    := # 3
    y # 4
):
    pass
```

```snapshot
y = 1

if (
    # 1
    x  # 2
    :=  # 3
    y  # 4
):
    pass
```

```py
if (
    # 1
    x # 2
    := # 3
    (y) # 4
):
    pass
```

```snapshot
if (
    # 1
    x  # 2
    :=  # 3
    (y)  # 4
):
    pass
```

```py
if (
    # 1
    x # 2
    := # 3
    (y) # 4
    # 5
):
    pass
```

```snapshot
if (
    # 1
    x  # 2
    :=  # 3
    (y)  # 4
    # 5
):
    pass
```

```py
if (
    # 1
    x # 2
    # 2.5
    := # 3
    # 3.5
    y # 4
):
    pass
```

```snapshot
if (
    # 1
    x  # 2
    # 2.5
    :=  # 3
    # 3.5
    y  # 4
):
    pass
```

```py
if (
    # 1
    x # 2
    # 2.5
    := # 3
    # 3.5
    (  # 4
        y # 5
    )  # 6
):
    pass
```

```snapshot
if (
    # 1
    x  # 2
    # 2.5
    :=  # 3
    # 3.5
    (  # 4
        y  # 5
    )  # 6
):
    pass
```

```py
if (
    x # 2
    := # 3
    y
):
    pass
```

```snapshot
if (
    x  # 2
    :=  # 3
    y
):
    pass
```

```py
y0 = (y1 := f(x))

f(x:=y, z=True)

assert (x := 1)
```

```snapshot
y0 = (y1 := f(x))

f(x := y, z=True)

assert (x := 1)
```

```py
def f():
    return (x := 1)


for x in (y := [1, 2, 3]):
    pass
```

```py
async for x in (y := [1, 2, 3]):
    pass

try:
    pass
except (e := Exception):
    if x := 1:
        pass
```

```py
(x := 1)

(x := 1) + (y := 2)

with (x := 1):
    pass
```

```py
def f():
    yield (x := 1)


def f():
    yield from (x := 1)
```

```py
async def f():
    await (x := 1)
```
