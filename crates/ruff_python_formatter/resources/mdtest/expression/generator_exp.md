# Generator expressions

A generator expression can share the parentheses of a call when it’s the only argument.

```py
(a for b in c)

# parens around generator expression not required
len(a for b in c)

# parens around generator expression required
sum((a for b in c), start=0)
```

```py
# black keeps these atm, but intends to remove them in the future:
# https://github.com/psf/black/issues/2943
f((1 for _ in a))

# make sure source parenthesis detection isn't fooled by these
f((1) for _ in (a))
```

```py
# combination of the two above
f(((1) for _ in (a)))

bases = tuple(
     (base._meta.label_lower if hasattr(base, "_meta") else base)
     for base in flattened_bases
)
```

```snapshot
# combination of the two above
f(((1) for _ in (a)))

bases = tuple(
    (base._meta.label_lower if hasattr(base, "_meta") else base)
    for base in flattened_bases
)
```

```py
# black keeps these atm, but intends to remove them in the future:
# https://github.com/psf/black/issues/2943
len(
    ( # leading
    a for b in c
     # trailing
    )
)
```

```snapshot
# black keeps these atm, but intends to remove them in the future:
# https://github.com/psf/black/issues/2943
len(
    (  # leading
        a
        for b in c
        # trailing
    )
)
```

```py
len(
    # leading
    a for b in c
    # trailing
)
```

```snapshot
len(
    # leading
    a
    for b in c
    # trailing
)
```

```py
a = (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
    for f in bbbbbbbbbbbbbbb
    if f not in ccccccccccc
)
```

```py
a = (
    [1, 2, 3,]
    for f in bbbbbbbbbbbbbbb
    if f not in ccccccccccc
)
```

```snapshot
a = (
    [
        1,
        2,
        3,
    ]
    for f in bbbbbbbbbbbbbbb
    if f not in ccccccccccc
)
```

```py
aaaaaaaaaaaaaaaaaaaaa = (
    o for o in self.registry.values if o.__class__ is not ModelAdmin
)
```

Regression test for [#7623](https://github.com/astral-sh/ruff/issues/7623).

```py
tuple(
    0  # comment
    for x in y
)
```

```py
tuple(
    (0  # comment
    for x in y)
)

tuple(
    (  # comment
        0 for x in y
    )
)
```

```snapshot
tuple(
    (
        0  # comment
        for x in y
    )
)

tuple(
    (  # comment
        0 for x in y
    )
)
```
