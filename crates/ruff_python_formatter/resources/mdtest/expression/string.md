# String literals

```toml
[[case]]
name = "double"
quote-style = "double"

[[case]]
name = "single"
quote-style = "single"
```

The preferred quote character can require escaping a quote inside the string.

A leading `...` keeps the following string from being treated as a module docstring.

## Quote characters and escapes

```py
"' test"
'" test'

"\" test"
'\' test'
```

```snapshot
"' test"

'" test'

'" test'
"' test"
```

```py
...
"' \" \" '' \" \" '"

'\' " " \'\' " " \''
```

```snapshot
--- double
...
"' \" \" '' \" \" '"

"' \" \" '' \" \" '"

--- single
...
'\' " " \'\' " " \''

'\' " " \'\' " " \''
```

```py
...
'" \' " " \'\''
"' \" '' \" \""

"\\' \"\""
'\\\' ""'
```

```snapshot
--- double
...
"\" ' \" \" ''"
"' \" '' \" \""

'\\\' ""'
'\\\' ""'

--- single
...
'" \' " " \'\''
'\' " \'\' " "'

'\\\' ""'
'\\\' ""'
```

```py
...
u"Test"
U"Test"

r"Test"
R"Test"
```

```snapshot
--- double
...
"Test"
"Test"

r"Test"
R"Test"

--- single
...
'Test'
'Test'

r'Test'
R'Test'
```

```py
...
# Block conversion if there is an unescaped quote just before the end of the triple
# quoted string
r'''\""'''
r'''""'''
r'\""'
```

```py
...
'This string will not include \
backslashes or newline characters.'

if True:
    'This string will not include \
        backslashes or newline characters.'
```

```snapshot
--- double
...
"This string will not include \
backslashes or newline characters."

if True:
    "This string will not include \
        backslashes or newline characters."
```

```py
...
"""Multiline
String \"
"""

'''Multiline
String \'
'''
```

```snapshot
...
"""Multiline
String \"
"""

"""Multiline
String \'
"""
```

```py
...
'''Multiline
String ""
'''

'''Multiline
String """
'''
```

```snapshot
...
"""Multiline
String ""
"""

'''Multiline
String """
'''
```

```py
...
'''Multiline
String "'''

"""Multiline
String '''
"""
```

```py
...
"""Multiline
String '"""

'''Multiline
String \"\"\"
'''
```

```snapshot
...
"""Multiline
String '"""

"""Multiline
String \"\"\"
"""
```

## Line continuations

```py
...
"Let's" "start" "with" "a" "simple" "example"

"Let's" "start" "with" "a" "simple" "example" "now repeat after me:" "I am confident" "I am confident" "I am confident" "I am confident" "I am confident"
```

```snapshot
...
"Let'sstartwithasimpleexample"

"Let'sstartwithasimpleexamplenow repeat after me:I am confidentI am confidentI am confidentI am confidentI am confident"
```

```py
...
(
    "Let's" "start" "with" "a" "simple" "example" "now repeat after me:" "I am confident" "I am confident" "I am confident" "I am confident" "I am confident"
)
```

```snapshot
--- double
...
(
    "Let's"
    "start"
    "with"
    "a"
    "simple"
    "example"
    "now repeat after me:"
    "I am confident"
    "I am confident"
    "I am confident"
    "I am confident"
    "I am confident"
)

--- single
...
(
    "Let's"
    'start'
    'with'
    'a'
    'simple'
    'example'
    'now repeat after me:'
    'I am confident'
    'I am confident'
    'I am confident'
    'I am confident'
    'I am confident'
)
```

```py
if (
    a + "Let's"
        "start"
        "with"
        "a"
        "simple"
        "example"
        "now repeat after me:"
        "I am confident"
        "I am confident"
        "I am confident"
        "I am confident"
        "I am confident"
):
    pass
```

```snapshot
--- double
if (
    a + "Let's"
    "start"
    "with"
    "a"
    "simple"
    "example"
    "now repeat after me:"
    "I am confident"
    "I am confident"
    "I am confident"
    "I am confident"
    "I am confident"
):
    pass

--- single
if (
    a + "Let's"
    'start'
    'with'
    'a'
    'simple'
    'example'
    'now repeat after me:'
    'I am confident'
    'I am confident'
    'I am confident'
    'I am confident'
    'I am confident'
):
    pass
```

```py
if "Let's" "start" "with" "a" "simple" "example" "now repeat after me:" "I am confident" "I am confident" "I am confident" "I am confident" "I am confident":
    pass
```

```snapshot
--- double
if (
    "Let's"
    "start"
    "with"
    "a"
    "simple"
    "example"
    "now repeat after me:"
    "I am confident"
    "I am confident"
    "I am confident"
    "I am confident"
    "I am confident"
):
    pass

--- single
if (
    "Let's"
    'start'
    'with'
    'a'
    'simple'
    'example'
    'now repeat after me:'
    'I am confident'
    'I am confident'
    'I am confident'
    'I am confident'
    'I am confident'
):
    pass
```

```py
...
(
    # leading
    "a" # trailing part comment

    # leading part comment

    "b" # trailing second part comment
    # trailing
)
```

```snapshot
--- double
...
(
    # leading
    "a"  # trailing part comment
    # leading part comment
    "b"  # trailing second part comment
    # trailing
)

--- single
...
(
    # leading
    'a'  # trailing part comment
    # leading part comment
    'b'  # trailing second part comment
    # trailing
)
```

```py
test_particular = [
    # squares
    '1.00000000100000000025',
    '1.0000000000000000000000000100000000000000000000000' #...
    '00025',
    '1.0000000000000000000000000000000000000000000010000' #...
    '0000000000000000000000000000000000000000025',
]
```

```snapshot
--- double
test_particular = [
    # squares
    "1.00000000100000000025",
    "1.0000000000000000000000000100000000000000000000000"  # ...
    "00025",
    "1.0000000000000000000000000000000000000000000010000"  # ...
    "0000000000000000000000000000000000000000025",
]

--- single
test_particular = [
    # squares
    '1.00000000100000000025',
    '1.0000000000000000000000000100000000000000000000000'  # ...
    '00025',
    '1.0000000000000000000000000000000000000000000010000'  # ...
    '0000000000000000000000000000000000000000025',
]
```

## Indentation inside parentheses

```py
{
    "key": (
        [],
    'a'
        'b'
    'c'
    )
}
```

```snapshot
--- double
{"key": ([], "abc")}

--- single
{'key': ([], 'abc')}
```

Regression test for [#5893](https://github.com/astral-sh/ruff/issues/5893).

```py
x = ("""aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa""" """bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb""")
x = (f"""aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa""" f"""bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb""")
x = (b"""aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa""" b"""bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb""")
```

```snapshot
x = (
    """aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"""
    """bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"""
)
x = (
    f"""aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"""
    f"""bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"""
)
x = (
    b"""aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"""
    b"""bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"""
)
```

Regression test for [#7460](https://github.com/astral-sh/ruff/issues/7460).

```py
trailing_preferred_quote_texts = [''' "''', ''' ""''', ''' """''', ''' """"''']

a = f"""\x1F"""
a = """\x1F"""
a = """\\x1F"""
a = """\\\x1F"""
```

```snapshot
trailing_preferred_quote_texts = [''' "''', ''' ""''', ''' """''', ''' """"''']

a = f"""\x1f"""
a = """\x1f"""
a = """\\x1F"""
a = """\\\x1f"""
```

## Implicit concatenation

```py
...
(
    r"aaaaaaaaa"
    r"bbbbbbbbbbbbbbbbbbbb"
)
```

```snapshot
--- single
...
(
    r'aaaaaaaaa'
    r'bbbbbbbbbbbbbbbbbbbb'
)
```

```py
...
(
    r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccc"
)

(
    """aaaaaaaaa"""
    """bbbbbbbbbbbbbbbbbbbb"""
)
```

```snapshot
--- double
...
(
    r"aaaaaaaaa"
    r"bbbbbbbbbbbbbbbbbbbb"
    "cccccccccccccccccccccc"
)

(
    """aaaaaaaaa"""
    """bbbbbbbbbbbbbbbbbbbb"""
)

--- single
...
(
    r'aaaaaaaaa'
    r'bbbbbbbbbbbbbbbbbbbb'
    'cccccccccccccccccccccc'
)

(
    """aaaaaaaaa"""
    """bbbbbbbbbbbbbbbbbbbb"""
)
```

```py
(
    f"""aaaa{
    10}aaaaa"""
    fr"""bbbbbbbbbbbbbbbbbbbb"""
)
```

```snapshot
(
    f"""aaaa{10}aaaaa"""
    rf"""bbbbbbbbbbbbbbbbbbbb"""
)
```

```py
if (
       r"aaaaaaaaa"
       r"bbbbbbbbbbbbbbbbbbbb"
   ) + ["aaaaaaaaaa", "bbbbbbbbbbbbbbbb"]: ...
```

```snapshot
--- double
if (
    r"aaaaaaaaa"
    r"bbbbbbbbbbbbbbbbbbbb"
) + ["aaaaaaaaaa", "bbbbbbbbbbbbbbbb"]:
    ...

--- single
if (
    r'aaaaaaaaa'
    r'bbbbbbbbbbbbbbbbbbbb'
) + ['aaaaaaaaaa', 'bbbbbbbbbbbbbbbb']:
    ...
```

```py
...
(
    r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb"
)

r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb"
```

```snapshot
--- double
...
(r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb")

r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb"

--- single
...
(r'aaaaaaaaa' r'bbbbbbbbbbbbbbbbbbbb')

r'aaaaaaaaa' r'bbbbbbbbbbbbbbbbbbbb'
```

```py
(
    f"aaaa{
    10}aaaaa" fr"bbbbbbbbbbbbbbbbbbbb"
)

(
    r"""aaaaaaaaa""" r"""bbbbbbbbbbbbbbbbbbbb"""
)
```

```snapshot
--- double
(f"aaaa{10}aaaaa" rf"bbbbbbbbbbbbbbbbbbbb")

(r"""aaaaaaaaa""" r"""bbbbbbbbbbbbbbbbbbbb""")

--- single
(f'aaaa{10}aaaaa' rf'bbbbbbbbbbbbbbbbbbbb')

(r"""aaaaaaaaa""" r"""bbbbbbbbbbbbbbbbbbbb""")
```

```py
(
    f"""aaaa{
    10}aaaaa""" fr"""bbbbbbbbbbbbbbbbbbbb"""
)
```

```snapshot
(f"""aaaa{10}aaaaa""" rf"""bbbbbbbbbbbbbbbbbbbb""")
```

## Docstrings

```py
def docstring():
    (
        r"aaaaaaaaa"
        "bbbbbbbbbbbbbbbbbbbb"
    )
```

```snapshot
--- single
def docstring():
    (
        r'aaaaaaaaa'
        'bbbbbbbbbbbbbbbbbbbb'
    )
```

```py
def docstring_flat():
    (
        r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb"
    )

def docstring_flat_overlong():
    (
        r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    )
```

```snapshot
--- double
def docstring_flat():
    r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb"


def docstring_flat_overlong():
    (
        r"aaaaaaaaa"
        r"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    )

--- single
def docstring_flat():
    r'aaaaaaaaa' r'bbbbbbbbbbbbbbbbbbbb'


def docstring_flat_overlong():
    (
        r'aaaaaaaaa'
        r'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb'
    )
```
