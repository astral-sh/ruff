# Invalid escape sequences in f-strings and t-strings with CRLF line endings (`W605`)

```toml
target-version = "py315"
lint.select = ["W605"]
```

## Raw string prefixes

If the only escape is invalid, the fix makes the string raw.

```py
# snapshot: invalid-escape-sequence
regex = f"\.png$"
# snapshot: invalid-escape-sequence
regex = t"\.png$"
```

```snapshot
error[W605]: Invalid escape sequence: `\.`
 --> src/mdtest_snippet.py:2:11
  |
2 | regex = f"\.png$"
  |           ^^
help: Use a raw string literal
  |
1 | # snapshot: invalid-escape-sequence
  - regex = f"\.png$"
2 + regex = rf"\.png$"
3 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\.`
 --> src/mdtest_snippet.py:4:11
  |
4 | regex = t"\.png$"
  |           ^^
help: Use a raw string literal
  |
3 | # snapshot: invalid-escape-sequence
  - regex = t"\.png$"
4 + regex = rt"\.png$"
5 | f(
  |
```

When the string is an argument on its own line, the raw prefix goes after the indentation. The
diagnostic still points to the backslash.

```py
f(
    # snapshot: invalid-escape-sequence
    f"\_"
)
f(
    # snapshot: invalid-escape-sequence
    t"\_"
)
```

```snapshot
error[W605]: Invalid escape sequence: `\_`
 --> src/mdtest_snippet.py:7:7
  |
7 |     f"\_"
  |       ^^
help: Use a raw string literal
  |
6 |     # snapshot: invalid-escape-sequence
  -     f"\_"
7 +     rf"\_"
8 | )
  |

error[W605]: Invalid escape sequence: `\_`
  --> src/mdtest_snippet.py:11:7
   |
11 |     t"\_"
   |       ^^
help: Use a raw string literal
   |
10 |     # snapshot: invalid-escape-sequence
   -     t"\_"
11 +     rt"\_"
12 | )
   |
```

## Multiline strings

Whether one or several CRLF pairs precede the invalid escape, the diagnostic starts at the
backslash and the raw prefix goes before the opening quotes.

```py
# snapshot: invalid-escape-sequence
regex = f"""
\.png$
"""
# snapshot: invalid-escape-sequence
regex = t"""
\.png$
"""
```

```snapshot
error[W605]: Invalid escape sequence: `\.`
 --> src/mdtest_snippet.py:3:1
  |
3 | \.png$
  | ^^
help: Use a raw string literal
  |
1 | # snapshot: invalid-escape-sequence
  - regex = f"""
2 + regex = rf"""
3 | \.png$
  |

error[W605]: Invalid escape sequence: `\.`
 --> src/mdtest_snippet.py:7:1
  |
7 | \.png$
  | ^^
help: Use a raw string literal
  |
5 | # snapshot: invalid-escape-sequence
  - regex = t"""
6 + regex = rt"""
7 | \.png$
  |
```

Here `\_` occurs partway through the fourth line of each literal. We report the backslash at its
original column even after crossing three CRLF pairs.

```py
# snapshot: invalid-escape-sequence
f"""
multi-line
literal
with \_ somewhere
in the middle
"""
# snapshot: invalid-escape-sequence
t"""
multi-line
literal
with \_ somewhere
in the middle
"""
```

```snapshot
error[W605]: Invalid escape sequence: `\_`
  --> src/mdtest_snippet.py:13:6
   |
13 | with \_ somewhere
   |      ^^
help: Use a raw string literal
   |
9  | # snapshot: invalid-escape-sequence
   - f"""
10 + rf"""
11 | multi-line
   |

error[W605]: Invalid escape sequence: `\_`
  --> src/mdtest_snippet.py:20:6
   |
20 | with \_ somewhere
   |      ^^
help: Use a raw string literal
   |
16 | # snapshot: invalid-escape-sequence
   - t"""
17 + rt"""
18 | multi-line
   |
```

## Valid escapes and suppressed diagnostics

Raw strings and escaped backslashes are valid. A `noqa` on the closing line also suppresses a
diagnostic inside a multiline string.

```py
regex = rf"\.png$"
regex = f"\\.png$"
regex = rf"""
\.png$
"""
regex = rf"""
\\.png$
"""
s = f"\\"
regex = f"\w"  # noqa
regex = f"""
\w
"""  # noqa

regex = t"\\.png$"
s = t"\\"
regex = t"\w"  # noqa
regex = t"""
\w
"""  # noqa
```

## Mixed escapes

Making the whole string raw would change the meaning of `\n` or `\\`. The fix escapes only the
invalid backslash.

```py
# snapshot: invalid-escape-sequence
value = f"new line\nand invalid escape \_ here"
# snapshot: invalid-escape-sequence
value = t"new line\nand invalid escape \_ here"
# snapshot: invalid-escape-sequence
regex = f"\\\_"
# snapshot: invalid-escape-sequence
regex = t"\\\_"
```

```snapshot
error[W605]: Invalid escape sequence: `\_`
 --> src/mdtest_snippet.py:2:40
  |
2 | value = f"new line\nand invalid escape \_ here"
  |                                        ^^
help: Add backslash to escape sequence
  |
1 | # snapshot: invalid-escape-sequence
  - value = f"new line\nand invalid escape \_ here"
2 + value = f"new line\nand invalid escape \\_ here"
3 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\_`
 --> src/mdtest_snippet.py:4:40
  |
4 | value = t"new line\nand invalid escape \_ here"
  |                                        ^^
help: Add backslash to escape sequence
  |
3 | # snapshot: invalid-escape-sequence
  - value = t"new line\nand invalid escape \_ here"
4 + value = t"new line\nand invalid escape \\_ here"
5 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\_`
 --> src/mdtest_snippet.py:6:13
  |
6 | regex = f"\\\_"
  |             ^^
help: Add backslash to escape sequence
  |
5 | # snapshot: invalid-escape-sequence
  - regex = f"\\\_"
6 + regex = f"\\\\_"
7 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\_`
 --> src/mdtest_snippet.py:8:13
  |
8 | regex = t"\\\_"
  |             ^^
help: Add backslash to escape sequence
  |
7 | # snapshot: invalid-escape-sequence
  - regex = t"\\\_"
8 + regex = t"\\\\_"
  |
```

## Braces and format specifications

A backslash doesn't escape a brace, even inside a format specification.

```py
# snapshot: invalid-escape-sequence
value = f"\{{1}}"
# snapshot: invalid-escape-sequence
value = f"\{1}"
# snapshot: invalid-escape-sequence
value = f"{1:\}"
# snapshot: invalid-escape-sequence
value = t"\{{1}}"
# snapshot: invalid-escape-sequence
value = t"\{1}"
# snapshot: invalid-escape-sequence
value = t"{1:\}"
```

```snapshot
error[W605]: Invalid escape sequence: `\{`
 --> src/mdtest_snippet.py:2:11
  |
2 | value = f"\{{1}}"
  |           ^^
help: Use a raw string literal
  |
1 | # snapshot: invalid-escape-sequence
  - value = f"\{{1}}"
2 + value = rf"\{{1}}"
3 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\{`
 --> src/mdtest_snippet.py:4:11
  |
4 | value = f"\{1}"
  |           ^^
help: Use a raw string literal
  |
3 | # snapshot: invalid-escape-sequence
  - value = f"\{1}"
4 + value = rf"\{1}"
5 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\}`
 --> src/mdtest_snippet.py:6:14
  |
6 | value = f"{1:\}"
  |              ^^
help: Use a raw string literal
  |
5 | # snapshot: invalid-escape-sequence
  - value = f"{1:\}"
6 + value = rf"{1:\}"
7 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\{`
 --> src/mdtest_snippet.py:8:11
  |
8 | value = t"\{{1}}"
  |           ^^
help: Use a raw string literal
  |
7 | # snapshot: invalid-escape-sequence
  - value = t"\{{1}}"
8 + value = rt"\{{1}}"
9 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\{`
  --> src/mdtest_snippet.py:10:11
   |
10 | value = t"\{1}"
   |           ^^
help: Use a raw string literal
   |
9  | # snapshot: invalid-escape-sequence
   - value = t"\{1}"
10 + value = rt"\{1}"
11 | # snapshot: invalid-escape-sequence
   |

error[W605]: Invalid escape sequence: `\}`
  --> src/mdtest_snippet.py:12:14
   |
12 | value = t"{1:\}"
   |              ^^
help: Use a raw string literal
   |
11 | # snapshot: invalid-escape-sequence
   - value = t"{1:\}"
12 + value = rt"{1:\}"
13 | value = rf"\{{1}}"
   |
```

The same backslashes are valid in raw strings.

```py
value = rf"\{{1}}"
value = rf"\{1}"
value = rf"{1:\}"
value = rt"\{{1}}"
value = rt"\{1}"
value = rt"{1:\}"
```

## Nested strings

A raw prefix on the outer string doesn't apply to a string inside a replacement field. Even
when both strings use double quotes, we report `\{` in the inner string and insert `r` just
before its `f` or `t`.

<!-- fmt:off -->

```py
# snapshot: invalid-escape-sequence
value = f"{f"\{1}"}"
# snapshot: invalid-escape-sequence
value = rf"{f"\{1}"}"
# snapshot: invalid-escape-sequence
value = t"{t"\{1}"}"
# snapshot: invalid-escape-sequence
value = rt"{t"\{1}"}"
```

<!-- fmt:on -->

```snapshot
error[W605]: Invalid escape sequence: `\{`
 --> src/mdtest_snippet.py:2:14
  |
2 | value = f"{f"\{1}"}"
  |              ^^
help: Use a raw string literal
  |
1 | # snapshot: invalid-escape-sequence
  - value = f"{f"\{1}"}"
2 + value = f"{rf"\{1}"}"
3 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\{`
 --> src/mdtest_snippet.py:4:15
  |
4 | value = rf"{f"\{1}"}"
  |               ^^
help: Use a raw string literal
  |
3 | # snapshot: invalid-escape-sequence
  - value = rf"{f"\{1}"}"
4 + value = rf"{rf"\{1}"}"
5 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\{`
 --> src/mdtest_snippet.py:6:14
  |
6 | value = t"{t"\{1}"}"
  |              ^^
help: Use a raw string literal
  |
5 | # snapshot: invalid-escape-sequence
  - value = t"{t"\{1}"}"
6 + value = t"{rt"\{1}"}"
7 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\{`
 --> src/mdtest_snippet.py:8:15
  |
8 | value = rt"{t"\{1}"}"
  |               ^^
help: Use a raw string literal
  |
7 | # snapshot: invalid-escape-sequence
  - value = rt"{t"\{1}"}"
8 + value = rt"{rt"\{1}"}"
9 | value = f"{rf"\{1}"}"
  |
```

When the inner string itself is raw, the backslash before `{` is fine even though the outer
string isn't raw.

<!-- fmt:off -->

```py
value = f"{rf"\{1}"}"
value = t"{rt"\{1}"}"
```

<!-- fmt:on -->

## Positions after doubled braces

[Doubled braces](https://github.com/astral-sh/ruff/issues/10434) represent a single brace in
the value. The diagnostic and fix must account for both source characters and any multibyte text
before the escape.

```py
# snapshot: invalid-escape-sequence
f"{{}}+-\d"
# snapshot: invalid-escape-sequence
f"\n{{}}+-\d+"
# snapshot: invalid-escape-sequence
f"\n{{}}�+-\d+"
# snapshot: invalid-escape-sequence
t"{{}}+-\d"
# snapshot: invalid-escape-sequence
t"\n{{}}+-\d+"
# snapshot: invalid-escape-sequence
t"\n{{}}�+-\d+"
```

```snapshot
error[W605]: Invalid escape sequence: `\d`
 --> src/mdtest_snippet.py:2:9
  |
2 | f"{{}}+-\d"
  |         ^^
help: Use a raw string literal
  |
1 | # snapshot: invalid-escape-sequence
  - f"{{}}+-\d"
2 + rf"{{}}+-\d"
3 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\d`
 --> src/mdtest_snippet.py:4:11
  |
4 | f"\n{{}}+-\d+"
  |           ^^
help: Add backslash to escape sequence
  |
3 | # snapshot: invalid-escape-sequence
  - f"\n{{}}+-\d+"
4 + f"\n{{}}+-\\d+"
5 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\d`
 --> src/mdtest_snippet.py:6:12
  |
6 | f"\n{{}}�+-\d+"
  |            ^^
help: Add backslash to escape sequence
  |
5 | # snapshot: invalid-escape-sequence
  - f"\n{{}}�+-\d+"
6 + f"\n{{}}�+-\\d+"
7 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\d`
 --> src/mdtest_snippet.py:8:9
  |
8 | t"{{}}+-\d"
  |         ^^
help: Use a raw string literal
  |
7 | # snapshot: invalid-escape-sequence
  - t"{{}}+-\d"
8 + rt"{{}}+-\d"
9 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\d`
  --> src/mdtest_snippet.py:10:11
   |
10 | t"\n{{}}+-\d+"
   |           ^^
help: Add backslash to escape sequence
   |
9  | # snapshot: invalid-escape-sequence
   - t"\n{{}}+-\d+"
10 + t"\n{{}}+-\\d+"
11 | # snapshot: invalid-escape-sequence
   |

error[W605]: Invalid escape sequence: `\d`
  --> src/mdtest_snippet.py:12:12
   |
12 | t"\n{{}}�+-\d+"
   |            ^^
help: Add backslash to escape sequence
   |
11 | # snapshot: invalid-escape-sequence
   - t"\n{{}}�+-\d+"
12 + t"\n{{}}�+-\\d+"
   |
```

## Escapes between replacement fields

A [valid newline escape](https://github.com/astral-sh/ruff/issues/11491) elsewhere in the string
rules out a raw prefix, even when a replacement field separates the two escapes.

```py
total = 10
ok = 7
incomplete = 3
# snapshot: invalid-escape-sequence
s = f"TOTAL: {total}\nOK: {ok}\INCOMPLETE: {incomplete}\n"
# snapshot: invalid-escape-sequence
s = t"TOTAL: {total}\nOK: {ok}\INCOMPLETE: {incomplete}\n"
```

```snapshot
error[W605]: Invalid escape sequence: `\I`
 --> src/mdtest_snippet.py:5:31
  |
5 | s = f"TOTAL: {total}\nOK: {ok}\INCOMPLETE: {incomplete}\n"
  |                               ^^
help: Add backslash to escape sequence
  |
4 | # snapshot: invalid-escape-sequence
  - s = f"TOTAL: {total}\nOK: {ok}\INCOMPLETE: {incomplete}\n"
5 + s = f"TOTAL: {total}\nOK: {ok}\\INCOMPLETE: {incomplete}\n"
6 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\I`
 --> src/mdtest_snippet.py:7:31
  |
7 | s = t"TOTAL: {total}\nOK: {ok}\INCOMPLETE: {incomplete}\n"
  |                               ^^
help: Add backslash to escape sequence
  |
6 | # snapshot: invalid-escape-sequence
  - s = t"TOTAL: {total}\nOK: {ok}\INCOMPLETE: {incomplete}\n"
7 + s = t"TOTAL: {total}\nOK: {ok}\\INCOMPLETE: {incomplete}\n"
  |
```

## Debug expressions

The invalid escape belongs to the string inside the debug expression.

```py
# snapshot: invalid-escape-sequence
t = f"{'\InHere'=}"
# snapshot: invalid-escape-sequence
t = t"{'\InHere'=}"
```

```snapshot
error[W605]: Invalid escape sequence: `\I`
 --> src/mdtest_snippet.py:2:9
  |
2 | t = f"{'\InHere'=}"
  |         ^^
help: Use a raw string literal
  |
1 | # snapshot: invalid-escape-sequence
  - t = f"{'\InHere'=}"
2 + t = f"{r'\InHere'=}"
3 | # snapshot: invalid-escape-sequence
  |

error[W605]: Invalid escape sequence: `\I`
 --> src/mdtest_snippet.py:4:9
  |
4 | t = t"{'\InHere'=}"
  |         ^^
help: Use a raw string literal
  |
3 | # snapshot: invalid-escape-sequence
  - t = t"{'\InHere'=}"
4 + t = t"{r'\InHere'=}"
  |
```
