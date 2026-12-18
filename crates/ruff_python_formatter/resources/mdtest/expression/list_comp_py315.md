# Unpacking in comprehensions

```toml
target-version = "3.15"
```

Python 3.15 allows unpacking before the first `for` clause of a comprehension.

```py
[*x for x in y]

[
    *  # comment between * and x
    x
    for x in y
]
```

```snapshot
[*x for x in y]

[
    # comment between * and x
    *x
    for x in y
]
```

```py
[
    *values
    for values in some_really_long_collection_name_that_should_force_wrapping
]

{*x for x in y}
```

```snapshot
[*values for values in some_really_long_collection_name_that_should_force_wrapping]

{*x for x in y}
```

```py
{
    *  # comment between * and x
    x
    for x in y
}
```

```snapshot
{
    # comment between * and x
    *x
    for x in y
}
```

```py
{**d for d in dicts}

{
    **d
    for d in dicts
}
```

```snapshot
{**d for d in dicts}

{**d for d in dicts}
```

```py
{
    **  # comment between ** and d
    d
    for d in dicts
}
```

```py
(*x for x in y)

f(*x for x in y)
```
