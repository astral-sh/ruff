# Breaking call chains

```toml
line-width = 8
```

In `a.b().c()` only the result of `b()` is followed by a dot. We keep the chain together even
though it exceeds eight columns. Adding `.d` gives us a second call followed by a dot, so we
split the chain. In preview we also break before `.b()`.

## Calls followed by attribute access

```py
x = a.b()

x = a.b().c()

x = a.b().c().d

x = a.b.c.d().e()

x = a.b.c().d.e().f.g()
```

```py {data-mdtest="snapshot"}
# --- stable
x = a.b()

x = a.b().c()

x = (
    a.b()
    .c()
    .d
)

x = a.b.c.d().e()

x = (
    a.b.c()
    .d.e()
    .f.g()
)

# --- preview
x = a.b()

x = a.b().c()

x = (
    a
    .b()
    .c()
    .d
)

x = a.b.c.d().e()

x = (
    a.b
    .c()
    .d.e()
    .f.g()
)
```

## Consecutive calls and subscripts

The calls and subscripts before the next dot form a single part of the chain.

```py
x = a()[0]().b().c()

x = a.b()[0].c.d()[1]().e
```

```py {data-mdtest="snapshot"}
# --- stable
x = (
    a()[
        0
    ]()
    .b()
    .c()
)

x = (
    a.b()[
        0
    ]
    .c.d()[
        1
    ]()
    .e
)

# --- preview
x = (
    a()[
        0
    ]()
    .b()
    .c()
)

x = (
    a
    .b()[
        0
    ]
    .c.d()[
        1
    ]()
    .e
)
```

## Parenthesized roots

We stop counting calls when we reach a parenthesized receiver. In `(a.b()).d.e()` we break
inside the existing parentheses and keep `.d.e()` next to the closing `)`.

```py
x = (a).b()

x = (a()).b()

x = (a.b()).d.e()

x = (a.b().d).e()
```

```py {data-mdtest="snapshot"}
x = (
    a
).b()

x = (
    a()
).b()

x = (
    a.b()
).d.e()

x = (
    a.b().d
).e()
```
