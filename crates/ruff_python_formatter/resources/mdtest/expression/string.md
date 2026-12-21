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

Changing the delimiter removes the backslash in each of the last two strings. The first literal
also serves as the module docstring, so we leave a blank line after it.

```py
"' test"
'" test'

"\" test"
'\' test'
```

```py {data-mdtest="snapshot"}
"' test"

'" test'

'" test'
"' test"
```

We choose the delimiter that lets us write the string with fewer backslashes. Here we’d have to
escape four quotes either way, so the configured quote style breaks the tie.

```py
...
"' \" \" '' \" \" '"

'\' " " \'\' " " \''
```

```py {data-mdtest="snapshot"}
# --- double
...
"' \" \" '' \" \" '"

"' \" \" '' \" \" '"

# --- single
...
'\' " " \'\' " " \''

'\' " " \'\' " " \''
```

With three quotes of each kind, we use the preferred delimiter. In the last two literals we
preserve the escaped backslash and use single quotes so that only the apostrophe needs escaping.

```py
...
'" \' " " \'\''
"' \" '' \" \""

"\\' \"\""
'\\\' ""'
```

```py {data-mdtest="snapshot"}
# --- double
...
"\" ' \" \" ''"
"' \" '' \" \""

'\\\' ""'
'\\\' ""'

# --- single
...
'" \' " " \'\''
'\' " \'\' " "'

'\\\' ""'
'\\\' ""'
```

Python 3 strings are Unicode by default. We drop both `u` and `U` but keep raw prefixes,
including their original case.

```py
...
u"Test"
U"Test"

r"Test"
R"Test"
```

```py {data-mdtest="snapshot"}
# --- double
...
"Test"
"Test"

r"Test"
R"Test"

# --- single
...
'Test'
'Test'

r'Test'
R'Test'
```

Changing the delimiter would put an unescaped double quote right next to the closing double
quotes. In a raw string we can't escape that quote without changing the value.

```py
...
r'''\""'''
r'''""'''
r'\""'
```

A backslash continues the string on the next line. We preserve the spaces at the start of that
line because they're part of the value.

```py
...
'This string will not include \
backslashes or newline characters.'

if True:
    'This string will not include \
        backslashes or newline characters.'
```

```py {data-mdtest="snapshot"}
# --- double
...
"This string will not include \
backslashes or newline characters."

if True:
    "This string will not include \
        backslashes or newline characters."
```

We use triple double quotes in both quote styles and leave the escaped quotes in the contents
alone.

```py
...
"""Multiline
String \"
"""

'''Multiline
String \'
'''
```

```py {data-mdtest="snapshot"}
...
"""Multiline
String \"
"""

"""Multiline
String \'
"""
```

Two double quotes inside the literal are harmless. Three in a row would close it early, so the
second literal keeps its triple single quotes.

```py
...
'''Multiline
String ""
'''

'''Multiline
String """
'''
```

```py {data-mdtest="snapshot"}
...
"""Multiline
String ""
"""

'''Multiline
String """
'''
```

Even one double quote would run into a closing triple double quote here. The second literal has
the opposite constraint because it contains three single quotes in a row.

```py
...
'''Multiline
String "'''

"""Multiline
String '''
"""
```

A single quote before the closing double quotes doesn't conflict with the delimiter. The escaped
double quotes in the second string also allow triple double quotes.

```py
...
"""Multiline
String '"""

'''Multiline
String \"\"\"
'''
```

```py {data-mdtest="snapshot"}
...
"""Multiline
String '"""

"""Multiline
String \"\"\"
"""
```

## Line continuations

Without parentheses we can't break between these literals. We join them even when the resulting
string is longer than the line limit.

```py
...
"Let's" "start" "with" "a" "simple" "example"

"Let's" "start" "with" "a" "simple" "example" "now repeat after me:" "I am confident" "I am confident" "I am confident" "I am confident" "I am confident"
```

```py {data-mdtest="snapshot"}
...
"Let'sstartwithasimpleexample"

"Let'sstartwithasimpleexamplenow repeat after me:I am confidentI am confidentI am confidentI am confidentI am confident"
```

The same long sequence is now inside parentheses, so we can put each literal on its own line.
The apostrophe in `Let's` makes double quotes preferable even with the single quote style.

```py
...
(
    "Let's" "start" "with" "a" "simple" "example" "now repeat after me:" "I am confident" "I am confident" "I am confident" "I am confident" "I am confident"
)
```

```py {data-mdtest="snapshot"}
# --- double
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

# --- single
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

We keep `a +` with the first literal. The remaining literals line up with `a`, without an extra
indent for the right operand.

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

```py {data-mdtest="snapshot"}
# --- double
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

# --- single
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

The literals alone make up the condition. We add parentheses around them so we can split the
condition across lines.

```py
if "Let's" "start" "with" "a" "simple" "example" "now repeat after me:" "I am confident" "I am confident" "I am confident" "I am confident" "I am confident":
    pass
```

```py {data-mdtest="snapshot"}
# --- double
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

# --- single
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

The comments between the literals prevent us from joining them. We remove the blank lines around
the intervening comment and keep each trailing comment with its literal.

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

```py {data-mdtest="snapshot"}
# --- double
...
(
    # leading
    "a"  # trailing part comment
    # leading part comment
    "b"  # trailing second part comment
    # trailing
)

# --- single
...
(
    # leading
    'a'  # trailing part comment
    # leading part comment
    'b'  # trailing second part comment
    # trailing
)
```

The list contains three elements. In each of the last two, a comment separates the digits of a
single value. We keep the split without inserting a comma between the parts.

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

```py {data-mdtest="snapshot"}
# --- double
test_particular = [
    # squares
    "1.00000000100000000025",
    "1.0000000000000000000000000100000000000000000000000"  # ...
    "00025",
    "1.0000000000000000000000000000000000000000000010000"  # ...
    "0000000000000000000000000000000000000000025",
]

# --- single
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

Despite their different indentation, the last three literals form one tuple element. Joining
them lets the dictionary fit on a single line in either quote style.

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

```py {data-mdtest="snapshot"}
# --- double
{"key": ([], "abc")}

# --- single
{'key': ([], 'abc')}
```

Regression test for [#5893](https://github.com/astral-sh/ruff/issues/5893).

```py
x = ("""aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa""" """bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb""")
x = (f"""aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa""" f"""bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb""")
x = (b"""aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa""" b"""bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb""")
```

```py {data-mdtest="snapshot"}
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

```py {data-mdtest="snapshot"}
trailing_preferred_quote_texts = [''' "''', ''' ""''', ''' """''', ''' """"''']

a = f"""\x1f"""
a = """\x1f"""
a = """\\x1F"""
a = """\\\x1f"""
```

## Implicit concatenation

The two raw literals stay separate even though they would fit together. Each keeps its own `r`
prefix when we change the quotes.

```py
...
(
    r"aaaaaaaaa"
    r"bbbbbbbbbbbbbbbbbbbb"
)
```

```py {data-mdtest="snapshot"}
# --- single
...
(
    r'aaaaaaaaa'
    r'bbbbbbbbbbbbbbbbbbbb'
)
```

We don’t join raw or triple-quoted strings. If there’s a line break between any two parts, we
put every part on its own line, including the two raw strings that started on the same line.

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

```py {data-mdtest="snapshot"}
# --- double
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

# --- single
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

The line break inside the replacement field disappears, but the break between the two
triple-quoted strings remains. We also normalize `fr` to `rf`.

```py
(
    f"""aaaa{
    10}aaaaa"""
    fr"""bbbbbbbbbbbbbbbbbbbb"""
)
```

```py {data-mdtest="snapshot"}
(
    f"""aaaa{10}aaaaa"""
    rf"""bbbbbbbbbbbbbbbbbbbb"""
)
```

The parentheses enclose only the raw strings. We align the closing parenthesis with `if` and
keep the addition outside it.

```py
if (
       r"aaaaaaaaa"
       r"bbbbbbbbbbbbbbbbbbbb"
   ) + ["aaaaaaaaaa", "bbbbbbbbbbbbbbbb"]: ...
```

```py {data-mdtest="snapshot"}
# --- double
if (
    r"aaaaaaaaa"
    r"bbbbbbbbbbbbbbbbbbbb"
) + ["aaaaaaaaaa", "bbbbbbbbbbbbbbbb"]:
    ...

# --- single
if (
    r'aaaaaaaaa'
    r'bbbbbbbbbbbbbbbbbbbb'
) + ['aaaaaaaaaa', 'bbbbbbbbbbbbbbbb']:
    ...
```

If the literals already share a line, we keep them together as long as they fit.

```py
...
(
    r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb"
)

r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb"
```

```py {data-mdtest="snapshot"}
# --- double (stable)
...
(r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb")

r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb"

# --- double (preview)
...
r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb"

r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb"

# --- single (stable)
...
(r'aaaaaaaaa' r'bbbbbbbbbbbbbbbbbbbb')

r'aaaaaaaaa' r'bbbbbbbbbbbbbbbbbbbb'

# --- single (preview)
...
r'aaaaaaaaa' r'bbbbbbbbbbbbbbbbbbbb'

r'aaaaaaaaa' r'bbbbbbbbbbbbbbbbbbbb'
```

A newline inside a replacement field doesn’t separate the literals. Once we put `10` back
between the braces, both parts fit on one line.

```py
(
    f"aaaa{
    10}aaaaa" fr"bbbbbbbbbbbbbbbbbbbb"
)

(
    r"""aaaaaaaaa""" r"""bbbbbbbbbbbbbbbbbbbb"""
)
```

```py {data-mdtest="snapshot"}
# --- double (stable)
(f"aaaa{10}aaaaa" rf"bbbbbbbbbbbbbbbbbbbb")

(r"""aaaaaaaaa""" r"""bbbbbbbbbbbbbbbbbbbb""")

# --- double (preview)
f"aaaa{10}aaaaa" rf"bbbbbbbbbbbbbbbbbbbb"

r"""aaaaaaaaa""" r"""bbbbbbbbbbbbbbbbbbbb"""

# --- single (stable)
(f'aaaa{10}aaaaa' rf'bbbbbbbbbbbbbbbbbbbb')

(r"""aaaaaaaaa""" r"""bbbbbbbbbbbbbbbbbbbb""")

# --- single (preview)
f'aaaa{10}aaaaa' rf'bbbbbbbbbbbbbbbbbbbb'

r"""aaaaaaaaa""" r"""bbbbbbbbbbbbbbbbbbbb"""
```

The same applies with triple quotes. Both parts keep their triple double quotes even when the
preferred style is single.

```py
(
    f"""aaaa{
    10}aaaaa""" fr"""bbbbbbbbbbbbbbbbbbbb"""
)
```

```py {data-mdtest="snapshot"}
# --- double (stable), single (stable)
(f"""aaaa{10}aaaaa""" rf"""bbbbbbbbbbbbbbbbbbbb""")

# --- double (preview), single (preview)
f"""aaaa{10}aaaaa""" rf"""bbbbbbbbbbbbbbbbbbbb"""
```

## Docstrings

Only the first part of the docstring is raw. Keeping the parts separate lets us preserve that
distinction while applying the configured quote style to both.

```py
def docstring():
    (
        r"aaaaaaaaa"
        "bbbbbbbbbbbbbbbbbbbb"
    )
```

```py {data-mdtest="snapshot"}
# --- single
def docstring():
    (
        r'aaaaaaaaa'
        'bbbbbbbbbbbbbbbbbbbb'
    )
```

When the raw strings fit side by side, we remove the parentheses around the docstring. The
longer pair needs the parentheses to continue onto the next line.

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

```py {data-mdtest="snapshot"}
# --- double
def docstring_flat():
    r"aaaaaaaaa" r"bbbbbbbbbbbbbbbbbbbb"


def docstring_flat_overlong():
    (
        r"aaaaaaaaa"
        r"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
    )

# --- single
def docstring_flat():
    r'aaaaaaaaa' r'bbbbbbbbbbbbbbbbbbbb'


def docstring_flat_overlong():
    (
        r'aaaaaaaaa'
        r'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb'
    )
```
