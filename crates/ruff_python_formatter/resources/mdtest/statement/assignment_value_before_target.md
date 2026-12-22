# Prefer breaking the assignment value

## Keep the annotation together

```toml
[[case]]
name = "opening delimiter fits"
line-width = 21

[[case]]
name = "only the wrapper fits"
line-width = 18
```

At width 21, the call can break after `bar(`. At width 18, only the opening
parenthesis of the wrapper fits after the assignment operator. In preview,
both layouts keep the type annotation on one line.

```py
x: A | (B | C) = bar(b)
```

```py {data-mdtest="snapshot"}
# --- opening delimiter fits (stable), only the wrapper fits (stable)
x: A | (
    B | C
) = bar(b)

# --- opening delimiter fits (preview)
x: A | (B | C) = bar(
    b
)

# --- only the wrapper fits (preview)
x: A | (B | C) = (
    bar(b)
)
```

## A subscript can break after its opening bracket

```toml
line-width = 21
```

```py
x: A | (B | C) = obj[key]
```

```py {data-mdtest="snapshot"}
# --- stable
x: A | (
    B | C
) = obj[key]

# --- preview
x: A | (B | C) = obj[
    key
]
```

## Unpacking targets

```toml
[[case]]
name = "call fits"
line-width = 19

[[case]]
name = "opening delimiter fits"
line-width = 17

[[case]]
name = "only the wrapper fits"
line-width = 14

[[case]]
name = "target must break"
line-width = 13
```

If the target has to break, keep the value bare. The last subscript
stays together in both modes.

```py
x[i], y[j] = foo(x)
```

```py {data-mdtest="snapshot"}
# --- opening delimiter fits
x[i], y[j] = foo(
    x
)

# --- only the wrapper fits
x[i], y[j] = (
    foo(x)
)

# --- target must break
(
    x[i],
    y[j],
) = foo(x)
```

## A pragma after a simple call

```toml
line-width = 17
```

```py
x[i], y[j] = foo(x)  # type: ignore[attr-defined]
```

```py {data-mdtest="snapshot"}
x[i], y[j] = foo(
    x
)  # type: ignore[attr-defined]
```

## Comments inside a call or subscript

```toml
line-width = 18
```

The comment on `s` moves to the end of the value. With a trailing comma,
it moves inside the argument list instead. In both cases the annotation
must keep the same layout on the second pass.

```py
x: A | (B | C) = (s  # c
    .f(x))
x: A | (B | C) = (s  # c
    .f[x])
x: A | (B | C) = (s  # c
    .f(x,))
```

```py {data-mdtest="snapshot"}
x: A | (
    B | C
) = s.f(x)  # c
x: A | (
    B | C
) = s.f[x]  # c
x: A | (
    B | C
) = s.f(  # c
    x,
)
```

## Merging trailing comments

```toml
line-width = 12
```

When the two comments merge, the pragma absorbs the width of the second
comment. Formatting the result again must keep the same call layout.

```py
a[i] = (f(x,)()(z)  # noqa
)  # tag
```

```py {data-mdtest="snapshot"}
a[i] = f(
    x,
)()(z)  # noqa  # tag
```

## A forced break before the last call

```toml
line-width = 16
```

The trailing comma in `f(x,)` forces a break before the subscript. Breaking
the subscript keeps the last line at 16 columns.

```py
a[i] = f(x,)[key](long_argument)
```

```py {data-mdtest="snapshot"}
a[i] = f(
    x,
)[
    key
](long_argument)
```
