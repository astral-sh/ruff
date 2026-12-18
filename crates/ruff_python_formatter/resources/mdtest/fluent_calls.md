# Breaking call chains

```toml
line-width = 8
```

At a line width of eight, `a.b().c()` still stays on one line. Adding `.d` gives us two calls
followed by attribute access, so we can split the chain. In preview, we also break before
`.b()`.

## Calls followed by attribute access

```py
x = a.b()

x = a.b().c()

x = a.b().c().d

x = a.b.c.d().e()

x = a.b.c().d.e().f.g()
```

```snapshot
--- stable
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

--- preview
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

```snapshot
--- stable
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

--- preview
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

The parentheses change where the chain starts.

```py
x = (a).b()

x = (a()).b()

x = (a.b()).d.e()

x = (a.b().d).e()
```

```snapshot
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
