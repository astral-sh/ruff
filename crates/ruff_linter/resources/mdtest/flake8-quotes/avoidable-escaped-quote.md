# `avoidable-escaped-quote` (`Q003`)

```toml
target-version = "py315"
lint.select = ["Q003"]
lint.flake8-quotes.inline-quotes = "double"
```

## Adjacent empty single-quoted strings

Changing outer double quotes to single quotes directly after an empty single-quoted string would
form a triple-quoted string, so the fix inserts a separating space.

<!-- fmt:off -->

```py
# snapshot: avoidable-escaped-quote
print(''"\"")
# snapshot: avoidable-escaped-quote
print(''"\""'''''')  # ''')
# snapshot: avoidable-escaped-quote
print(r''"\"")
# snapshot: avoidable-escaped-quote
print(u''"\"")
# snapshot: avoidable-escaped-quote
print(f''"\"")
# snapshot: avoidable-escaped-quote
print('a'''"\"")
# snapshot: avoidable-escaped-quote
print(f"""{''"\""}""")
```

```snapshot
error[Q003]: Change outer quotes to avoid escaping inner quotes
 --> src/mdtest_snippet.py:2:9
  |
2 | print(''"\"")
  |         ^^^^
help: Change outer quotes to avoid escaping inner quotes
  |
1 | # snapshot: avoidable-escaped-quote
  - print(''"\"")
2 + print('' '"')
3 | # snapshot: avoidable-escaped-quote
  |

error[Q003]: Change outer quotes to avoid escaping inner quotes
 --> src/mdtest_snippet.py:4:9
  |
4 | print(''"\""'''''')  # ''')
  |         ^^^^
help: Change outer quotes to avoid escaping inner quotes
  |
3 | # snapshot: avoidable-escaped-quote
  - print(''"\""'''''')  # ''')
4 + print('' '"''''''')  # ''')
5 | # snapshot: avoidable-escaped-quote
  |

error[Q003]: Change outer quotes to avoid escaping inner quotes
 --> src/mdtest_snippet.py:6:10
  |
6 | print(r''"\"")
  |          ^^^^
help: Change outer quotes to avoid escaping inner quotes
  |
5 | # snapshot: avoidable-escaped-quote
  - print(r''"\"")
6 + print(r'' '"')
7 | # snapshot: avoidable-escaped-quote
  |

error[Q003]: Change outer quotes to avoid escaping inner quotes
 --> src/mdtest_snippet.py:8:10
  |
8 | print(u''"\"")
  |          ^^^^
help: Change outer quotes to avoid escaping inner quotes
  |
7 | # snapshot: avoidable-escaped-quote
  - print(u''"\"")
8 + print(u'' '"')
9 | # snapshot: avoidable-escaped-quote
  |

error[Q003]: Change outer quotes to avoid escaping inner quotes
  --> src/mdtest_snippet.py:10:10
   |
10 | print(f''"\"")
   |          ^^^^
help: Change outer quotes to avoid escaping inner quotes
   |
9  | # snapshot: avoidable-escaped-quote
   - print(f''"\"")
10 + print(f'' '"')
11 | # snapshot: avoidable-escaped-quote
   |

error[Q003]: Change outer quotes to avoid escaping inner quotes
  --> src/mdtest_snippet.py:12:12
   |
12 | print('a'''"\"")
   |            ^^^^
help: Change outer quotes to avoid escaping inner quotes
   |
11 | # snapshot: avoidable-escaped-quote
   - print('a'''"\"")
12 + print('a''' '"')
13 | # snapshot: avoidable-escaped-quote
   |

error[Q003]: Change outer quotes to avoid escaping inner quotes
  --> src/mdtest_snippet.py:14:14
   |
14 | print(f"""{''"\""}""")
   |              ^^^^
help: Change outer quotes to avoid escaping inner quotes
   |
13 | # snapshot: avoidable-escaped-quote
   - print(f"""{''"\""}""")
14 + print(f"""{'' '"'}""")
   |
```

<!-- fmt:on -->

## Cases that do not need a leading space

No space is inserted when there is already whitespace, the string has a prefix, or the preceding
literal is triple-quoted or non-empty.

<!-- fmt:off -->

```py
# snapshot: avoidable-escaped-quote
print('' "\"")
# snapshot: avoidable-escaped-quote
print(''u"\"")
# snapshot: avoidable-escaped-quote
print('''a'''"\"")
# snapshot: avoidable-escaped-quote
print(''''''"\"")
# snapshot: avoidable-escaped-quote
print(r'\''"\"")
```

```snapshot
error[Q003]: Change outer quotes to avoid escaping inner quotes
 --> src/mdtest_snippet.py:2:10
  |
2 | print('' "\"")
  |          ^^^^
help: Change outer quotes to avoid escaping inner quotes
  |
1 | # snapshot: avoidable-escaped-quote
  - print('' "\"")
2 + print('' '"')
3 | # snapshot: avoidable-escaped-quote
  |

error[Q003]: Change outer quotes to avoid escaping inner quotes
 --> src/mdtest_snippet.py:4:9
  |
4 | print(''u"\"")
  |         ^^^^^
help: Change outer quotes to avoid escaping inner quotes
  |
3 | # snapshot: avoidable-escaped-quote
  - print(''u"\"")
4 + print(''u'"')
5 | # snapshot: avoidable-escaped-quote
  |

error[Q003]: Change outer quotes to avoid escaping inner quotes
 --> src/mdtest_snippet.py:6:14
  |
6 | print('''a'''"\"")
  |              ^^^^
help: Change outer quotes to avoid escaping inner quotes
  |
5 | # snapshot: avoidable-escaped-quote
  - print('''a'''"\"")
6 + print('''a''''"')
7 | # snapshot: avoidable-escaped-quote
  |

error[Q003]: Change outer quotes to avoid escaping inner quotes
 --> src/mdtest_snippet.py:8:13
  |
8 | print(''''''"\"")
  |             ^^^^
help: Change outer quotes to avoid escaping inner quotes
  |
7 | # snapshot: avoidable-escaped-quote
  - print(''''''"\"")
8 + print('''''''"')
9 | # snapshot: avoidable-escaped-quote
  |

error[Q003]: Change outer quotes to avoid escaping inner quotes
  --> src/mdtest_snippet.py:10:12
   |
10 | print(r'\''"\"")
   |            ^^^^
help: Change outer quotes to avoid escaping inner quotes
   |
9  | # snapshot: avoidable-escaped-quote
   - print(r'\''"\"")
10 + print(r'\'''"')
   |
```

<!-- fmt:on -->

## Adjacent empty double-quoted strings

```toml
target-version = "py315"
lint.select = ["Q003"]
lint.flake8-quotes.inline-quotes = "single"
```

The same separation applies when changing outer single quotes to double quotes directly after an
empty double-quoted string.

<!-- fmt:off -->

```py
# snapshot: avoidable-escaped-quote
print(""'\'')
# snapshot: avoidable-escaped-quote
print(r""'\'')
# snapshot: avoidable-escaped-quote
print(f""'\'')
# snapshot: avoidable-escaped-quote
print("a"""'\'')
```

```snapshot
error[Q003]: Change outer quotes to avoid escaping inner quotes
 --> src/mdtest_snippet.py:2:9
  |
2 | print(""'\'')
  |         ^^^^
help: Change outer quotes to avoid escaping inner quotes
  |
1 | # snapshot: avoidable-escaped-quote
  - print(""'\'')
2 + print("" "'")
3 | # snapshot: avoidable-escaped-quote
  |

error[Q003]: Change outer quotes to avoid escaping inner quotes
 --> src/mdtest_snippet.py:4:10
  |
4 | print(r""'\'')
  |          ^^^^
help: Change outer quotes to avoid escaping inner quotes
  |
3 | # snapshot: avoidable-escaped-quote
  - print(r""'\'')
4 + print(r"" "'")
5 | # snapshot: avoidable-escaped-quote
  |

error[Q003]: Change outer quotes to avoid escaping inner quotes
 --> src/mdtest_snippet.py:6:10
  |
6 | print(f""'\'')
  |          ^^^^
help: Change outer quotes to avoid escaping inner quotes
  |
5 | # snapshot: avoidable-escaped-quote
  - print(f""'\'')
6 + print(f"" "'")
7 | # snapshot: avoidable-escaped-quote
  |

error[Q003]: Change outer quotes to avoid escaping inner quotes
 --> src/mdtest_snippet.py:8:12
  |
8 | print("a"""'\'')
  |            ^^^^
help: Change outer quotes to avoid escaping inner quotes
  |
7 | # snapshot: avoidable-escaped-quote
  - print("a"""'\'')
8 + print("a""" "'")
  |
```

<!-- fmt:on -->

## Combined with `Q000`

```toml
target-version = "py315"
lint.select = ["Q000", "Q003"]
lint.flake8-quotes.inline-quotes = "double"
```

<!-- fmt:off -->

```py
# snapshot: bad-quotes-inline-string
# snapshot: avoidable-escaped-quote
print(''"\"")
```

```snapshot
error[Q000]: Single quotes found but double quotes preferred
 --> src/mdtest_snippet.py:3:7
  |
3 | print(''"\"")
  |       ^^
help: Replace single quotes with double quotes

error[Q003]: Change outer quotes to avoid escaping inner quotes
 --> src/mdtest_snippet.py:3:9
  |
3 | print(''"\"")
  |         ^^^^
help: Change outer quotes to avoid escaping inner quotes
  |
2 | # snapshot: avoidable-escaped-quote
  - print(''"\"")
3 + print('' '"')
  |
```

<!-- fmt:on -->
