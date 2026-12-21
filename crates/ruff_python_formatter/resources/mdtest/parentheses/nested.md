# Nested calls with comments

A comment after an opening parenthesis can force a call to expand even when its arguments fit
on one line.

```py
a1 = f(  # 1
    g(  # 2
    )
)
a2 = f(  # 1
    g(  # 2
        x
    )
)
a3 = f(
    (
        #
        ()
    )
)
```

The final argument is an empty list. Its comment keeps the brackets on separate lines and the
outer call gains a trailing comma.

```py
call(
  a,
  b,
  [  # Empty because of
  ]
)
```

```py {data-mdtest="snapshot"}
call(
    a,
    b,
    [  # Empty because of
    ],
)
```

The comment after `(` puts `e + f + g` on a line of its own. We wrap the outer sum and break
before each of its `+` operators. The nested `int` calls already have parentheses for each
comment.

```py
a = a + b + c + d + ( # Hello
    e + f + g
)

a = int(  # type: ignore
    int(  # type: ignore
        int(  # type: ignore
            6
        )
    )
)
```

```py {data-mdtest="snapshot"}
a = (
    a
    + b
    + c
    + d
    + (  # Hello
        e + f + g
    )
)

a = int(  # type: ignore
    int(  # type: ignore
        int(  # type: ignore
            6
        )
    )
)
```

A comment inside the empty tuple or call makes the subtraction span several lines. We wrap the
subtraction whether it's assigned to a name or stands alone.

```py
b1 = () - (  #
)
() - (  #
)
b2 = () - f(  #
)
() - f(  #
)
b3 = (
    #
    ()
)
```

```py {data-mdtest="snapshot"}
b1 = (
    ()
    - (  #
    )
)
(
    ()
    - (  #
    )
)
b2 = (
    ()
    - f(  #
    )
)
(
    ()
    - f(  #
    )
)
b3 = (
    #
    ()
)
```

Without an assignment, the outer parentheses still give the comment a line of its own above
`()`.

```py
(
    #
    ()
)
```
