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

```py {data-mdtest="snapshot"}
y = 1

if (
    # 1
    x  # 2
    :=  # 3
    y  # 4
):
    pass
```

Comments after `(y)` stay outside the parentheses around the value but inside the condition.
This holds for both the comment on the same line and the one on the line below.

```py
if (
    # 1
    x # 2
    := # 3
    (y) # 4
):
    pass

if (
    # 1
    x # 2
    := # 3
    (y) # 4
    # 5
):
    pass
```

```py {data-mdtest="snapshot"}
if (
    # 1
    x  # 2
    :=  # 3
    (y)  # 4
):
    pass

if (
    # 1
    x  # 2
    :=  # 3
    (y)  # 4
    # 5
):
    pass
```

The comments on their own lines stay on opposite sides of the assignment operator, alongside the
end-of-line comments on `x` and the operator itself.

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

```py {data-mdtest="snapshot"}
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

Each parenthesis around `y` has a trailing comment. We indent `y` and its own comment one level
deeper than the parentheses.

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

```py {data-mdtest="snapshot"}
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

Just the two comments after `x` and the operator are enough to keep all three parts of the
assignment on separate lines.

```py
if (
    x # 2
    := # 3
    y
):
    pass
```

```py {data-mdtest="snapshot"}
if (
    x  # 2
    :=  # 3
    y
):
    pass
```

An assignment expression needs parentheses as the value of another assignment and in an `assert`
statement. As a positional argument it needs only spaces around the operator.

```py
y0 = (y1 := f(x))

f(x:=y, z=True)

assert (x := 1)
```

```py {data-mdtest="snapshot"}
y0 = (y1 := f(x))

f(x := y, z=True)

assert (x := 1)
```

Both a `return` value and a `for` iterable require parentheses around an assignment expression.

```py
def f():
    return (x := 1)


for x in (y := [1, 2, 3]):
    pass
```

We keep the parentheses around the assignment in an `async for` iterable and an exception type.
An `if` condition can use `:=` directly.

```py
async for x in (y := [1, 2, 3]):
    pass

try:
    pass
except (e := Exception):
    if x := 1:
        pass
```

A standalone assignment expression needs parentheses. In the sum we need a pair around each
assignment to keep the operands separate.

```py
(x := 1)

(x := 1) + (y := 2)

with (x := 1):
    pass
```

Both `yield` and `yield from` keep the parentheses around an assignment expression.

```py
def f():
    yield (x := 1)


def f():
    yield from (x := 1)
```

The parentheses after `await` make the assignment expression its operand.

```py
async def f():
    await (x := 1)
```
