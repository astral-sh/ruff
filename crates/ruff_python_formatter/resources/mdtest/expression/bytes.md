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

```snapshot
b"' test"
b'" test'

b'" test'
b"' test"
```

```py
b"' \" \" '' \" \" '"

b'\' " " \'\' " " \''
```

```snapshot
--- double
b"' \" \" '' \" \" '"

b"' \" \" '' \" \" '"

--- single
b'\' " " \'\' " " \''

b'\' " " \'\' " " \''
```

```py
b'" \' " " \'\''
b"' \" '' \" \""

b"\\' \"\""
b'\\\' ""'
```

```snapshot
--- double
b"\" ' \" \" ''"
b"' \" '' \" \""

b'\\\' ""'
b'\\\' ""'

--- single
b'" \' " " \'\''
b'\' " \'\' " "'

b'\\\' ""'
b'\\\' ""'
```

```py
b"Test"
B"Test"

rb"Test"
Rb"Test"
```

```snapshot
--- double
b"Test"
b"Test"

rb"Test"
Rb"Test"

--- single
b'Test'
b'Test'

rb'Test'
Rb'Test'
```

```py
b'This string will not include \
backslashes or newline characters.'

if True:
    b'This string will not include \
        backslashes or newline characters.'
```

```snapshot
--- double
b"This string will not include \
backslashes or newline characters."

if True:
    b"This string will not include \
        backslashes or newline characters."
```

```py
b"""Multiline
String \"
"""

b'''Multiline
String \'
'''
```

```snapshot
b"""Multiline
String \"
"""

b"""Multiline
String \'
"""
```

```py
b'''Multiline
String ""
'''

b'''Multiline
String """
'''
```

```snapshot
b"""Multiline
String ""
"""

b'''Multiline
String """
'''
```

```py
b'''Multiline
String "'''

b"""Multiline
String '''
"""
```

```py
b"""Multiline
String '"""

b'''Multiline
String \"\"\"
'''
```

```snapshot
b"""Multiline
String '"""

b"""Multiline
String \"\"\"
"""
```

## Line continuations

```py
b"Let's" b"start" b"with" b"a" b"simple" b"example"

b"Let's" b"start" b"with" b"a" b"simple" b"example" b"now repeat after me:" b"I am confident" b"I am confident" b"I am confident" b"I am confident" b"I am confident"
```

```snapshot
b"Let'sstartwithasimpleexample"

b"Let'sstartwithasimpleexamplenow repeat after me:I am confidentI am confidentI am confidentI am confidentI am confident"
```

```py
(
    b"Let's" b"start" b"with" b"a" b"simple" b"example" b"now repeat after me:" b"I am confident" b"I am confident" b"I am confident" b"I am confident" b"I am confident"
)
```

```snapshot
--- double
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

--- single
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

```snapshot
--- double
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

--- single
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

```py
if b"Let's" b"start" b"with" b"a" b"simple" b"example" b"now repeat after me:" b"I am confident" b"I am confident" b"I am confident" b"I am confident" b"I am confident":
    pass
```

```snapshot
--- double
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

--- single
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

```py
(
    # leading
    b"a" # trailing part comment

    # leading part comment

    b"b" # trailing second part comment
    # trailing
)
```

```snapshot
--- double
(
    # leading
    b"a"  # trailing part comment
    # leading part comment
    b"b"  # trailing second part comment
    # trailing
)

--- single
(
    # leading
    b'a'  # trailing part comment
    # leading part comment
    b'b'  # trailing second part comment
    # trailing
)
```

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

```snapshot
--- double
test_particular = [
    # squares
    b"1.00000000100000000025",
    b"1.0000000000000000000000000100000000000000000000000"  # ...
    b"00025",
    b"1.0000000000000000000000000000000000000000000010000"  # ...
    b"0000000000000000000000000000000000000000025",
]

--- single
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

```snapshot
--- double
{"key": ([], b"abc")}

--- single
{'key': ([], b'abc')}
```

```py
b"Unicode Escape sequence don't apply to bytes: \N{0x} \u{ABCD} \U{ABCDEFGH}"
```
