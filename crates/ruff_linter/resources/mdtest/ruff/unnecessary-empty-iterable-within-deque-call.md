# `unnecessary-empty-iterable-within-deque-call` (`RUF037`)

```toml
target-version = "py315"
lint.select = ["RUF037"]
```

## Empty deque iterables

Constructing a `collections.deque` with an empty iterable is reported. The safe fix removes that
argument and retains a keyword `maxlen`.

```py
import collections
from collections import deque


def f():
    # snapshot: unnecessary-empty-iterable-within-deque-call
    queue = collections.deque([])  # RUF037


def f():
    # snapshot: unnecessary-empty-iterable-within-deque-call
    queue = collections.deque([], maxlen=10)  # RUF037
```

```snapshot
error[RUF037]: Unnecessary empty iterable within a deque call
 --> src/mdtest_snippet.py:7:13
  |
7 |     queue = collections.deque([])  # RUF037
  |             ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `deque()`
  |
6 |     # snapshot: unnecessary-empty-iterable-within-deque-call
  -     queue = collections.deque([])  # RUF037
7 +     queue = collections.deque()  # RUF037
8 |
  |


error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:12:13
   |
12 |     queue = collections.deque([], maxlen=10)  # RUF037
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `deque(maxlen=...)`
   |
11 |     # snapshot: unnecessary-empty-iterable-within-deque-call
   -     queue = collections.deque([], maxlen=10)  # RUF037
12 +     queue = collections.deque(maxlen=10)  # RUF037
13 | def f():
   |
```

A directly imported `deque` recognizes empty list, tuple, dictionary, and builtin `set()`
arguments.

```py
def f():
    # snapshot: unnecessary-empty-iterable-within-deque-call
    queue = deque([])  # RUF037


def f():
    # snapshot: unnecessary-empty-iterable-within-deque-call
    queue = deque(())  # RUF037


def f():
    # error: 13 [unnecessary-empty-iterable-within-deque-call] "Unnecessary empty iterable within a deque call"
    queue = deque({})  # RUF037


def f():
    # snapshot: unnecessary-empty-iterable-within-deque-call
    queue = deque(set())  # RUF037
```

```snapshot
error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:15:13
   |
15 |     queue = deque([])  # RUF037
   |             ^^^^^^^^^
help: Replace with `deque()`
   |
14 |     # snapshot: unnecessary-empty-iterable-within-deque-call
   -     queue = deque([])  # RUF037
15 +     queue = deque()  # RUF037
16 |
   |


error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:20:13
   |
20 |     queue = deque(())  # RUF037
   |             ^^^^^^^^^
help: Replace with `deque()`
   |
19 |     # snapshot: unnecessary-empty-iterable-within-deque-call
   -     queue = deque(())  # RUF037
20 +     queue = deque()  # RUF037
21 |
   |


error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:30:13
   |
30 |     queue = deque(set())  # RUF037
   |             ^^^^^^^^^^^^
help: Replace with `deque()`
   |
29 |     # snapshot: unnecessary-empty-iterable-within-deque-call
   -     queue = deque(set())  # RUF037
30 +     queue = deque()  # RUF037
31 | def f():
   |
```

A shadowed `deque` name is not recognized as the library class, and a shadowed `set` is not
recognized as the builtin.

```py
def f():
    class FakeDeque:
        pass

    deque = FakeDeque
    queue = deque([])  # Ok


def f():
    class FakeSet:
        pass

    set = FakeSet
    queue = deque(set())  # Ok
```

A nonempty iterable or a call with no iterable is accepted.

```py
def f():
    queue = deque([1, 2])  # Ok


def f():
    queue = deque([1, 2], maxlen=10)  # Ok


def f():
    queue = deque()  # Ok
```

The fix preserves parentheses around the callee and the surrounding expression.

<!-- fmt:off -->

```py

def f():
    # snapshot: unnecessary-empty-iterable-within-deque-call
    x = 0 or(deque)([])
```

```snapshot
error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:58:13
   |
58 |     x = 0 or(deque)([])
   |             ^^^^^^^^^^^
help: Replace with `deque()`
   |
57 |     # snapshot: unnecessary-empty-iterable-within-deque-call
   -     x = 0 or(deque)([])
58 +     x = 0 or(deque)()
59 | def f():
   |
```

<!-- fmt:on -->

A starred positional argument makes the fix unavailable. An unpacked keyword argument or an
unknown keyword still receives an unsafe fix
([#18612](https://github.com/astral-sh/ruff/issues/18612)).

```py
def f():
    # snapshot: unnecessary-empty-iterable-within-deque-call
    deque([], *[10])  # RUF037 but no fix
    # snapshot: unnecessary-empty-iterable-within-deque-call
    deque([], **{"maxlen": 10})  # RUF037
    # snapshot: unnecessary-empty-iterable-within-deque-call
    deque([], foo=1)  # RUF037
```

```snapshot
error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:61:5
   |
61 |     deque([], *[10])  # RUF037 but no fix
   |     ^^^^^^^^^^^^^^^^
help: Replace with `deque()`


error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:63:5
   |
63 |     deque([], **{"maxlen": 10})  # RUF037
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `deque()`
   |
62 |     # snapshot: unnecessary-empty-iterable-within-deque-call
   -     deque([], **{"maxlen": 10})  # RUF037
63 +     deque(**{"maxlen": 10})  # RUF037
64 |     # snapshot: unnecessary-empty-iterable-within-deque-call
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:65:5
   |
65 |     deque([], foo=1)  # RUF037
   |     ^^^^^^^^^^^^^^^^
help: Replace with `deque()`
   |
64 |     # snapshot: unnecessary-empty-iterable-within-deque-call
   -     deque([], foo=1)  # RUF037
65 +     deque(foo=1)  # RUF037
66 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

Ruff does not inspect the contents of `*args` and `**kwargs` to find an empty iterable.

```py
def f():
    deque(*([], 10))  # Ok
    deque(**{"iterable": [], "maxlen": 10})  # Ok
```

Removing an empty iterable can delete comments inside the call; that fix is unsafe, while a
trailing comment outside the call is preserved.

<!-- fmt:off -->

```py

def f():
    # snapshot: unnecessary-empty-iterable-within-deque-call
    deque(  # a comment in deque, deleted
        [  # a comment _in_ the list, deleted
        ],  # a comment after the list, deleted
        maxlen=10,  # a comment on maxlen, deleted
        )  # only this is preserved
```

```snapshot
error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:72:5
   |
72 | /     deque(  # a comment in deque, deleted
73 | |         [  # a comment _in_ the list, deleted
74 | |         ],  # a comment after the list, deleted
75 | |         maxlen=10,  # a comment on maxlen, deleted
76 | |         )  # only this is preserved
   | |_________^
help: Replace with `deque(maxlen=...)`
   |
71 |     # snapshot: unnecessary-empty-iterable-within-deque-call
   -     deque(  # a comment in deque, deleted
   -         [  # a comment _in_ the list, deleted
   -         ],  # a comment after the list, deleted
   -         maxlen=10,  # a comment on maxlen, deleted
   -         )  # only this is preserved
72 +     deque(maxlen=10)  # only this is preserved
73 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A positional `maxlen` becomes a keyword argument.

```py
def f():
    # snapshot: unnecessary-empty-iterable-within-deque-call
    deque([], 10)
```

```snapshot
error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:79:5
   |
79 |     deque([], 10)
   |     ^^^^^^^^^^^^^
help: Replace with `deque(maxlen=...)`
   |
78 |     # snapshot: unnecessary-empty-iterable-within-deque-call
   -     deque([], 10)
79 +     deque(maxlen=10)
80 | def f():
   |
```

If `iterable` is also supplied by keyword, the fix keeps that iterable and is unsafe.

```py
def f():
    # snapshot: unnecessary-empty-iterable-within-deque-call
    deque([], iterable=[])
```

```snapshot
error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:82:5
   |
82 |     deque([], iterable=[])
   |     ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `deque()`
   |
81 |     # snapshot: unnecessary-empty-iterable-within-deque-call
   -     deque([], iterable=[])
82 +     deque([])
83 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Empty strings, bytes, and f-strings are also unnecessary, including implicitly concatenated
strings. Nonempty equivalents are accepted
([#18854](https://github.com/astral-sh/ruff/issues/18854)).

<!-- fmt:off -->

```py

# snapshot: unnecessary-empty-iterable-within-deque-call
deque("")
# snapshot: unnecessary-empty-iterable-within-deque-call
deque(b"")
# snapshot: unnecessary-empty-iterable-within-deque-call
deque(f"")
# snapshot: unnecessary-empty-iterable-within-deque-call
deque(f"" "")
# snapshot: unnecessary-empty-iterable-within-deque-call
deque(f"" f"")
deque("abc") # OK
deque(b"abc") # OK
deque(f"" "a")  # OK
deque(f"{x}" "")  # OK
```

```snapshot
error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:85:1
   |
85 | deque("")
   | ^^^^^^^^^
help: Replace with `deque()`
   |
84 | # snapshot: unnecessary-empty-iterable-within-deque-call
   - deque("")
85 + deque()
86 | # snapshot: unnecessary-empty-iterable-within-deque-call
   |


error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:87:1
   |
87 | deque(b"")
   | ^^^^^^^^^^
help: Replace with `deque()`
   |
86 | # snapshot: unnecessary-empty-iterable-within-deque-call
   - deque(b"")
87 + deque()
88 | # snapshot: unnecessary-empty-iterable-within-deque-call
   |


error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:89:1
   |
89 | deque(f"")
   | ^^^^^^^^^^
help: Replace with `deque()`
   |
88 | # snapshot: unnecessary-empty-iterable-within-deque-call
   - deque(f"")
89 + deque()
90 | # snapshot: unnecessary-empty-iterable-within-deque-call
   |


error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:91:1
   |
91 | deque(f"" "")
   | ^^^^^^^^^^^^^
help: Replace with `deque()`
   |
90 | # snapshot: unnecessary-empty-iterable-within-deque-call
   - deque(f"" "")
91 + deque()
92 | # snapshot: unnecessary-empty-iterable-within-deque-call
   |


error[RUF037]: Unnecessary empty iterable within a deque call
  --> src/mdtest_snippet.py:93:1
   |
93 | deque(f"" f"")
   | ^^^^^^^^^^^^^^
help: Replace with `deque()`
   |
92 | # snapshot: unnecessary-empty-iterable-within-deque-call
   - deque(f"" f"")
93 + deque()
94 | deque("abc") # OK
   |
```

<!-- fmt:on -->

An empty template string or concatenation of empty template strings is reported; a template with
an interpolation is accepted ([#19951](https://github.com/astral-sh/ruff/issues/19951)).

<!-- fmt:off -->

```py

# snapshot: unnecessary-empty-iterable-within-deque-call
deque(t"")
# snapshot: unnecessary-empty-iterable-within-deque-call
deque(t""  t"")
deque(t"{""}") # OK
```

```snapshot
error[RUF037]: Unnecessary empty iterable within a deque call
   --> src/mdtest_snippet.py:100:1
    |
100 | deque(t"")
    | ^^^^^^^^^^
help: Replace with `deque()`
    |
99  | # snapshot: unnecessary-empty-iterable-within-deque-call
    - deque(t"")
100 + deque()
101 | # snapshot: unnecessary-empty-iterable-within-deque-call
    |


error[RUF037]: Unnecessary empty iterable within a deque call
   --> src/mdtest_snippet.py:102:1
    |
102 | deque(t""  t"")
    | ^^^^^^^^^^^^^^^
help: Replace with `deque()`
    |
101 | # snapshot: unnecessary-empty-iterable-within-deque-call
    - deque(t""  t"")
102 + deque()
103 | deque(t"{""}") # OK
    |
```

<!-- fmt:on -->

An interpolation of an empty string produces an empty f-string and is reported. Bytes, debug
text, conversions, and formatting can make the result nonempty
([#20050](https://github.com/astral-sh/ruff/issues/20050)).

<!-- fmt:off -->

```py

# snapshot: unnecessary-empty-iterable-within-deque-call
deque(f"{""}")  # RUF037

deque(f"{b""}")
deque(f"{""=}")
deque(f"{""!a}")
deque(f"{""!r}")
deque(f"{"":1}")

```

```snapshot
error[RUF037]: Unnecessary empty iterable within a deque call
   --> src/mdtest_snippet.py:106:1
    |
106 | deque(f"{""}")  # RUF037
    | ^^^^^^^^^^^^^^
help: Replace with `deque()`
    |
105 | # snapshot: unnecessary-empty-iterable-within-deque-call
    - deque(f"{""}")  # RUF037
106 + deque()  # RUF037
107 |
    |
```

<!-- fmt:on -->
