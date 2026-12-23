# Comments before the first value

Here the opening parenthesis has an end-of-line comment and the value starts on the next line.

## Comments before a value

```py
(  # a 1
x)
a2 = (  # a 2
x)
a3 = f(  # a 3
x)
a4 = (  # a 4
x) = a4
a5: List(  # a 5
x) = 5
```

```py {data-mdtest="snapshot"}
(  # a 1
    x
)
a2 = (  # a 2
    x
)
a3 = f(  # a 3
    x
)
a4 = (  # a 4
    x
) = a4
a5: List(  # a 5
    x
) = 5
```

If we parenthesize the exception, `from` follows its closing parenthesis. If we parenthesize the
cause, the comment stays beside the opening parenthesis after `from`.

```py
raise (  # b 1a
x)
raise b1b from (  # b 1b
x)
raise (  # b 1c
x) from b1c
del (  # b 2
x)
assert (  # b 3
x), (  #b 4
x)
```

```py {data-mdtest="snapshot"}
raise (  # b 1a
    x
)
raise b1b from (  # b 1b
    x
)
raise (  # b 1c
    x
) from b1c
del (  # b 2
    x
)
assert (  # b 3
    x
), (  # b 4
    x
)
```

Here `return`, `yield` and `await` each have a single operand. We move the closing parenthesis
below `x` and line it up with the keyword.

```py
def g():
    """Statements that are only allowed in function bodies"""
    return (  # c 1
    x)
    yield (  # c 2
    x)
async def h():
    """Statements that are only allowed in async function bodies"""
    await (  # c 3
    x)
```

```py {data-mdtest="snapshot"}
def g():
    """Statements that are only allowed in function bodies"""
    return (  # c 1
        x
    )
    yield (  # c 2
        x
    )


async def h():
    """Statements that are only allowed in async function bodies"""
    await (  # c 3
        x
    )
```

In a `match` statement the comment can introduce either the subject or a `case` pattern. In both
places we indent `x` and put the colon after the closing parenthesis.

```py
with (  # d 1
x): pass
match (  # d 2
x):
    case d2:
        pass
match d3:
    case (  # d 3
    x):
        pass
while (  # d 4
x):
    pass
```

```py {data-mdtest="snapshot"}
with (  # d 1
    x
):
    pass
match (  # d 2
    x
):
    case d2:
        pass
match d3:
    case (  # d 3
        x
    ):
        pass
while (  # d 4
    x
):
    pass
```

In the `for` header we keep `in` between the closing parenthesis of the target and the opening
parenthesis of the iterable. Each comment stays inside its own pair.

```py
if (  # d 5
x):
    pass
elif (  # d 6
y):
    pass
for (  # d 7
x) in (  # d 8
y):
    pass
try:
    pass
except (  # d 9
    x
):
    pass
```

```py {data-mdtest="snapshot"}
if (  # d 5
    x
):
    pass
elif (  # d 6
    y
):
    pass
for (  # d 7
    x
) in (  # d 8
    y
):
    pass
try:
    pass
except (  # d 9
    x
):
    pass
```

In a parameter list, expanding the parentheses also adds a trailing comma after `x`.

```py
def e1(  # e 1
x): pass
```

```py {data-mdtest="snapshot"}
def e1(  # e 1
    x,
):
    pass
```

## Return annotations

A comment beside the opening parenthesis stays there. A comment on its own line gets the same
indentation as the return type below it.

```py
def e2() -> (  # e 2
x): pass


def e3() -> (
    # e 2
x): pass
```

```py {data-mdtest="snapshot"}
def e2() -> (  # e 2
    x
):
    pass


def e3() -> (
    # e 2
    x
):
    pass
```

A comment below the return type stays inside the parentheses. We indent it to match `x`.

```py
def e4() -> (
    x
# e 4
): pass
```

```py {data-mdtest="snapshot"}
def e4() -> (
    x
    # e 4
):
    pass
```

Only one pair is needed around the return type. The first comment stays next to `(` and the
comment from the inner opening parenthesis moves above `x`.

```py
def e5() -> (  # e 5
    (  # e 5
        x
    )
): pass
```

```py {data-mdtest="snapshot"}
def e5() -> (  # e 5
    # e 5
    x
):
    pass
```

If the inner comment already has a line of its own, we keep it above `x` as we remove the inner
pair.

```py
def e6() -> (
    (
        # e 6
        x
    )
): pass
```

```py {data-mdtest="snapshot"}
def e6() -> (
    # e 6
    x
):
    pass
```

A comment below `x` but inside the inner pair also survives when we drop that pair.

```py
def e7() -> (
    (
        x
        # e 7
    )
): pass
```

```py {data-mdtest="snapshot"}
def e7() -> (
    x
    # e 7
):
    pass
```

Moving the comment outside the inner pair gives the same result. We remove the inner parentheses
and keep the comment below `x`.

```py
def e8() -> (
    (
        x
    )
    # e 8
): pass
```

```py {data-mdtest="snapshot"}
def e8() -> (
    x
    # e 8
):
    pass
```

## Base classes and collection literals

Whether the comment follows a parenthesis, a bracket or a brace, we indent `x` and give the
closing delimiter its own line. The single entry doesn't need a trailing comma.

```py
class E9(  # e 9
x): pass


f1 = [  # f 1
x]
[  # f 2
x]
f3 = {  # f3
x}
{  # f 4
x}
```

```py {data-mdtest="snapshot"}
class E9(  # e 9
    x
):
    pass


f1 = [  # f 1
    x
]
[  # f 2
    x
]
f3 = {  # f3
    x
}
{  # f 4
    x
}
```

## Comprehensions and type parameters

A comment after the opening delimiter still leaves room for the entire comprehension on the next
line. In the function header the empty parameter list stays beside the closing bracket.

```py
def f1[  # f1
    T
](): pass
f2 = (  # f2
    i for i in range(10)
)
f3 = [  # f3
    i for i in range(10)
]
f4 = {  # f4
    i for i in range(10)
}
f5 = {  # f5
    i: i**2 for i in range(10)
}


```

```py {data-mdtest="snapshot"}
def f1[  # f1
    T
]():
    pass


f2 = (  # f2
    i for i in range(10)
)
f3 = [  # f3
    i for i in range(10)
]
f4 = {  # f4
    i for i in range(10)
}
f5 = {  # f5
    i: i**2 for i in range(10)
}
```
