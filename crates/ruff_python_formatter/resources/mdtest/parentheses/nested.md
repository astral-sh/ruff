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

```py
call(
  a,
  b,
  [  # Empty because of
  ]
)
```

```snapshot
call(
    a,
    b,
    [  # Empty because of
    ],
)
```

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

```snapshot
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

```snapshot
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

```py
(
    #
    ()
)
```
