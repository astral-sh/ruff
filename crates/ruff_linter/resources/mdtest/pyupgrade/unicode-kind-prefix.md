# `unicode-kind-prefix` (`UP025`)

<!-- fmt:off -->

```toml
target-version = "py315"
lint.select = ["UP025"]
```

## String prefixes and adjacency

In Python 3, strings are Unicode by default. Ruff safely removes the unnecessary `u` prefix while
retaining the original quotes.

```py
# snapshot: unicode-kind-prefix
u"Hello"

```

```snapshot
error[UP025]: Remove unicode literals from strings
 --> src/mdtest_snippet.py:2:1
  |
2 | u"Hello"
  | ^^^^^^^^
help: Remove unicode prefix
  |
1 | # snapshot: unicode-kind-prefix
  - u"Hello"
2 + "Hello"
3 |
  |
```

```py
# snapshot: unicode-kind-prefix
x = u"Hello"  # UP025

```

```snapshot
error[UP025]: Remove unicode literals from strings
 --> src/mdtest_snippet.py:5:5
  |
5 | x = u"Hello"  # UP025
  |     ^^^^^^^^
help: Remove unicode prefix
  |
4 | # snapshot: unicode-kind-prefix
  - x = u"Hello"  # UP025
5 + x = "Hello"  # UP025
6 |
  |
```

```py
# snapshot: unicode-kind-prefix
u'world'  # UP025

```

```snapshot
error[UP025]: Remove unicode literals from strings
 --> src/mdtest_snippet.py:8:1
  |
8 | u'world'  # UP025
  | ^^^^^^^^
help: Remove unicode prefix
  |
7 | # snapshot: unicode-kind-prefix
  - u'world'  # UP025
8 + 'world'  # UP025
9 |
  |
```

```py
# snapshot: unicode-kind-prefix
print(u"Hello")  # UP025

# error: 7 [unicode-kind-prefix] "Remove unicode literals from strings"
print(u'world')  # UP025

```

```snapshot
error[UP025]: Remove unicode literals from strings
  --> src/mdtest_snippet.py:11:7
   |
11 | print(u"Hello")  # UP025
   |       ^^^^^^^^
help: Remove unicode prefix
   |
10 | # snapshot: unicode-kind-prefix
   - print(u"Hello")  # UP025
11 + print("Hello")  # UP025
12 |
   |
```

Each prefixed literal in a call is checked separately, including uppercase `U` and keyword arguments.

```py
import foo

# snapshot: unicode-kind-prefix
# snapshot: unicode-kind-prefix
# snapshot: unicode-kind-prefix
# snapshot: unicode-kind-prefix
foo(u"Hello", U"world", a=u"Hello", b=u"world")  # UP025

```

```snapshot
error[UP025]: Remove unicode literals from strings
  --> src/mdtest_snippet.py:22:5
   |
22 | foo(u"Hello", U"world", a=u"Hello", b=u"world")  # UP025
   |     ^^^^^^^^
help: Remove unicode prefix
   |
21 | # snapshot: unicode-kind-prefix
   - foo(u"Hello", U"world", a=u"Hello", b=u"world")  # UP025
22 + foo("Hello", U"world", a=u"Hello", b=u"world")  # UP025
23 |
   |


error[UP025]: Remove unicode literals from strings
  --> src/mdtest_snippet.py:22:15
   |
22 | foo(u"Hello", U"world", a=u"Hello", b=u"world")  # UP025
   |               ^^^^^^^^
help: Remove unicode prefix
   |
21 | # snapshot: unicode-kind-prefix
   - foo(u"Hello", U"world", a=u"Hello", b=u"world")  # UP025
22 + foo(u"Hello", "world", a=u"Hello", b=u"world")  # UP025
23 |
   |


error[UP025]: Remove unicode literals from strings
  --> src/mdtest_snippet.py:22:27
   |
22 | foo(u"Hello", U"world", a=u"Hello", b=u"world")  # UP025
   |                           ^^^^^^^^
help: Remove unicode prefix
   |
21 | # snapshot: unicode-kind-prefix
   - foo(u"Hello", U"world", a=u"Hello", b=u"world")  # UP025
22 + foo(u"Hello", U"world", a="Hello", b=u"world")  # UP025
23 |
   |


error[UP025]: Remove unicode literals from strings
  --> src/mdtest_snippet.py:22:39
   |
22 | foo(u"Hello", U"world", a=u"Hello", b=u"world")  # UP025
   |                                       ^^^^^^^^
help: Remove unicode prefix
   |
21 | # snapshot: unicode-kind-prefix
   - foo(u"Hello", U"world", a=u"Hello", b=u"world")  # UP025
22 + foo(u"Hello", U"world", a=u"Hello", b="world")  # UP025
23 |
   |
```

Single and triple quote styles remain unchanged.

```py
# Retain quotes when fixing.
# snapshot: unicode-kind-prefix
x = u'hello'  # UP025
```

```snapshot
error[UP025]: Remove unicode literals from strings
  --> src/mdtest_snippet.py:26:5
   |
26 | x = u'hello'  # UP025
   |     ^^^^^^^^
help: Remove unicode prefix
   |
25 | # snapshot: unicode-kind-prefix
   - x = u'hello'  # UP025
26 + x = 'hello'  # UP025
27 | # snapshot: unicode-kind-prefix
   |
```

```py
# snapshot: unicode-kind-prefix
x = u"""hello"""  # UP025
```

```snapshot
error[UP025]: Remove unicode literals from strings
  --> src/mdtest_snippet.py:28:5
   |
28 | x = u"""hello"""  # UP025
   |     ^^^^^^^^^^^^
help: Remove unicode prefix
   |
27 | # snapshot: unicode-kind-prefix
   - x = u"""hello"""  # UP025
28 + x = """hello"""  # UP025
29 | # snapshot: unicode-kind-prefix
   |
```

```py
# snapshot: unicode-kind-prefix
x = u'''hello'''  # UP025
```

```snapshot
error[UP025]: Remove unicode literals from strings
  --> src/mdtest_snippet.py:30:5
   |
30 | x = u'''hello'''  # UP025
   |     ^^^^^^^^^^^^
help: Remove unicode prefix
   |
29 | # snapshot: unicode-kind-prefix
   - x = u'''hello'''  # UP025
30 + x = '''hello'''  # UP025
31 | # error: 5 [unicode-kind-prefix] "Remove unicode literals from strings"
   |
```

The prefix is removed from a literal containing embedded quotes, too. A name spelled `u` is
unrelated to a string prefix, and an ordinary string needs no change.

```py
# error: 5 [unicode-kind-prefix] "Remove unicode literals from strings"
x = u'Hello "World"'  # UP025

u = "Hello"  # OK
u = u  # OK

def hello():
    return"Hello"  # OK

```

When an f-string is adjacent to a prefixed literal, removing the prefix may require a separating space.

```py
f"foo"u"bar"  # snapshot: unicode-kind-prefix
```

```snapshot
error[UP025]: Remove unicode literals from strings
  --> src/mdtest_snippet.py:40:7
   |
40 | f"foo"u"bar"  # snapshot: unicode-kind-prefix
   |       ^^^^^^
help: Remove unicode prefix
   |
39 |
   - f"foo"u"bar"  # snapshot: unicode-kind-prefix
40 + f"foo" "bar"  # snapshot: unicode-kind-prefix
41 | f"foo" u"bar"  # snapshot: unicode-kind-prefix
   |
```

```py
f"foo" u"bar"  # snapshot: unicode-kind-prefix

```

```snapshot
error[UP025]: Remove unicode literals from strings
  --> src/mdtest_snippet.py:41:8
   |
41 | f"foo" u"bar"  # snapshot: unicode-kind-prefix
   |        ^^^^^^
help: Remove unicode prefix
   |
40 | f"foo"u"bar"  # snapshot: unicode-kind-prefix
   - f"foo" u"bar"  # snapshot: unicode-kind-prefix
41 + f"foo" "bar"  # snapshot: unicode-kind-prefix
42 |
   |
```

Adjacent string tokens retain a separator when removing the prefix would otherwise merge their quotes.

```py
# https://github.com/astral-sh/ruff/issues/18895
# snapshot: unicode-kind-prefix
""u""
```

```snapshot
error[UP025]: Remove unicode literals from strings
  --> src/mdtest_snippet.py:45:3
   |
45 | ""u""
   |   ^^^
help: Remove unicode prefix
   |
44 | # snapshot: unicode-kind-prefix
   - ""u""
45 + "" ""
46 | # error: 3 [unicode-kind-prefix] "Remove unicode literals from strings"
   |
```

```py
# error: 3 [unicode-kind-prefix] "Remove unicode literals from strings"
""u"hi"
```

```py
# snapshot: unicode-kind-prefix
""""""""""""""""""""u"hi"
```

```snapshot
error[UP025]: Remove unicode literals from strings
  --> src/mdtest_snippet.py:49:21
   |
49 | """"""""""""""""""""u"hi"
   |                     ^^^^^
help: Remove unicode prefix
   |
48 | # snapshot: unicode-kind-prefix
   - """"""""""""""""""""u"hi"
49 + """""""""""""""""""" "hi"
50 | # snapshot: unicode-kind-prefix
   |
```

```py
# snapshot: unicode-kind-prefix
""U"helloooo"
```

```snapshot
error[UP025]: Remove unicode literals from strings
  --> src/mdtest_snippet.py:51:3
   |
51 | ""U"helloooo"
   |   ^^^^^^^^^^^
help: Remove unicode prefix
   |
50 | # snapshot: unicode-kind-prefix
   - ""U"helloooo"
51 + "" "helloooo"
   |
```
