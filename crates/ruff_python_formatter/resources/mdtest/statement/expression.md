# Expression statements

## Parentheses

In preview, we drop redundant parentheses around an expression statement that fits on one
line. A standalone assignment expression still requires parentheses, as does a `yield` inside
a call.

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

Both expressions fit on one line even after we add parentheses around the generator.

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
    -await ((x for x in xs))
```

## Comments inside and outside the parentheses

We keep the parentheses when they enclose a comment. A trailing comment can stay in place
even if we drop the parentheses.

```py
(  # inside
    x
)
(x)# outside
```

```py {data-mdtest="snapshot"}
# --- stable
(  # inside
    x
)
(x)  # outside

# --- preview
(  # inside
    x
)
x  # outside
```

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

When the expression needs to split, we keep the parentheses around the whole expression.

```toml
line-width = 24
```

```py
async def fetch():
    (await pending_response)
```

```py {data-mdtest="snapshot"}
async def fetch():
    (
        await pending_response
    )
```

The parentheses around the entire `not` expression let us break before `==`.

```py
(
    not first_value
    == second_value
)
```

## Yielded tuples

The tuple supplies its own parentheses when it splits, so we can drop the pair around `yield`.

```py
def generate():
    (yield first, second,)
```

```py {data-mdtest="snapshot"}
# --- stable
def generate():
    (
        yield (
            first,
            second,
        )
    )

# --- preview
def generate():
    yield (
        first,
        second,
    )
```

## Parentheses around operands

The trailing comma forces the call to expand. In preview, we add parentheses around the
whole Boolean expression and keep them on the next pass, even though the power now has
parentheses of its own.

```py
f(1,) and -x**y
```

```py {data-mdtest="snapshot"}
# --- stable
f(
    1,
) and -(x**y)

# --- preview
(
    f(
        1,
    )
    and -(x**y)
)
```

We also keep the outer pair when we remove parentheses around the operand of `await`.

```py
async def fetch():
    (ready(x,) and await (task))
    (yield count(x,) < await (limit))
```

```py {data-mdtest="snapshot"}
async def fetch():
    (
        ready(
            x,
        )
        and await task
    )
    (
        yield count(
            x,
        )
        < await limit
    )
```

## Multiline comparisons

The comparison can break before `==` even when the awaited call chain also splits.

```py
async def fetch():
    (await a(x,).b().c == [x])
```

```py {data-mdtest="snapshot"}
async def fetch():
    (
        await a(
            x,
        )
        .b()
        .c
        == [x]
    )
```

## Attribute access

Formatting adds parentheses around the float. We still need the outer pair to break before
`==`.

```toml
line-width = 16
```

```py
(1.0.real == result)
```

```py {data-mdtest="snapshot"}
(
    (1.0).real
    == result
)
```

The attribute exceeds the line width even after we split the subscript. We keep the call on
one line.

```py
(f(a)[i].long_attribute_name)
```

```py {data-mdtest="snapshot"}
(
    f(a)[
        i
    ].long_attribute_name
)
```

## Long trailing comments

The comment forces the statement to expand even when we can join the strings or fit both
calls on one line.

```toml
line-width = 16
```

```py
(f"{x}" "a")  # an explanation
(f(a).b(c))  # an explanation
```

```py {data-mdtest="snapshot"}
(
    f"{x}a"
)  # an explanation
(
    f(a).b(c)
)  # an explanation
```

## Notebook cells

IPython automatically calls a bare `exit` in a single-line cell. Parentheses let the user
inspect the object without calling it.

```toml
source-type = "Ipynb"
```

```py
(exit)
```

When `time` is unbound, IPython can interpret the first word as the `%time` magic.

```py
(time if "time" in globals() else 0)
```

We preserve parentheses at the top level of a cell. Inside a function, the usual expression
statement formatting applies.

```py
(work())


def run():
    (work())
```

```py {data-mdtest="snapshot"}
# --- preview
(work())


def run():
    work()
```
