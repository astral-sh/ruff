# Quotes in bytes literals

```toml
[[case]]
name = "double"
quote-style = "double"

[[case]]
name = "single"
quote-style = "single"
```

We can change the quote character when doing so doesn’t introduce more escapes.

## Quotes and escapes

```py
b"' test"
b'" test'

b"\" test"
b'\' test'
```

```py {data-mdtest="snapshot"}
b"' test"
b'" test'

b'" test'
b"' test"
```

Both literals contain four single quotes and four double quotes. Either choice takes the same
number of escapes, so we use the configured quote style.

```py
b"' \" \" '' \" \" '"

b'\' " " \'\' " " \''
```

```py {data-mdtest="snapshot"}
# --- double
b"' \" \" '' \" \" '"

b"' \" \" '' \" \" '"

# --- single
b'\' " " \'\' " " \''

b'\' " " \'\' " " \''
```

With three quotes of each kind, we use the preferred delimiter. In the last two literals we
preserve the escaped backslash and use single quotes so that only the apostrophe needs escaping.

```py
b'" \' " " \'\''
b"' \" '' \" \""

b"\\' \"\""
b'\\\' ""'
```

```py {data-mdtest="snapshot"}
# --- double
b"\" ' \" \" ''"
b"' \" '' \" \""

b'\\\' ""'
b'\\\' ""'

# --- single
b'" \' " " \'\''
b'\' " \'\' " "'

b'\\\' ""'
b'\\\' ""'
```

We lowercase the `B` prefix but preserve the case of the `r` in a raw bytes literal.

```py
b"Test"
B"Test"

rb"Test"
Rb"Test"
```

```py {data-mdtest="snapshot"}
# --- double
b"Test"
b"Test"

rb"Test"
Rb"Test"

# --- single
b'Test'
b'Test'

rb'Test'
Rb'Test'
```

The backslash escapes the newline. Any indentation on the next line is part of the bytes value,
even inside the `if` statement.

```py
b'This string will not include \
backslashes or newline characters.'

if True:
    b'This string will not include \
        backslashes or newline characters.'
```

```py {data-mdtest="snapshot"}
# --- double
b"This string will not include \
backslashes or newline characters."

if True:
    b"This string will not include \
        backslashes or newline characters."
```

We use triple double quotes in both quote styles and leave the escaped quotes in the contents
alone.

```py
b"""Multiline
String \"
"""

b'''Multiline
String \'
'''
```

```py {data-mdtest="snapshot"}
b"""Multiline
String \"
"""

b"""Multiline
String \'
"""
```

Two double quotes inside the literal are harmless. Three in a row would close it early, so the
second literal keeps its triple single quotes.

```py
b'''Multiline
String ""
'''

b'''Multiline
String """
'''
```

```py {data-mdtest="snapshot"}
b"""Multiline
String ""
"""

b'''Multiline
String """
'''
```

Even one double quote would run into a closing triple double quote here. The second literal has
the opposite constraint because it contains three single quotes in a row.

```py
b'''Multiline
String "'''

b"""Multiline
String '''
"""
```

A single quote next to the closing double quotes is unambiguous. Escaped double quotes in the
second literal also let us use triple double quotes.

```py
b"""Multiline
String '"""

b'''Multiline
String \"\"\"
'''
```

```py {data-mdtest="snapshot"}
b"""Multiline
String '"""

b"""Multiline
String \"\"\"
"""
```

## Line continuations

Outside parentheses there is nowhere to break between the literals. We join them even when the
result still exceeds the line limit.

```py
b"Let's" b"start" b"with" b"a" b"simple" b"example"

b"Let's" b"start" b"with" b"a" b"simple" b"example" b"now repeat after me:" b"I am confident" b"I am confident" b"I am confident" b"I am confident" b"I am confident"
```

```py {data-mdtest="snapshot"}
b"Let'sstartwithasimpleexample"

b"Let'sstartwithasimpleexamplenow repeat after me:I am confidentI am confidentI am confidentI am confidentI am confident"
```

The same long sequence is now inside parentheses, so we can put each literal on its own line.
The apostrophe in `Let's` makes double quotes preferable even with the single quote style.

```py
(
    b"Let's" b"start" b"with" b"a" b"simple" b"example" b"now repeat after me:" b"I am confident" b"I am confident" b"I am confident" b"I am confident" b"I am confident"
)
```

```py {data-mdtest="snapshot"}
# --- double
(
    b"Let's"
    b"start"
    b"with"
    b"a"
    b"simple"
    b"example"
    b"now repeat after me:"
    b"I am confident"
    b"I am confident"
    b"I am confident"
    b"I am confident"
    b"I am confident"
)

# --- single
(
    b"Let's"
    b'start'
    b'with'
    b'a'
    b'simple'
    b'example'
    b'now repeat after me:'
    b'I am confident'
    b'I am confident'
    b'I am confident'
    b'I am confident'
    b'I am confident'
)
```

We keep `a +` with the first literal. The remaining literals line up with `a`, without an extra
indent for the right operand.

```py
if (
    a + b"Let's"
        b"start"
        b"with"
        b"a"
        b"simple"
        b"example"
        b"now repeat after me:"
        b"I am confident"
        b"I am confident"
        b"I am confident"
        b"I am confident"
        b"I am confident"
):
    pass
```

```py {data-mdtest="snapshot"}
# --- double
if (
    a + b"Let's"
    b"start"
    b"with"
    b"a"
    b"simple"
    b"example"
    b"now repeat after me:"
    b"I am confident"
    b"I am confident"
    b"I am confident"
    b"I am confident"
    b"I am confident"
):
    pass

# --- single
if (
    a + b"Let's"
    b'start'
    b'with'
    b'a'
    b'simple'
    b'example'
    b'now repeat after me:'
    b'I am confident'
    b'I am confident'
    b'I am confident'
    b'I am confident'
    b'I am confident'
):
    pass
```

The literals alone make up the condition. We add parentheses around them so we can split the
condition across lines.

```py
if b"Let's" b"start" b"with" b"a" b"simple" b"example" b"now repeat after me:" b"I am confident" b"I am confident" b"I am confident" b"I am confident" b"I am confident":
    pass
```

```py {data-mdtest="snapshot"}
# --- double
if (
    b"Let's"
    b"start"
    b"with"
    b"a"
    b"simple"
    b"example"
    b"now repeat after me:"
    b"I am confident"
    b"I am confident"
    b"I am confident"
    b"I am confident"
    b"I am confident"
):
    pass

# --- single
if (
    b"Let's"
    b'start'
    b'with'
    b'a'
    b'simple'
    b'example'
    b'now repeat after me:'
    b'I am confident'
    b'I am confident'
    b'I am confident'
    b'I am confident'
    b'I am confident'
):
    pass
```

The comments between the literals prevent us from joining them. We remove the blank lines around
the intervening comment and keep each trailing comment with its literal.

```py
(
    # leading
    b"a" # trailing part comment

    # leading part comment

    b"b" # trailing second part comment
    # trailing
)
```

```py {data-mdtest="snapshot"}
# --- double
(
    # leading
    b"a"  # trailing part comment
    # leading part comment
    b"b"  # trailing second part comment
    # trailing
)

# --- single
(
    # leading
    b'a'  # trailing part comment
    # leading part comment
    b'b'  # trailing second part comment
    # trailing
)
```

The list contains three elements. In each of the last two, a comment separates the digits of a
single value. We keep the split without inserting a comma between the parts.

```py
test_particular = [
    # squares
    b'1.00000000100000000025',
    b'1.0000000000000000000000000100000000000000000000000' #...
    b'00025',
    b'1.0000000000000000000000000000000000000000000010000' #...
    b'0000000000000000000000000000000000000000025',
]
```

```py {data-mdtest="snapshot"}
# --- double
test_particular = [
    # squares
    b"1.00000000100000000025",
    b"1.0000000000000000000000000100000000000000000000000"  # ...
    b"00025",
    b"1.0000000000000000000000000000000000000000000010000"  # ...
    b"0000000000000000000000000000000000000000025",
]

# --- single
test_particular = [
    # squares
    b'1.00000000100000000025',
    b'1.0000000000000000000000000100000000000000000000000'  # ...
    b'00025',
    b'1.0000000000000000000000000000000000000000000010000'  # ...
    b'0000000000000000000000000000000000000000025',
]
```

## Indentation inside parentheses

The three bytes literals form the second item of the tuple, despite their uneven indentation.
Joining them lets the entire dictionary fit on one line in both quote styles.

```py
{
    "key": (
        [],
    b'a'
        b'b'
    b'c'
    )
}
```

```py {data-mdtest="snapshot"}
# --- double
{"key": ([], b"abc")}

# --- single
{'key': ([], b'abc')}
```

Python interprets `\N`, `\u` and `\U` only in text strings. In a bytes literal the backslashes
and the text that follows them stay intact.

```py
b"Unicode Escape sequence don't apply to bytes: \N{0x} \u{ABCD} \U{ABCDEFGH}"
```
