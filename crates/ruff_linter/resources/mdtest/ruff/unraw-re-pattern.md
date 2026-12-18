# `unraw-re-pattern` (`RUF039`)

```toml
target-version = "py315"
lint.preview = true
lint.select = ["RUF039"]
```

## `prefixmatch`

`re.prefixmatch`, added in Python 3.15, and `regex.prefixmatch` take a regular expression pattern as
their first argument.

```py
import re
import regex

re.prefixmatch("\t", "abc")  # snapshot: unraw-re-pattern
regex.prefixmatch("\t", "abc")  # snapshot: unraw-re-pattern
```

```snapshot
error[RUF039]: First argument to `re.prefixmatch()` is not raw string
 --> src/mdtest_snippet.py:4:16
  |
4 | re.prefixmatch("\t", "abc")  # snapshot: unraw-re-pattern
  |                ^^^^
help: Replace with raw string
  |
3 |
  - re.prefixmatch("\t", "abc")  # snapshot: unraw-re-pattern
4 + re.prefixmatch(r"\t", "abc")  # snapshot: unraw-re-pattern
5 | regex.prefixmatch("\t", "abc")  # snapshot: unraw-re-pattern
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF039]: First argument to `regex.prefixmatch()` is not raw string
 --> src/mdtest_snippet.py:5:19
  |
5 | regex.prefixmatch("\t", "abc")  # snapshot: unraw-re-pattern
  |                   ^^^^
help: Replace with raw string
  |
4 | re.prefixmatch("\t", "abc")  # snapshot: unraw-re-pattern
  - regex.prefixmatch("\t", "abc")  # snapshot: unraw-re-pattern
5 + regex.prefixmatch(r"\t", "abc")  # snapshot: unraw-re-pattern
  |
note: This is an unsafe fix and may change runtime behavior
```

## Pattern literals and escapes

The standard-library `re` functions report non-raw pattern literals, including when flags are
supplied.

<!-- fmt:off -->

```py
import re
import regex

# snapshot: unraw-re-pattern
re.compile('single free-spacing', flags=re.X)
```

```snapshot
error[RUF039]: First argument to `re.compile()` is not raw string
 --> src/mdtest_snippet.py:5:12
  |
5 | re.compile('single free-spacing', flags=re.X)
  |            ^^^^^^^^^^^^^^^^^^^^^
help: Replace with raw string
  |
4 | # snapshot: unraw-re-pattern
  - re.compile('single free-spacing', flags=re.X)
5 + re.compile(r'single free-spacing', flags=re.X)
6 | # snapshot: unraw-re-pattern
  |
```

<!-- fmt:on -->

Only the first argument is checked; a raw literal supplied as the second argument is unchanged.

<!-- fmt:off -->

```py
# snapshot: unraw-re-pattern
re.search('two', 'args')
# snapshot: unraw-re-pattern
re.split("raw", r'second')
```

```snapshot
error[RUF039]: First argument to `re.search()` is not raw string
 --> src/mdtest_snippet.py:7:11
  |
7 | re.search('two', 'args')
  |           ^^^^^
help: Replace with raw string
  |
6 | # snapshot: unraw-re-pattern
  - re.search('two', 'args')
7 + re.search(r'two', 'args')
8 | # snapshot: unraw-re-pattern
  |


error[RUF039]: First argument to `re.split()` is not raw string
 --> src/mdtest_snippet.py:9:10
  |
9 | re.split("raw", r'second')
  |          ^^^^^
help: Replace with raw string
   |
8  | # snapshot: unraw-re-pattern
   - re.split("raw", r'second')
9  + re.split(r"raw", r'second')
10 | # snapshot: unraw-re-pattern
   |
```

<!-- fmt:on -->

A Unicode-prefixed string cannot take a raw prefix, so Ruff reports it without a fix.

<!-- fmt:off -->

```py
# snapshot: unraw-re-pattern
re.sub(u'''nicode''', u"f(?i)rst")
```

```snapshot
error[RUF039]: First argument to `re.sub()` is not raw string
  --> src/mdtest_snippet.py:11:8
   |
11 | re.sub(u'''nicode''', u"f(?i)rst")
   |        ^^^^^^^^^^^^^
help: Replace with raw string
```

<!-- fmt:on -->

The same check recognizes the third-party `regex` module.

<!-- fmt:off -->

```py
# snapshot: unraw-re-pattern
regex.compile('single free-spacing', flags=regex.X)
```

```snapshot
error[RUF039]: First argument to `regex.compile()` is not raw string
  --> src/mdtest_snippet.py:13:15
   |
13 | regex.compile('single free-spacing', flags=regex.X)
   |               ^^^^^^^^^^^^^^^^^^^^^
help: Replace with raw string
   |
12 | # snapshot: unraw-re-pattern
   - regex.compile('single free-spacing', flags=regex.X)
13 + regex.compile(r'single free-spacing', flags=regex.X)
14 | # snapshot: unraw-re-pattern
   |
```

<!-- fmt:on -->

Its search and split functions check the first pattern argument as well.

<!-- fmt:off -->

```py
# snapshot: unraw-re-pattern
regex.search('two', 'args')
# snapshot: unraw-re-pattern
regex.split("raw", r'second')
```

```snapshot
error[RUF039]: First argument to `regex.search()` is not raw string
  --> src/mdtest_snippet.py:15:14
   |
15 | regex.search('two', 'args')
   |              ^^^^^
help: Replace with raw string
   |
14 | # snapshot: unraw-re-pattern
   - regex.search('two', 'args')
15 + regex.search(r'two', 'args')
16 | # snapshot: unraw-re-pattern
   |


error[RUF039]: First argument to `regex.split()` is not raw string
  --> src/mdtest_snippet.py:17:13
   |
17 | regex.split("raw", r'second')
   |             ^^^^^
help: Replace with raw string
   |
16 | # snapshot: unraw-re-pattern
   - regex.split("raw", r'second')
17 + regex.split(r"raw", r'second')
18 | # snapshot: unraw-re-pattern
   |
```

<!-- fmt:on -->

A Unicode-prefixed pattern has no fix here either.

<!-- fmt:off -->

```py
# snapshot: unraw-re-pattern
regex.sub(u'''nicode''', u"f(?i)rst")
```

```snapshot
error[RUF039]: First argument to `regex.sub()` is not raw string
  --> src/mdtest_snippet.py:19:11
   |
19 | regex.sub(u'''nicode''', u"f(?i)rst")
   |           ^^^^^^^^^^^^^
help: Replace with raw string
```

<!-- fmt:on -->

A multiline, triple-quoted pattern can receive a raw prefix.

<!-- fmt:off -->

```py
# snapshot: unraw-re-pattern
regex.template("""(?m)
    (?:ulti)?
    (?=(?<!(?<=(?!l)))
    l(?i:ne)
""", flags = regex.X)
```

<!-- fmt:on -->

```snapshot
error[RUF039]: First argument to `regex.template()` is not raw string
  --> src/mdtest_snippet.py:21:16
   |
21 |   regex.template("""(?m)
   |  ________________^
22 | |     (?:ulti)?
23 | |     (?=(?<!(?<=(?!l)))
24 | |     l(?i:ne)
25 | | """, flags = regex.X)
   | |___^
help: Replace with raw string
   |
20 | # snapshot: unraw-re-pattern
   - regex.template("""(?m)
21 + regex.template(r"""(?m)
22 |     (?:ulti)?
   |
```

Raw patterns, non-literals, missing arguments, and formatted-string expressions are accepted.

<!-- fmt:off -->

```py
re.compile(R'uppercase')
re.findall(not_literal)
re.finditer(0, literal_but_not_string)
re.fullmatch()  # no first argument
re.match('string' f'''concatenation''')
re.search(R"raw" r'concatenation')
re.split(rf"multiple", f"""lags""")
re.sub(FR'ee', '''as in free speech''')
re.subn(br"""eak your machine with rm -""", rf"""/""")
```

<!-- fmt:on -->

The corresponding `regex` forms and non-literal patterns are also accepted.

<!-- fmt:off -->

```py
regex.compile(R'uppercase')
regex.findall(not_literal)
regex.finditer(0, literal_but_not_string)
regex.fullmatch()  # no first argument
regex.match('string' f'''concatenation''')
regex.search(R"raw" r'concatenation')
regex.split(rf"multiple", f"""lags""")
regex.sub(FR'ee', '''as in free speech''')
regex.subn(br"""eak your machine with rm -""", rf"""/""")

regex.splititer(both, non_literal)
regex.subf(f, lambda _: r'means', '"format"')
regex.subfn(fn, f'''a$1n't''', lambda: "'function'")
```

<!-- fmt:on -->

A backspace escape is reported without a fix.

```py
# snapshot: unraw-re-pattern
re.compile("\b")  # without fix
```

```snapshot
error[RUF039]: First argument to `re.compile()` is not raw string
  --> src/mdtest_snippet.py:49:12
   |
49 | re.compile("\b")  # without fix
   |            ^^^^
help: Replace with raw string
```

Escaped single quotes are likewise reported without a fix in either quoting style.

<!-- fmt:off -->

```py
# snapshot: unraw-re-pattern
re.compile("\'")  # without fix
# snapshot: unraw-re-pattern
re.compile('\'')  # without fix
```

```snapshot
error[RUF039]: First argument to `re.compile()` is not raw string
  --> src/mdtest_snippet.py:51:12
   |
51 | re.compile("\'")  # without fix
   |            ^^^^
help: Replace with raw string


error[RUF039]: First argument to `re.compile()` is not raw string
  --> src/mdtest_snippet.py:53:12
   |
53 | re.compile('\'')  # without fix
   |            ^^^^
help: Replace with raw string
```

<!-- fmt:on -->

An explicit line continuation in the literal is reported without a fix.

<!-- fmt:off -->

```py
# snapshot: unraw-re-pattern
re.compile("a\
b")  # without fix

```

```snapshot
error[RUF039]: First argument to `re.compile()` is not raw string
  --> src/mdtest_snippet.py:55:12
   |
55 |   re.compile("a\
   |  ____________^
56 | | b")  # without fix
   | |__^
help: Replace with raw string
```

<!-- fmt:on -->

## Adjacent pattern parts

Within an implicitly concatenated bytes pattern, Ruff reports the non-raw first part and preserves
the adjacent raw part.

<!-- fmt:off -->

```py
import re
re.match(
    # snapshot: unraw-re-pattern
    b'reak'
    br'eak'
)
```

```snapshot
error[RUF039]: First argument to `re.match()` is not raw bytes literal
 --> src/mdtest_snippet.py:4:5
  |
4 |     b'reak'
  |     ^^^^^^^
help: Replace with raw bytes literal
  |
3 |     # snapshot: unraw-re-pattern
  -     b'reak'
4 +     rb'reak'
5 |     br'eak'
  |
```

<!-- fmt:on -->

Each non-raw part of a same-line concatenation receives its own diagnostic and fix.

<!-- fmt:off -->

```py
# snapshot: unraw-re-pattern
# snapshot: unraw-re-pattern
# snapshot: unraw-re-pattern
re.split(''U"""w"""U'')
```

```snapshot
error[RUF039]: First argument to `re.split()` is not raw string
  --> src/mdtest_snippet.py:10:10
   |
10 | re.split(''U"""w"""U'')
   |          ^^
help: Replace with raw string
   |
9  | # snapshot: unraw-re-pattern
   - re.split(''U"""w"""U'')
10 + re.split(r''U"""w"""U'')
11 | # snapshot: unraw-re-pattern
   |


error[RUF039]: First argument to `re.split()` is not raw string
  --> src/mdtest_snippet.py:10:12
   |
10 | re.split(''U"""w"""U'')
   |            ^^^^^^^^
help: Replace with raw string


error[RUF039]: First argument to `re.split()` is not raw string
  --> src/mdtest_snippet.py:10:20
   |
10 | re.split(''U"""w"""U'')
   |                    ^^^
help: Replace with raw string
```

<!-- fmt:on -->

Already raw parts are accepted while surrounding non-raw parts are reported.

<!-- fmt:off -->

```py
# snapshot: unraw-re-pattern
# snapshot: unraw-re-pattern
re.subn("()"r' am I'"??")
```

```snapshot
error[RUF039]: First argument to `re.subn()` is not raw string
  --> src/mdtest_snippet.py:13:9
   |
13 | re.subn("()"r' am I'"??")
   |         ^^^^
help: Replace with raw string
   |
12 | # snapshot: unraw-re-pattern
   - re.subn("()"r' am I'"??")
13 + re.subn(r"()"r' am I'"??")
14 | import regex
   |


error[RUF039]: First argument to `re.subn()` is not raw string
  --> src/mdtest_snippet.py:13:21
   |
13 | re.subn("()"r' am I'"??")
   |                     ^^^^
help: Replace with raw string
   |
12 | # snapshot: unraw-re-pattern
   - re.subn("()"r' am I'"??")
13 + re.subn("()"r' am I'r"??")
14 | import regex
   |
```

<!-- fmt:on -->

The same bytes-part check applies to `regex`.

<!-- fmt:off -->

```py
import regex
regex.match(
    # snapshot: unraw-re-pattern
    b'reak'
    br'eak'
)
```

```snapshot
error[RUF039]: First argument to `regex.match()` is not raw bytes literal
  --> src/mdtest_snippet.py:17:5
   |
17 |     b'reak'
   |     ^^^^^^^
help: Replace with raw bytes literal
   |
16 |     # snapshot: unraw-re-pattern
   -     b'reak'
17 +     rb'reak'
18 |     br'eak'
   |
```

<!-- fmt:on -->

Each non-raw part is reported for its split function.

<!-- fmt:off -->

```py
# snapshot: unraw-re-pattern
# snapshot: unraw-re-pattern
# snapshot: unraw-re-pattern
regex.split(''U"""w"""U'')
```

```snapshot
error[RUF039]: First argument to `regex.split()` is not raw string
  --> src/mdtest_snippet.py:23:13
   |
23 | regex.split(''U"""w"""U'')
   |             ^^
help: Replace with raw string
   |
22 | # snapshot: unraw-re-pattern
   - regex.split(''U"""w"""U'')
23 + regex.split(r''U"""w"""U'')
24 | # snapshot: unraw-re-pattern
   |


error[RUF039]: First argument to `regex.split()` is not raw string
  --> src/mdtest_snippet.py:23:15
   |
23 | regex.split(''U"""w"""U'')
   |               ^^^^^^^^
help: Replace with raw string


error[RUF039]: First argument to `regex.split()` is not raw string
  --> src/mdtest_snippet.py:23:23
   |
23 | regex.split(''U"""w"""U'')
   |                       ^^^
help: Replace with raw string
```

<!-- fmt:on -->

Raw and non-raw parts can also be mixed in its substitution patterns.

<!-- fmt:off -->

```py
# snapshot: unraw-re-pattern
# snapshot: unraw-re-pattern
regex.subn("()"r' am I'"??")

```

```snapshot
error[RUF039]: First argument to `regex.subn()` is not raw string
  --> src/mdtest_snippet.py:26:12
   |
26 | regex.subn("()"r' am I'"??")
   |            ^^^^
help: Replace with raw string
   |
25 | # snapshot: unraw-re-pattern
   - regex.subn("()"r' am I'"??")
26 + regex.subn(r"()"r' am I'"??")
   |


error[RUF039]: First argument to `regex.subn()` is not raw string
  --> src/mdtest_snippet.py:26:24
   |
26 | regex.subn("()"r' am I'"??")
   |                        ^^^^
help: Replace with raw string
   |
25 | # snapshot: unraw-re-pattern
   - regex.subn("()"r' am I'"??")
26 + regex.subn("()"r' am I'r"??")
   |
```

<!-- fmt:on -->

## Implicitly concatenated `re` patterns

Each non-raw literal part is reported separately. The safe fix adds `r` without changing the quote style or combining parts.

<!-- fmt:off -->

```py
import re

re.compile(
    'implicit'  # snapshot: unraw-re-pattern
    'concatenation'  # error: [unraw-re-pattern] "First argument to `re.compile()` is not raw string"
)
```

```snapshot
error[RUF039]: First argument to `re.compile()` is not raw string
 --> src/mdtest_snippet.py:4:5
  |
4 |     'implicit'  # snapshot: unraw-re-pattern
  |     ^^^^^^^^^^
help: Replace with raw string
  |
3 | re.compile(
  -     'implicit'  # snapshot: unraw-re-pattern
4 +     r'implicit'  # snapshot: unraw-re-pattern
5 |     'concatenation'  # error: [unraw-re-pattern] "First argument to `re.compile()` is not raw string"
  |
```

```py
re.findall(
    r'''
    multiline
    '''
    # snapshot: unraw-re-pattern
    """
    concatenation
    """
)
```

```snapshot
error[RUF039]: First argument to `re.findall()` is not raw string
  --> src/mdtest_snippet.py:12:5
   |
12 | /     """
13 | |     concatenation
14 | |     """
   | |_______^
help: Replace with raw string
   |
11 |     # snapshot: unraw-re-pattern
   -     """
12 +     r"""
13 |     concatenation
   |
```

F-string patterns are accepted even when a Unicode-prefixed literal is adjacent. In an ordinary concatenation, a Unicode-prefixed literal is reported without a fix because `ur` is invalid syntax.

```py
re.finditer(
    f'(?P<{group}>Dynamic'
    r'\s+group'
    'name)'
)
re.fullmatch(
    u'n'r'''eadable'''
    f'much?'
)
```

```py
re.search(
    r''u''  # snapshot: unraw-re-pattern
    '''okay?'''  # snapshot: unraw-re-pattern
)
```

```snapshot
error[RUF039]: First argument to `re.search()` is not raw string
  --> src/mdtest_snippet.py:26:8
   |
26 |     r''u''  # snapshot: unraw-re-pattern
   |        ^^^
help: Replace with raw string


error[RUF039]: First argument to `re.search()` is not raw string
  --> src/mdtest_snippet.py:27:5
   |
27 |     '''okay?'''  # snapshot: unraw-re-pattern
   |     ^^^^^^^^^^^
help: Replace with raw string
   |
26 |     r''u''  # snapshot: unraw-re-pattern
   -     '''okay?'''  # snapshot: unraw-re-pattern
27 +     r'''okay?'''  # snapshot: unraw-re-pattern
28 | )
   |
```

Each part of an ordinary concatenation receives its own insertion.

```py
re.sub(
    "I''m o"  # snapshot: unraw-re-pattern
    'utta ideas'  # error: [unraw-re-pattern] "First argument to `re.sub()` is not raw string"
)
```

```snapshot
error[RUF039]: First argument to `re.sub()` is not raw string
  --> src/mdtest_snippet.py:30:5
   |
30 |     "I''m o"  # snapshot: unraw-re-pattern
   |     ^^^^^^^^
help: Replace with raw string
   |
29 | re.sub(
   -     "I''m o"  # snapshot: unraw-re-pattern
30 +     r"I''m o"  # snapshot: unraw-re-pattern
31 |     'utta ideas'  # error: [unraw-re-pattern] "First argument to `re.sub()` is not raw string"
   |
```

<!-- fmt:on -->

## Third-party `regex` patterns

The corresponding `regex` functions use the same per-part checks and fixes. Raw byte and string patterns are accepted.

<!-- fmt:off -->

```py
import regex

regex.compile(
    'implicit'  # snapshot: unraw-re-pattern
    'concatenation'  # error: [unraw-re-pattern] "First argument to `regex.compile()` is not raw string"
)
```

```snapshot
error[RUF039]: First argument to `regex.compile()` is not raw string
 --> src/mdtest_snippet.py:4:5
  |
4 |     'implicit'  # snapshot: unraw-re-pattern
  |     ^^^^^^^^^^
help: Replace with raw string
  |
3 | regex.compile(
  -     'implicit'  # snapshot: unraw-re-pattern
4 +     r'implicit'  # snapshot: unraw-re-pattern
5 |     'concatenation'  # error: [unraw-re-pattern] "First argument to `regex.compile()` is not raw string"
  |
```

```py
regex.findall(
    r'''
    multiline
    '''
    # error: [unraw-re-pattern] "First argument to `regex.findall()` is not raw string"
    """
    concatenation
    """
)
regex.finditer(
    f'(?P<{group}>Dynamic'
    r'\s+group'
    'name)'
)
regex.fullmatch(
    u'n'r'''eadable'''
    f'much?'
)
regex.search(
    r''u''  # error: [unraw-re-pattern] "First argument to `regex.search()` is not raw string"
    '''okay?'''  # error: [unraw-re-pattern] "First argument to `regex.search()` is not raw string"
)
regex.sub(
    "I''m o"  # error: [unraw-re-pattern] "First argument to `regex.sub()` is not raw string"
    'utta ideas'  # error: [unraw-re-pattern] "First argument to `regex.sub()` is not raw string"
)
```

```py
regex.template(
    r'''kitty says'''
    r""r''r""r'aw'r""
)
regex.splititer(
    r'r+r*r?'
)
regex.subf(
    rb"haha"
    br"ust go"
    br''br""br''
)
regex.subfn(br'I\s\nee*d\s[O0o]me\x20\Qoffe\E, ' br'b')
```

<!-- fmt:on -->

## Escapes and withheld fixes

Adding a raw prefix preserves the source spelling but can change how escapes are interpreted, so Ruff marks those fixes unsafe. It withholds a fix for escaped quotation marks, a trailing backslash, and octal escapes. The same checks apply to third-party `regex` functions.

<!-- fmt:off -->

```py
import re
import regex

# Errors
# snapshot: unraw-re-pattern
re.findall('si\ngle')
# snapshot: unraw-re-pattern
re.finditer("dou\ble")
# snapshot: unraw-re-pattern
re.fullmatch('''t\riple single''')
# snapshot: unraw-re-pattern
re.match("""\triple double""")
# snapshot: unraw-re-pattern
re.subn(b"""ytes are""", f"\u006e")

# snapshot: unraw-re-pattern
regex.findall('si\ngle')
# error: [unraw-re-pattern]
regex.finditer("dou\ble")
# error: [unraw-re-pattern]
regex.fullmatch('''t\riple single''')
# error: [unraw-re-pattern]
regex.match("""\triple double""")
# error: [unraw-re-pattern]
regex.subn(b"""ytes are""", f"\u006e")

# https://github.com/astral-sh/ruff/issues/16713
# snapshot: unraw-re-pattern
re.compile("\a\f\n\r\t\u27F2\U0001F0A1\v\x41")  # with unsafe fix
# snapshot: unraw-re-pattern
re.compile("\"")  # without fix
# snapshot: unraw-re-pattern
re.compile('\"')  # without fix
# snapshot: unraw-re-pattern
re.compile("\\")  # without fix
# snapshot: unraw-re-pattern
re.compile("\101")  # without fix
```

```snapshot
error[RUF039]: First argument to `re.findall()` is not raw string
 --> src/mdtest_snippet.py:6:12
  |
6 | re.findall('si\ngle')
  |            ^^^^^^^^^
help: Replace with raw string
  |
5 | # snapshot: unraw-re-pattern
  - re.findall('si\ngle')
6 + re.findall(r'si\ngle')
7 | # snapshot: unraw-re-pattern
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF039]: First argument to `re.finditer()` is not raw string
 --> src/mdtest_snippet.py:8:13
  |
8 | re.finditer("dou\ble")
  |             ^^^^^^^^^
help: Replace with raw string


error[RUF039]: First argument to `re.fullmatch()` is not raw string
  --> src/mdtest_snippet.py:10:14
   |
10 | re.fullmatch('''t\riple single''')
   |              ^^^^^^^^^^^^^^^^^^^^
help: Replace with raw string
   |
9  | # snapshot: unraw-re-pattern
   - re.fullmatch('''t\riple single''')
10 + re.fullmatch(r'''t\riple single''')
11 | # snapshot: unraw-re-pattern
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF039]: First argument to `re.match()` is not raw string
  --> src/mdtest_snippet.py:12:10
   |
12 | re.match("""\triple double""")
   |          ^^^^^^^^^^^^^^^^^^^^
help: Replace with raw string
   |
11 | # snapshot: unraw-re-pattern
   - re.match("""\triple double""")
12 + re.match(r"""\triple double""")
13 | # snapshot: unraw-re-pattern
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF039]: First argument to `re.subn()` is not raw bytes literal
  --> src/mdtest_snippet.py:14:9
   |
14 | re.subn(b"""ytes are""", f"\u006e")
   |         ^^^^^^^^^^^^^^^
help: Replace with raw bytes literal
   |
13 | # snapshot: unraw-re-pattern
   - re.subn(b"""ytes are""", f"\u006e")
14 + re.subn(rb"""ytes are""", f"\u006e")
15 |
   |


error[RUF039]: First argument to `regex.findall()` is not raw string
  --> src/mdtest_snippet.py:17:15
   |
17 | regex.findall('si\ngle')
   |               ^^^^^^^^^
help: Replace with raw string
   |
16 | # snapshot: unraw-re-pattern
   - regex.findall('si\ngle')
17 + regex.findall(r'si\ngle')
18 | # error: [unraw-re-pattern]
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF039]: First argument to `re.compile()` is not raw string
  --> src/mdtest_snippet.py:29:12
   |
29 | re.compile("\a\f\n\r\t\u27F2\U0001F0A1\v\x41")  # with unsafe fix
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with raw string
   |
28 | # snapshot: unraw-re-pattern
   - re.compile("\a\f\n\r\t\u27F2\U0001F0A1\v\x41")  # with unsafe fix
29 + re.compile(r"\a\f\n\r\t\u27F2\U0001F0A1\v\x41")  # with unsafe fix
30 | # snapshot: unraw-re-pattern
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF039]: First argument to `re.compile()` is not raw string
  --> src/mdtest_snippet.py:31:12
   |
31 | re.compile("\"")  # without fix
   |            ^^^^
help: Replace with raw string


error[RUF039]: First argument to `re.compile()` is not raw string
  --> src/mdtest_snippet.py:33:12
   |
33 | re.compile('\"')  # without fix
   |            ^^^^
help: Replace with raw string


error[RUF039]: First argument to `re.compile()` is not raw string
  --> src/mdtest_snippet.py:35:12
   |
35 | re.compile("\\")  # without fix
   |            ^^^^
help: Replace with raw string


error[RUF039]: First argument to `re.compile()` is not raw string
  --> src/mdtest_snippet.py:37:12
   |
37 | re.compile("\101")  # without fix
   |            ^^^^^^
help: Replace with raw string
```

<!-- fmt:on -->

## Escapes in concatenated patterns

Each literal in an implicitly concatenated regular expression gets its own diagnostic. Unicode escapes make the raw-prefix fix unsafe, while an already escaped backslash prevents Ruff from offering that fix.

<!-- fmt:off -->

```py
import re


# https://github.com/astral-sh/ruff/issues/16713
re.compile(
    # snapshot: unraw-re-pattern
    "["
    # snapshot: unraw-re-pattern
    "\U0001F600-\U0001F64F"  # emoticons
    # error: [unraw-re-pattern]
    "\U0001F300-\U0001F5FF"  # symbols & pictographs
    # error: [unraw-re-pattern]
    "\U0001F680-\U0001F6FF"  # transport & map symbols
    # error: [unraw-re-pattern]
    "\U0001F1E0-\U0001F1FF"  # flags (iOS)
    # error: [unraw-re-pattern]
    "\U00002702-\U000027B0"
    # error: [unraw-re-pattern]
    "\U000024C2-\U0001F251"
    # error: [unraw-re-pattern]
    "\u200d"  # zero width joiner
    # error: [unraw-re-pattern]
    "\u200c"  # zero width non-joiner
    # snapshot: unraw-re-pattern
    "\\u200c" # must not be escaped in a raw string
    # error: [unraw-re-pattern]
    "]+",
    flags=re.UNICODE,
)
```

```snapshot
error[RUF039]: First argument to `re.compile()` is not raw string
 --> src/mdtest_snippet.py:7:5
  |
7 |     "["
  |     ^^^
help: Replace with raw string
  |
6 |     # snapshot: unraw-re-pattern
  -     "["
7 +     r"["
8 |     # snapshot: unraw-re-pattern
  |


error[RUF039]: First argument to `re.compile()` is not raw string
 --> src/mdtest_snippet.py:9:5
  |
9 |     "\U0001F600-\U0001F64F"  # emoticons
  |     ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with raw string
   |
8  |     # snapshot: unraw-re-pattern
   -     "\U0001F600-\U0001F64F"  # emoticons
9  +     r"\U0001F600-\U0001F64F"  # emoticons
10 |     # error: [unraw-re-pattern]
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF039]: First argument to `re.compile()` is not raw string
  --> src/mdtest_snippet.py:25:5
   |
25 |     "\\u200c" # must not be escaped in a raw string
   |     ^^^^^^^^^
help: Replace with raw string
```

<!-- fmt:on -->
