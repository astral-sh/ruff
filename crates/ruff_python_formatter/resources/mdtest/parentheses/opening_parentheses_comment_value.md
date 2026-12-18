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

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

```snapshot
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

```py
def e1(  # e 1
x): pass
```

```snapshot
def e1(  # e 1
    x,
):
    pass
```

## Return annotations

```py
def e2() -> (  # e 2
x): pass


def e3() -> (
    # e 2
x): pass
```

```snapshot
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

```py
def e4() -> (
    x
# e 4
): pass
```

```snapshot
def e4() -> (
    x
    # e 4
):
    pass
```

```py
def e5() -> (  # e 5
    (  # e 5
        x
    )
): pass
```

```snapshot
def e5() -> (  # e 5
    # e 5
    x
):
    pass
```

```py
def e6() -> (
    (
        # e 6
        x
    )
): pass
```

```snapshot
def e6() -> (
    # e 6
    x
):
    pass
```

```py
def e7() -> (
    (
        x
        # e 7
    )
): pass
```

```snapshot
def e7() -> (
    x
    # e 7
):
    pass
```

```py
def e8() -> (
    (
        x
    )
    # e 8
): pass
```

```snapshot
def e8() -> (
    x
    # e 8
):
    pass
```

## Base classes and collection literals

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

```snapshot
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

```snapshot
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
