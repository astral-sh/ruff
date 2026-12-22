# Assert statements

The condition and the optional message can have their own comments. The comma that separates
them is part of the `assert` statement.

## Comments on the condition and message

```py
assert True  # Trailing same-line
assert True is True  # Trailing same-line
assert 1, "Some string"  # Trailing same-line
assert aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # Trailing same-line
```

A comment inside the condition stays inside its parentheses. The message and its trailing
comment follow the closing parenthesis.

```py
assert (  # Dangle1
    # Dangle2
)

# TODO: https://github.com/astral-sh/ruff/pull/5168#issuecomment-1630767421
# Leading assert
assert (
    # Leading test value
    True  # Trailing test value same-line
    # Trailing test value own-line
), "Some string"  # Trailing msg same-line
# Trailing assert

# Random dangler

# TODO: https://github.com/astral-sh/ruff/pull/5168#issuecomment-1630767421
# Leading assert
assert (
    # Leading test value
    True  # Trailing test value same-line
    # Trailing test value own-line

    # Test dangler
), "Some string"  # Trailing msg same-line
# Trailing assert
```

```py {data-mdtest="snapshot"}
assert (  # Dangle1
    # Dangle2
)

# TODO: https://github.com/astral-sh/ruff/pull/5168#issuecomment-1630767421
# Leading assert
assert (
    # Leading test value
    True  # Trailing test value same-line
    # Trailing test value own-line
), "Some string"  # Trailing msg same-line
# Trailing assert

# Random dangler

# TODO: https://github.com/astral-sh/ruff/pull/5168#issuecomment-1630767421
# Leading assert
assert (
    # Leading test value
    True  # Trailing test value same-line
    # Trailing test value own-line
    # Test dangler
), "Some string"  # Trailing msg same-line
# Trailing assert
```

## Assertions inside a function

A dictionary on the left leaves `} == expected,` before the message. On the right it leaves just
`},`, so a longer message can fit. When the comparison itself needs parentheses, we measure the
space left after `),`.

```py
def test():
    assert {
        key1: value1,
        key2: value2,
        key3: value3,
        key4: value4,
        key5: value5,
        key6: value6,
        key7: value7,
        key8: value8,
        key9: value9,
    } == expected, (
        "Not what we expected and the message is too long to fit ineeeeee one line"
    )

    assert {
        key1: value1,
        key2: value2,
        key3: value3,
        key4: value4,
        key5: value5,
        key6: value6,
        key7: value7,
        key8: value8,
        key9: value9,
    } == expected, (
        "Not what we expected and the message is too long to fit in one lineeeee"
    )

    assert {
        key1: value1,
        key2: value2,
        key3: value3,
        key4: value4,
        key5: value5,
        key6: value6,
        key7: value7,
        key8: value8,
        key9: value9,
    } == expected, "Not what we expected and the message is too long to fit in one lineeeeeeeeeeeee"

    assert (
        {
            key1: value1,
            key2: value2,
            key3: value3,
            key4: value4,
            key5: value5,
            key6: value6,
            key7: value7,
            key8: value8,
            key9: value9,
        }
        == expectedeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
    ), "Not what we expected and the message is too long to fit in one lin"

    assert (
        {
            key1: value1,
            key2: value2,
            key3: value3,
            key4: value4,
            key5: value5,
            key6: value6,
            key7: value7,
            key8: value8,
            key9: value9,
        }
        == expectedeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
    ), "Not what we expected and the message is too long to fit in one lineeeeeeeeeeeeeeeee"

    assert expected == {
        key1: value1,
        key2: value2,
        key3: value3,
        key4: value4,
        key5: value5,
        key6: value6,
        key7: value7,
        key8: value8,
        key9: value9,
    }, "Not what we expected and the message is too long to fit ineeeeee one line"

    assert expected == {
        key1: value1,
        key2: value2,
        key3: value3,
        key4: value4,
        key5: value5,
        key6: value6,
        key7: value7,
        key8: value8,
        key9: value9,
    }, "Not what we expected and the message is too long to fit in one lineeeeeeeeeeeeeeeeeeee"

    assert (
        expectedeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
        == {
            key1: value1,
            key2: value2,
            key3: value3,
            key4: value4,
            key5: value5,
            key6: value6,
            key7: value7,
            key8: value8,
            key9: value9,
        }
    ), "Not what we expected and the message is too long to fit in one lin"

    assert (
        expectedeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
        == {
            key1: value1,
            key2: value2,
            key3: value3,
            key4: value4,
            key5: value5,
            key6: value6,
            key7: value7,
            key8: value8,
            key9: value9,
        }
    ), "Not what we expected and the message is too long to fit in one lineeeeeeeeeeeeeee"
```

```py {data-mdtest="snapshot"}
def test():
    assert {
        key1: value1,
        key2: value2,
        key3: value3,
        key4: value4,
        key5: value5,
        key6: value6,
        key7: value7,
        key8: value8,
        key9: value9,
    } == expected, (
        "Not what we expected and the message is too long to fit ineeeeee one line"
    )

    assert {
        key1: value1,
        key2: value2,
        key3: value3,
        key4: value4,
        key5: value5,
        key6: value6,
        key7: value7,
        key8: value8,
        key9: value9,
    } == expected, (
        "Not what we expected and the message is too long to fit in one lineeeee"
    )

    assert {
        key1: value1,
        key2: value2,
        key3: value3,
        key4: value4,
        key5: value5,
        key6: value6,
        key7: value7,
        key8: value8,
        key9: value9,
    } == expected, (
        "Not what we expected and the message is too long to fit in one lineeeeeeeeeeeee"
    )

    assert (
        {
            key1: value1,
            key2: value2,
            key3: value3,
            key4: value4,
            key5: value5,
            key6: value6,
            key7: value7,
            key8: value8,
            key9: value9,
        }
        == expectedeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
    ), "Not what we expected and the message is too long to fit in one lin"

    assert (
        {
            key1: value1,
            key2: value2,
            key3: value3,
            key4: value4,
            key5: value5,
            key6: value6,
            key7: value7,
            key8: value8,
            key9: value9,
        }
        == expectedeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
    ), (
        "Not what we expected and the message is too long to fit in one lineeeeeeeeeeeeeeeee"
    )

    assert expected == {
        key1: value1,
        key2: value2,
        key3: value3,
        key4: value4,
        key5: value5,
        key6: value6,
        key7: value7,
        key8: value8,
        key9: value9,
    }, "Not what we expected and the message is too long to fit ineeeeee one line"

    assert expected == {
        key1: value1,
        key2: value2,
        key3: value3,
        key4: value4,
        key5: value5,
        key6: value6,
        key7: value7,
        key8: value8,
        key9: value9,
    }, (
        "Not what we expected and the message is too long to fit in one lineeeeeeeeeeeeeeeeeeee"
    )

    assert (
        expectedeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
        == {
            key1: value1,
            key2: value2,
            key3: value3,
            key4: value4,
            key5: value5,
            key6: value6,
            key7: value7,
            key8: value8,
            key9: value9,
        }
    ), "Not what we expected and the message is too long to fit in one lin"

    assert (
        expectedeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
        == {
            key1: value1,
            key2: value2,
            key3: value3,
            key4: value4,
            key5: value5,
            key6: value6,
            key7: value7,
            key8: value8,
            key9: value9,
        }
    ), (
        "Not what we expected and the message is too long to fit in one lineeeeeeeeeeeeeee"
    )
```

## Long strings and `noqa`

The list brackets already let us put each item on its own line. Wrapping the comparison would
add indentation to the long strings, including the lines with `noqa`.

```py
# Test for https://github.com/astral-sh/ruff/issues/7246
assert items == [
    "a very very very very very very very very very very very very very very very long string",
]

assert package.files == [
    {
        "file": "pytest-3.5.0-py2.py3-none-any.whl",
        "hash": "sha256:6266f87ab64692112e5477eba395cfedda53b1933ccd29478e671e73b420c19c",  # noqa: E501
    },
    {
        "file": "pytest-3.5.0.tar.gz",
        "hash": "sha256:fae491d1874f199537fd5872b5e1f0e74a009b979df9d53d1553fd03da1703e1",  # noqa: E501
    },
]
```

## Long comments in a list

```toml
line-width = 24
```

Wrapping the comparison only adds indentation to a comment on a list item. In preview, we
keep the comparison on the first line.

```py
assert items == [
    "a",  # first item in the result
]
```

```py {data-mdtest="snapshot"}
# --- stable
assert (
    items
    == [
        "a",  # first item in the result
    ]
)
```

A comment on the opening bracket fits if we move `== [` to its own line.

```py
assert items == [  # expected
    "a",
]
```

```py {data-mdtest="snapshot"}
assert (
    items
    == [  # expected
        "a",
    ]
)
```

In preview, the call hugs the list, so the comment on `[` also shares a line with `f(`.

```py
assert items == f([  # note
    1,
])
```

```py {data-mdtest="snapshot"}
# --- stable
assert items == f(
    [  # note
        1,
    ]
)

# --- preview
assert (
    items
    == f([  # note
        1,
    ])
)
```

The comment after `in` moves to the opening parenthesis of the call. That line is
already inside the expanded list, so wrapping the comparison only adds indentation.

```py
assert items == [
    x for x in  # get the current items
    f(1)
]
```

```py {data-mdtest="snapshot"}
# --- stable
assert (
    items
    == [
        x
        for x in f(  # get the current items
            1
        )
    ]
)

# --- preview
assert items == [
    x
    for x in f(  # get the current items
        1
    )
]
```

The call on the right hugs its list argument. The comment after `not` moves after `x`,
which still leaves both comments inside expanded lists.

```py
assert [a,  # another long note
] == f([not  # first lookup
    x])
```

```py {data-mdtest="snapshot"}
# --- stable
assert (
    [
        a,  # another long note
    ]
    == f(
        [
            not x  # first lookup
        ]
    )
)

# --- preview
assert [
    a,  # another long note
] == f([
    not x  # first lookup
])
```

A comment on the opening parenthesis of the call makes us count comment widths on
both sides of the comparison. Otherwise moving the comment after `not` past `x`
would make us wrap the comparison on the second pass.

```py
assert [x,  # another long note
] == f(  # open
    not  # first lookup
    x)
```

```py {data-mdtest="snapshot"}
assert (
    [
        x,  # another long note
    ]
    == f(  # open
        not x  # first lookup
    )
)
```
