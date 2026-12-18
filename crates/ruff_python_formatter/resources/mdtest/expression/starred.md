# Starred expressions

The star and the expression it unpacks can have separate comments.

```py
call(
    # Leading starred comment
    * # Trailing star comment
    [
        # Leading value comment
        [What, i, this, s, very, long, aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]
    ] # trailing value comment
)
```

```snapshot
call(
    # Leading starred comment
    # Trailing star comment
    *[
        # Leading value comment
        [
            What,
            i,
            this,
            s,
            very,
            long,
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        ]
    ]  # trailing value comment
)
```

```py
call(
    # Leading starred comment
    * ( # Leading value comment
        [What, i, this, s, very, long, aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]
    ) # trailing value comment
)
```

```snapshot
call(
    # Leading starred comment
    *(  # Leading value comment
        [
            What,
            i,
            this,
            s,
            very,
            long,
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        ]
    )  # trailing value comment
)
```

```py
call(
    x,
    # Leading starred comment
    * # Trailing star comment
    [
        # Leading value comment
        [What, i, this, s, very, long, aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]
    ] # trailing value comment
)
```

```snapshot
call(
    x,
    # Leading starred comment
    # Trailing star comment
    *[
        # Leading value comment
        [
            What,
            i,
            this,
            s,
            very,
            long,
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        ]
    ],  # trailing value comment
)
```

```py
call(
    x,
    * # Trailing star comment
    (  # Leading value comment
        y
    )
)
```

```snapshot
call(
    x,
    # Trailing star comment
    *(  # Leading value comment
        y
    ),
)
```
