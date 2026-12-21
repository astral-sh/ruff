# Starred expressions

We move the comment after `*` above the argument so we can put `*` next to `[`. The comment
introducing the first list element stays inside the brackets.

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

```py {data-mdtest="snapshot"}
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

Putting the list in parentheses gives the comment on the opening parenthesis a place beside `*`.
The comment above the argument stays outside the pair.

```py
call(
    # Leading starred comment
    * ( # Leading value comment
        [What, i, this, s, very, long, aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa]
    ) # trailing value comment
)
```

```py {data-mdtest="snapshot"}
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

With another argument before the unpacking, we add a trailing comma after the outer list, ahead
of its comment. The comment after `*` still moves above the argument.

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

```py {data-mdtest="snapshot"}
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

The star and the opening parenthesis each have a comment. Only the first moves above the
argument, leaving `*(` beside the second.

```py
call(
    x,
    * # Trailing star comment
    (  # Leading value comment
        y
    )
)
```

```py {data-mdtest="snapshot"}
call(
    x,
    # Trailing star comment
    *(  # Leading value comment
        y
    ),
)
```
