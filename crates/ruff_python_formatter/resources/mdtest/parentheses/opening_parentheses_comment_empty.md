# Comments after an opening parenthesis in an empty pair

There’s no value inside the parentheses to attach the comment to.

```py
(  # a 1
)
a2 = (  # a 2
)
a3 = f(  # a 3
)
a4 = (  # a 4
) = a4
a5: List(  # a 5
) = 5
```

The two empty tuples in `assert` each keep their own comment. We still add the missing space in
`#b 4`.

```py
raise (  # b 1a
)
raise b1b from (  # b 1b
)
raise (  # b 1c
) from b1c
del (  # b 2
)
assert (  # b 3
), (  #b 4
)
```

```py {data-mdtest="snapshot"}
raise (  # b 1a
)
raise b1b from (  # b 1b
)
raise (  # b 1c
) from b1c
del (  # b 2
)
assert (  # b 3
), (  # b 4
)
```

The empty tuple is the operand of `return`, `yield` or `await`. We keep the comment inside the
tuple in each case, even when the keyword could stand alone.

```py
def g():
    """Statements that are only allowed in function bodies"""
    return (  # c 1
    )
    yield (  # c 2
    )
async def h():
    """Statements that are only allowed in async function bodies"""
    await (  # c 3
    )
```

```py {data-mdtest="snapshot"}
def g():
    """Statements that are only allowed in function bodies"""
    return (  # c 1
    )
    yield (  # c 2
    )


async def h():
    """Statements that are only allowed in async function bodies"""
    await (  # c 3
    )
```

In a `match` statement the empty tuple can be the subject or a pattern. The comment stays next
to the opening parenthesis in either position.

```py
with (  # d 1
): pass
match (  # d 2
):
    case d2:
        pass
match d3:
    case (  # d 3
    ):
        pass
while (  # d 4
):
    pass
```

```py {data-mdtest="snapshot"}
with (  # d 1
):
    pass
match (  # d 2
):
    case d2:
        pass
match d3:
    case (  # d 3
    ):
        pass
while (  # d 4
):
    pass
```

Both pairs in the `for` header carry a comment. We keep the first inside the target and the
second inside the iterable.

```py
if (  # d 5
):
    pass
elif (  # d 6
):
    pass
for (  # d 7
) in (  # d 8
):
    pass
try:
    pass
except (  # d 9
):
    pass
```

In a function header the comment can belong to an empty parameter list or to an empty tuple in
the return annotation.

```py
def e1(  # e 1
): pass


def e2() -> (  # e 2
): pass
```

```py {data-mdtest="snapshot"}
def e1(  # e 1
):
    pass


def e2() -> (  # e 2
):
    pass
```

We can drop an empty base list from a class definition. Its comment moves after the colon in
`class E3:`. The brackets in the empty lists and dictionaries have to stay, so their comments
stay inside too.

```py
class E3(  # e 3
): pass


f1 = [  # f 1
]
[  # f 2
]
f3 = {  # f3
}
{  # f 4
}
```

```py {data-mdtest="snapshot"}
class E3:  # e 3
    pass


f1 = [  # f 1
]
[  # f 2
]
f3 = {  # f3
}
{  # f 4
}
```
