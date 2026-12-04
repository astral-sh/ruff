# `readlines-in-for` (`FURB129`)

```toml
target-version = "py315"
lint.select = ["FURB129"]
```

## Iterating over file objects

A file object can be iterated directly instead of first materializing its lines. The same replacement applies to comprehensions.

```py
import codecs
import io
from pathlib import Path

with open("FURB129.py") as f:
    # snapshot: readlines-in-for
    for _line in f.readlines():
        pass
    # snapshot: readlines-in-for
    a = [line.lower() for line in f.readlines()]
    # snapshot: readlines-in-for
    b = {line.upper() for line in f.readlines()}
    # snapshot: readlines-in-for
    c = {line.lower(): line.upper() for line in f.readlines()}
```

```snapshot
error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
 --> src/mdtest_snippet.py:7:18
  |
7 |     for _line in f.readlines():
  |                  ^^^^^^^^^^^^^
help: Remove `readlines()`
  |
6 |     # snapshot: readlines-in-for
  -     for _line in f.readlines():
7 +     for _line in f:
8 |         pass
  |


error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
  --> src/mdtest_snippet.py:10:35
   |
10 |     a = [line.lower() for line in f.readlines()]
   |                                   ^^^^^^^^^^^^^
help: Remove `readlines()`
   |
9  |     # snapshot: readlines-in-for
   -     a = [line.lower() for line in f.readlines()]
10 +     a = [line.lower() for line in f]
11 |     # snapshot: readlines-in-for
   |


error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
  --> src/mdtest_snippet.py:12:35
   |
12 |     b = {line.upper() for line in f.readlines()}
   |                                   ^^^^^^^^^^^^^
help: Remove `readlines()`
   |
11 |     # snapshot: readlines-in-for
   -     b = {line.upper() for line in f.readlines()}
12 +     b = {line.upper() for line in f}
13 |     # snapshot: readlines-in-for
   |


error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
  --> src/mdtest_snippet.py:14:49
   |
14 |     c = {line.lower(): line.upper() for line in f.readlines()}
   |                                                 ^^^^^^^^^^^^^
help: Remove `readlines()`
   |
13 |     # snapshot: readlines-in-for
   -     c = {line.lower(): line.upper() for line in f.readlines()}
14 +     c = {line.lower(): line.upper() for line in f}
15 | with Path("FURB129.py").open() as f:
   |
```

Files opened through `Path.open`, a direct `open` call, or a locally assigned handle are recognized.

```py
with Path("FURB129.py").open() as f:
    # snapshot: readlines-in-for
    for _line in f.readlines():
        pass

# snapshot: readlines-in-for
for _line in open("FURB129.py").readlines():
    pass

# snapshot: readlines-in-for
for _line in Path("FURB129.py").open().readlines():
    pass


def func():
    f = Path("FURB129.py").open()
    # snapshot: readlines-in-for
    for _line in f.readlines():
        pass
    f.close()
```

```snapshot
error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
  --> src/mdtest_snippet.py:17:18
   |
17 |     for _line in f.readlines():
   |                  ^^^^^^^^^^^^^
help: Remove `readlines()`
   |
16 |     # snapshot: readlines-in-for
   -     for _line in f.readlines():
17 +     for _line in f:
18 |         pass
   |


error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
  --> src/mdtest_snippet.py:21:14
   |
21 | for _line in open("FURB129.py").readlines():
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `readlines()`
   |
20 | # snapshot: readlines-in-for
   - for _line in open("FURB129.py").readlines():
21 + for _line in open("FURB129.py"):
22 |     pass
   |


error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
  --> src/mdtest_snippet.py:25:14
   |
25 | for _line in Path("FURB129.py").open().readlines():
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `readlines()`
   |
24 | # snapshot: readlines-in-for
   - for _line in Path("FURB129.py").open().readlines():
25 + for _line in Path("FURB129.py").open():
26 |     pass
   |


error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
  --> src/mdtest_snippet.py:32:18
   |
32 |     for _line in f.readlines():
   |                  ^^^^^^^^^^^^^
help: Remove `readlines()`
   |
31 |     # snapshot: readlines-in-for
   -     for _line in f.readlines():
32 +     for _line in f:
33 |         pass
   |
```

An `io.BytesIO` annotation identifies an iterable file object. In a compound context manager, an unrelated object is left alone.

```py
def func(f: io.BytesIO):
    # snapshot: readlines-in-for
    for _line in f.readlines():
        pass


def func():
    with open("FURB129.py") as f, foo as bar:
        # snapshot: readlines-in-for
        for _line in f.readlines():
            pass
        for _line in bar.readlines():
            pass
```

```snapshot
error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
  --> src/mdtest_snippet.py:37:18
   |
37 |     for _line in f.readlines():
   |                  ^^^^^^^^^^^^^
help: Remove `readlines()`
   |
36 |     # snapshot: readlines-in-for
   -     for _line in f.readlines():
37 +     for _line in f:
38 |         pass
   |


error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
  --> src/mdtest_snippet.py:44:22
   |
44 |         for _line in f.readlines():
   |                      ^^^^^^^^^^^^^
help: Remove `readlines()`
   |
43 |         # snapshot: readlines-in-for
   -         for _line in f.readlines():
44 +         for _line in f:
45 |             pass
   |
```

Qualified and aliased references to `builtins.open` also identify file objects.

```py
import builtins

with builtins.open("FURB129.py") as f:
    # snapshot: readlines-in-for
    for line in f.readlines():
        pass


from builtins import open as o

with o("FURB129.py") as f:
    # snapshot: readlines-in-for
    for line in f.readlines():
        pass
```

```snapshot
error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
  --> src/mdtest_snippet.py:52:17
   |
52 |     for line in f.readlines():
   |                 ^^^^^^^^^^^^^
help: Remove `readlines()`
   |
51 |     # snapshot: readlines-in-for
   -     for line in f.readlines():
52 +     for line in f:
53 |         pass
   |


error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
  --> src/mdtest_snippet.py:60:17
   |
60 |     for line in f.readlines():
   |                 ^^^^^^^^^^^^^
help: Remove `readlines()`
   |
59 |     # snapshot: readlines-in-for
   -     for line in f.readlines():
60 +     for line in f:
61 |         pass
   |
```

Unknown objects, `codecs.StreamReader`, custom `readlines` methods, explicit size limits, and `readline` calls are accepted.

```py
def func(f):
    for _line in f.readlines():
        pass


def func(f: codecs.StreamReader):
    for _line in f.readlines():
        pass


def func():
    class A:
        def readlines(self) -> list[str]:
            return ["a", "b", "c"]

    return A()


for _line in func().readlines():
    pass

for _line in ["a", "b", "c"]:
    pass
with open("FURB129.py") as f:
    for _line in f:
        pass
    for _line in f.readlines(10):
        pass
    for _not_line in f.readline():
        pass
```

Parentheses around the file object do not prevent the rewrite. The fix also inserts a needed space before a following comprehension keyword ([#17683](https://github.com/astral-sh/ruff/issues/17683)).

<!-- fmt:off -->

```py
with open("furb129.py") as f:
    # snapshot: readlines-in-for
    for line in (f).readlines():
        pass

with open("furb129.py") as f:
    # snapshot: readlines-in-for
    [line for line in (f).readlines()]


with open("furb129.py") as f:
    # snapshot: readlines-in-for
    for line in (((f))).readlines():
        pass
    # snapshot: readlines-in-for
    for line in(f).readlines():
        pass

    # snapshot: readlines-in-for
    print([line for line in f.readlines()if True])

```

<!-- fmt:on -->

```snapshot
error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
  --> src/mdtest_snippet.py:94:17
   |
94 |     for line in (f).readlines():
   |                 ^^^^^^^^^^^^^^^
help: Remove `readlines()`
   |
93 |     # snapshot: readlines-in-for
   -     for line in (f).readlines():
94 +     for line in (f):
95 |         pass
   |


error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
  --> src/mdtest_snippet.py:99:23
   |
99 |     [line for line in (f).readlines()]
   |                       ^^^^^^^^^^^^^^^
help: Remove `readlines()`
    |
98  |     # snapshot: readlines-in-for
    -     [line for line in (f).readlines()]
99  +     [line for line in (f)]
100 |
    |


error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
   --> src/mdtest_snippet.py:104:17
    |
104 |     for line in (((f))).readlines():
    |                 ^^^^^^^^^^^^^^^^^^^
help: Remove `readlines()`
    |
103 |     # snapshot: readlines-in-for
    -     for line in (((f))).readlines():
104 +     for line in (((f))):
105 |         pass
    |


error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
   --> src/mdtest_snippet.py:107:16
    |
107 |     for line in(f).readlines():
    |                ^^^^^^^^^^^^^^^
help: Remove `readlines()`
    |
106 |     # snapshot: readlines-in-for
    -     for line in(f).readlines():
107 +     for line in(f):
108 |         pass
    |


error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
   --> src/mdtest_snippet.py:111:29
    |
111 |     print([line for line in f.readlines()if True])
    |                             ^^^^^^^^^^^^^
help: Remove `readlines()`
    |
110 |     # snapshot: readlines-in-for
    -     print([line for line in f.readlines()if True])
111 +     print([line for line in f if True])
112 |
    |
```

Removing comments inside a multiline `readlines` call is unsafe, so Ruff preserves that distinction in the offered fix.

```py
with open("file.txt") as fp:
    for line in (  # 1
        # snapshot: readlines-in-for
        fp.  # 3  # 2
        readlines(  # 4
        )  # 5
    ):
        ...
```

```snapshot
error[FURB129]: Instead of calling `readlines()`, iterate over file object directly
   --> src/mdtest_snippet.py:116:9
    |
116 | /         fp.  # 3  # 2
117 | |         readlines(  # 4
118 | |         )  # 5
    | |_________^
help: Remove `readlines()`
    |
115 |         # snapshot: readlines-in-for
    -         fp.  # 3  # 2
    -         readlines(  # 4
    -         )  # 5
116 +         fp  # 5
117 |     ):
    |
note: This is an unsafe fix and may change runtime behavior
```
