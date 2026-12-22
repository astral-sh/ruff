# Yield expressions

## Parentheses around `yield` and its value

We can write `b = yield l` without parentheses. When `yield l` is a list element, the
parentheses around it are required.

```py
l = [1,2,3,4]

def foo():
    yield l

    b = yield l

    c = [
        (yield l) , (
        yield l

    )]

    with (
        # Some comment
        yield
    ):
        pass

    if (yield):
        # comment
        pass


    # some comment
    for e in l : yield e # some comment

    for e in l:


        # some comment

        yield e

        # trail comment

    for e in l:
        # comment
        yield (((((((e)))))))  # Too many parentheses
        # comment


    for ridiculouslylongelementnameeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee in l:
        yield ridiculouslylongelementnameeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee


    for x in l: #comment
        yield x + (2 * 4) # trailing comment

    while (

        yield l
    ):
        pass

    yield from (yield l)

    (
        yield
        #comment 1
        * # comment 2
        # comment 3
        test, # comment 4
        1
    )

    yield (
        "#   * Make sure each ForeignKey and OneToOneField has `on_delete` set "
        "to the desired behavior"
    )

    yield aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb + ccccccccccccccccccccccccccccccccccccccccccccccccccccccc
```

```py {data-mdtest="snapshot"}
l = [1, 2, 3, 4]


def foo():
    yield l

    b = yield l

    c = [(yield l), (yield l)]

    with (
        # Some comment
        yield
    ):
        pass

    if (yield):
        # comment
        pass

    # some comment
    for e in l:
        yield e  # some comment

    for e in l:
        # some comment

        yield e

        # trail comment

    for e in l:
        # comment
        yield (e)  # Too many parentheses
        # comment

    for ridiculouslylongelementnameeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee in l:
        yield ridiculouslylongelementnameeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee

    for x in l:  # comment
        yield x + (2 * 4)  # trailing comment

    while (yield l):
        pass

    yield from (yield l)

    (
        yield (
            # comment 1
            (
                # comment 2
                # comment 3
                *test,  # comment 4
                1,
            )
        )
    )

    yield (
        "#   * Make sure each ForeignKey and OneToOneField has `on_delete` set "
        "to the desired behavior"
    )

    yield (
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
        + bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
        + ccccccccccccccccccccccccccccccccccccccccccccccccccccccc
    )
```

With parentheses around the whole value, we can break between the strings and again before `%`.
Without that pair we join the strings and break inside the tuple of arguments instead.

```py
yield ("Cache key will cause errors if used with memcached: %r " "(longer than %s)" % (
    key,
    MEMCACHE_MAX_KEY_LENGTH,
)
       )

yield "Cache key will cause errors if used with memcached: %r " "(longer than %s)" % (
    key,
    MEMCACHE_MAX_KEY_LENGTH,
)
```

```py {data-mdtest="snapshot"}
yield (
    "Cache key will cause errors if used with memcached: %r "
    "(longer than %s)"
    % (
        key,
        MEMCACHE_MAX_KEY_LENGTH,
    )
)

yield "Cache key will cause errors if used with memcached: %r (longer than %s)" % (
    key,
    MEMCACHE_MAX_KEY_LENGTH,
)
```

The short string keeps its explicit parentheses. Of the three longer messages, only the one
about renaming models fits as a single literal on an indented line.

```py
yield ("Unnecessary")


yield (
    "#   * Make sure each ForeignKey and OneToOneField has `on_delete` set "
    "to the desired behavior"
)
yield (
    "#   * Remove `managed = False` lines if you wish to allow "
    "Django to create, modify, and delete the table"
)
yield (
    "# Feel free to rename the models, but don't rename db_table values or "
    "field names."
)

yield "#   * Make sure each ForeignKey and OneToOneField has `on_delete` set "    "to the desired behavior"
```

```py {data-mdtest="snapshot"}
yield ("Unnecessary")


yield (
    "#   * Make sure each ForeignKey and OneToOneField has `on_delete` set "
    "to the desired behavior"
)
yield (
    "#   * Remove `managed = False` lines if you wish to allow "
    "Django to create, modify, and delete the table"
)
yield (
    "# Feel free to rename the models, but don't rename db_table values or field names."
)

yield (
    "#   * Make sure each ForeignKey and OneToOneField has `on_delete` set "
    "to the desired behavior"
)
```

Starting with both messages on one line each gives the same result. We wrap both values in
parentheses and join the shorter message's two literals.

```py
yield "#   * Remove `managed = False` lines if you wish to allow " "Django to create, modify, and delete the table"
yield "# Feel free to rename the models, but don't rename db_table values or "    "field names."
```

```py {data-mdtest="snapshot"}
yield (
    "#   * Remove `managed = False` lines if you wish to allow "
    "Django to create, modify, and delete the table"
)
yield (
    "# Feel free to rename the models, but don't rename db_table values or field names."
)
```

When the value spans several lines, we can [wrap just the
value](https://github.com/astral-sh/ruff/issues/7420) and keep `result = yield` together. As an
argument to `print`, the `yield` expression itself needs parentheses.

```py
result = yield self.request(
    f"/applications/{int(application_id)}/guilds/{int(scope)}/commands/{int(command_id)}/permissions"
)

result = yield (self.request(
    f"/applications/{int(application_id)}/guilds/{int(scope)}/commands/{int(command_id)}/permissions"
))

result = yield

result = yield (1 + f(1, 2, 3,))

result = (yield (1 + f(1, 2, 3,)))

print((yield x))
```

```py {data-mdtest="snapshot"}
result = yield self.request(
    f"/applications/{int(application_id)}/guilds/{int(scope)}/commands/{int(command_id)}/permissions"
)

result = yield (
    self.request(
        f"/applications/{int(application_id)}/guilds/{int(scope)}/commands/{int(command_id)}/permissions"
    )
)

result = yield

result = yield (
    1
    + f(
        1,
        2,
        3,
    )
)

result = yield (
    1
    + f(
        1,
        2,
        3,
    )
)

print((yield x))
```

## Yielded tuples

```toml
line-width = 40
```

In preview, we can split the call instead of wrapping the yielded pair.

```py
def generate():
    yield key, format_value(value, precision)
```

```py {data-mdtest="snapshot"}
# --- stable
def generate():
    yield (
        key,
        format_value(value, precision),
    )

# --- preview
def generate():
    yield key, format_value(
        value, precision
    )
```

When the `yield` starts a call chain, we break before `.read` and `.value` to keep the
yielded pair together.

```py
def generate():
    ((yield key, get(value)).read(n).value)
```

```py {data-mdtest="snapshot"}
def generate():
    (
        (yield key, get(value))
        .read(n)
        .value
    )
```
