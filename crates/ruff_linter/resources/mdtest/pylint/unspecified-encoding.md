# `unspecified-encoding` (`PLW1514`)

```toml
preview = true
lint.select = ["PLW1514"]
```

## Builtin imports

Text files need an explicit encoding even when `open` is imported from `builtins`.

```py
import builtins
from builtins import open as builtin_open

builtins.open("data.txt")  # snapshot: unspecified-encoding
builtin_open("data.txt")  # error: [unspecified-encoding]
```

```snapshot
error[PLW1514]: `builtins.open` in text mode without explicit `encoding` argument
 --> src/mdtest_snippet.py:4:1
  |
4 | builtins.open("data.txt")  # snapshot: unspecified-encoding
  | ^^^^^^^^^^^^^
help: Add explicit `encoding` argument
  |
3 |
  - builtins.open("data.txt")  # snapshot: unspecified-encoding
4 + builtins.open("data.txt", encoding="utf-8")  # snapshot: unspecified-encoding
5 | builtin_open("data.txt")  # error: [unspecified-encoding]
  |
note: This is an unsafe fix and may change runtime behavior
```

## Explicit encodings and binary mode

An explicit encoding or binary mode makes the call valid, whether passed by position or by keyword.

```py
import builtins
from builtins import open as builtin_open

builtins.open("data.txt", encoding="utf-8")
builtin_open("data.txt", "r", -1, "utf-8")
builtins.open("data.bin", "rb")
builtin_open("data.bin", mode="wb")
```

## Python 3.15 and later

Python 3.15 enables UTF-8 mode by default, so an implicit encoding no longer triggers this rule.

```toml
target-version = "py315"
lint.select = ["PLW1514"]
```

```py
from pathlib import Path

open("data.txt")
Path("data.txt").read_text()
```

## Text file APIs

```toml
lint.preview = false
target-version = "py314"
lint.select = ["PLW1514"]
```

Text-mode file APIs without an encoding are reported and receive an unsafe `encoding="utf-8"` fix.

```py
import io
import sys
import tempfile
import io as hugo
import codecs

# snapshot: unspecified-encoding
open("test.txt")
# snapshot: unspecified-encoding
io.TextIOWrapper(io.FileIO("test.txt"))
# snapshot: unspecified-encoding
hugo.TextIOWrapper(hugo.FileIO("test.txt"))
# snapshot: unspecified-encoding
tempfile.NamedTemporaryFile("w")
# snapshot: unspecified-encoding
tempfile.TemporaryFile("w")
# snapshot: unspecified-encoding
codecs.open("test.txt")
# snapshot: unspecified-encoding
tempfile.SpooledTemporaryFile(0, "w")
```

```snapshot
error[PLW1514]: `open` in text mode without explicit `encoding` argument
 --> src/mdtest_snippet.py:8:1
  |
8 | open("test.txt")
  | ^^^^
help: Add explicit `encoding` argument
  |
7 | # snapshot: unspecified-encoding
  - open("test.txt")
8 + open("test.txt", encoding="utf-8")
9 | # snapshot: unspecified-encoding
  |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `io.TextIOWrapper` without explicit `encoding` argument
  --> src/mdtest_snippet.py:10:1
   |
10 | io.TextIOWrapper(io.FileIO("test.txt"))
   | ^^^^^^^^^^^^^^^^
help: Add explicit `encoding` argument
   |
9  | # snapshot: unspecified-encoding
   - io.TextIOWrapper(io.FileIO("test.txt"))
10 + io.TextIOWrapper(io.FileIO("test.txt"), encoding="utf-8")
11 | # snapshot: unspecified-encoding
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `io.TextIOWrapper` without explicit `encoding` argument
  --> src/mdtest_snippet.py:12:1
   |
12 | hugo.TextIOWrapper(hugo.FileIO("test.txt"))
   | ^^^^^^^^^^^^^^^^^^
help: Add explicit `encoding` argument
   |
11 | # snapshot: unspecified-encoding
   - hugo.TextIOWrapper(hugo.FileIO("test.txt"))
12 + hugo.TextIOWrapper(hugo.FileIO("test.txt"), encoding="utf-8")
13 | # snapshot: unspecified-encoding
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `tempfile.NamedTemporaryFile` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:14:1
   |
14 | tempfile.NamedTemporaryFile("w")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add explicit `encoding` argument
   |
13 | # snapshot: unspecified-encoding
   - tempfile.NamedTemporaryFile("w")
14 + tempfile.NamedTemporaryFile("w", encoding="utf-8")
15 | # snapshot: unspecified-encoding
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `tempfile.TemporaryFile` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:16:1
   |
16 | tempfile.TemporaryFile("w")
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Add explicit `encoding` argument
   |
15 | # snapshot: unspecified-encoding
   - tempfile.TemporaryFile("w")
16 + tempfile.TemporaryFile("w", encoding="utf-8")
17 | # snapshot: unspecified-encoding
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `codecs.open` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:18:1
   |
18 | codecs.open("test.txt")
   | ^^^^^^^^^^^
help: Add explicit `encoding` argument
   |
17 | # snapshot: unspecified-encoding
   - codecs.open("test.txt")
18 + codecs.open("test.txt", encoding="utf-8")
19 | # snapshot: unspecified-encoding
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `tempfile.SpooledTemporaryFile` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:20:1
   |
20 | tempfile.SpooledTemporaryFile(0, "w")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add explicit `encoding` argument
   |
19 | # snapshot: unspecified-encoding
   - tempfile.SpooledTemporaryFile(0, "w")
20 + tempfile.SpooledTemporaryFile(0, "w", encoding="utf-8")
21 | open("test.txt", encoding="utf-8")
   |
note: This is an unsafe fix and may change runtime behavior
```

Explicit encodings, binary modes, and calls whose arguments cannot be determined are accepted.

```py
open("test.txt", encoding="utf-8")
open("test.bin", "wb")
open("test.bin", mode="wb")
open("test.txt", "r", -1, "utf-8")
open("test.txt", mode=sys.argv[1])


def func(*args, **kwargs):
    open(*args)
    open("text.txt", **kwargs)


io.TextIOWrapper(io.FileIO("test.txt"), encoding="utf-8")
io.TextIOWrapper(io.FileIO("test.txt"), "utf-8")
tempfile.TemporaryFile("w", encoding="utf-8")
tempfile.TemporaryFile("w", -1, "utf-8")
tempfile.TemporaryFile("wb")
tempfile.TemporaryFile()
tempfile.NamedTemporaryFile("w", encoding="utf-8")
tempfile.NamedTemporaryFile("w", -1, "utf-8")
tempfile.NamedTemporaryFile("wb")
tempfile.NamedTemporaryFile()
codecs.open("test.txt", encoding="utf-8")
codecs.open("test.bin", "wb")
codecs.open("test.bin", mode="wb")
codecs.open("test.txt", "r", -1, "utf-8")
tempfile.SpooledTemporaryFile(0, "w", encoding="utf-8")
tempfile.SpooledTemporaryFile(0, "w", -1, "utf-8")
tempfile.SpooledTemporaryFile(0, "wb")
tempfile.SpooledTemporaryFile(
    0,
)
```

The fix inserts the encoding while preserving existing parentheses, commas, and comments.

<!-- fmt:off -->

```py
# snapshot: unspecified-encoding
open("test.txt",)
# snapshot: unspecified-encoding
open()
# snapshot: unspecified-encoding
open(
    "test.txt",  # comment
)
# snapshot: unspecified-encoding
open(
    "test.txt",
    # comment
)
# snapshot: unspecified-encoding
open(("test.txt"),)
# snapshot: unspecified-encoding
open(
    ("test.txt"),  # comment
)
# snapshot: unspecified-encoding
open(
    ("test.txt"),
    # comment
)

# snapshot: unspecified-encoding
open((("test.txt")),)
# snapshot: unspecified-encoding
open(
    (("test.txt")),  # comment
)
# snapshot: unspecified-encoding
open(
    (("test.txt")),
    # comment
)
```

```snapshot
error[PLW1514]: `open` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:54:1
   |
54 | open("test.txt",)
   | ^^^^
help: Add explicit `encoding` argument
   |
53 | # snapshot: unspecified-encoding
   - open("test.txt",)
54 + open("test.txt", encoding="utf-8",)
55 | # snapshot: unspecified-encoding
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `open` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:56:1
   |
56 | open()
   | ^^^^
help: Add explicit `encoding` argument
   |
55 | # snapshot: unspecified-encoding
   - open()
56 + open(encoding="utf-8")
57 | # snapshot: unspecified-encoding
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `open` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:58:1
   |
58 | open(
   | ^^^^
help: Add explicit `encoding` argument
   |
58 | open(
   -     "test.txt",  # comment
59 +     "test.txt", encoding="utf-8",  # comment
60 | )
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `open` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:62:1
   |
62 | open(
   | ^^^^
help: Add explicit `encoding` argument
   |
62 | open(
   -     "test.txt",
63 +     "test.txt", encoding="utf-8",
64 |     # comment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `open` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:67:1
   |
67 | open(("test.txt"),)
   | ^^^^
help: Add explicit `encoding` argument
   |
66 | # snapshot: unspecified-encoding
   - open(("test.txt"),)
67 + open(("test.txt"), encoding="utf-8",)
68 | # snapshot: unspecified-encoding
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `open` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:69:1
   |
69 | open(
   | ^^^^
help: Add explicit `encoding` argument
   |
69 | open(
   -     ("test.txt"),  # comment
70 +     ("test.txt"), encoding="utf-8",  # comment
71 | )
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `open` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:73:1
   |
73 | open(
   | ^^^^
help: Add explicit `encoding` argument
   |
73 | open(
   -     ("test.txt"),
74 +     ("test.txt"), encoding="utf-8",
75 |     # comment
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `open` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:79:1
   |
79 | open((("test.txt")),)
   | ^^^^
help: Add explicit `encoding` argument
   |
78 | # snapshot: unspecified-encoding
   - open((("test.txt")),)
79 + open((("test.txt")), encoding="utf-8",)
80 | # snapshot: unspecified-encoding
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `open` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:81:1
   |
81 | open(
   | ^^^^
help: Add explicit `encoding` argument
   |
81 | open(
   -     (("test.txt")),  # comment
82 +     (("test.txt")), encoding="utf-8",  # comment
83 | )
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `open` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:85:1
   |
85 | open(
   | ^^^^
help: Add explicit `encoding` argument
   |
85 | open(
   -     (("test.txt")),
86 +     (("test.txt")), encoding="utf-8",
87 |     # comment
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

The rule also recognizes `pathlib.Path` text APIs.

```py
# pathlib
from pathlib import Path

# snapshot: unspecified-encoding
Path("foo.txt").open()
# snapshot: unspecified-encoding
Path("foo.txt").open("w")
# snapshot: unspecified-encoding
text = Path("foo.txt").read_text()
# snapshot: unspecified-encoding
Path("foo.txt").write_text(text)
```

```snapshot
error[PLW1514]: `pathlib.Path(...).open` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:93:1
   |
93 | Path("foo.txt").open()
   | ^^^^^^^^^^^^^^^^^^^^
help: Add explicit `encoding` argument
   |
92 | # snapshot: unspecified-encoding
   - Path("foo.txt").open()
93 + Path("foo.txt").open(encoding="utf-8")
94 | # snapshot: unspecified-encoding
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `pathlib.Path(...).open` in text mode without explicit `encoding` argument
  --> src/mdtest_snippet.py:95:1
   |
95 | Path("foo.txt").open("w")
   | ^^^^^^^^^^^^^^^^^^^^
help: Add explicit `encoding` argument
   |
94 | # snapshot: unspecified-encoding
   - Path("foo.txt").open("w")
95 + Path("foo.txt").open("w", encoding="utf-8")
96 | # snapshot: unspecified-encoding
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `pathlib.Path(...).read_text` without explicit `encoding` argument
  --> src/mdtest_snippet.py:97:8
   |
97 | text = Path("foo.txt").read_text()
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add explicit `encoding` argument
   |
96 | # snapshot: unspecified-encoding
   - text = Path("foo.txt").read_text()
97 + text = Path("foo.txt").read_text(encoding="utf-8")
98 | # snapshot: unspecified-encoding
   |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `pathlib.Path(...).write_text` without explicit `encoding` argument
  --> src/mdtest_snippet.py:99:1
   |
99 | Path("foo.txt").write_text(text)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add explicit `encoding` argument
    |
98  | # snapshot: unspecified-encoding
    - Path("foo.txt").write_text(text)
99  + Path("foo.txt").write_text(text, encoding="utf-8")
100 | Path("foo.txt").open(encoding="utf-8")
    |
note: This is an unsafe fix and may change runtime behavior
```

Path operations with explicit encodings, binary modes, or uncertain arguments are accepted.

```py
Path("foo.txt").open(encoding="utf-8")
Path("foo.txt").open("wb")
Path("foo.txt").open(*args)
Path("foo.txt").open(**kwargs)
text = Path("foo.txt").read_text(encoding="utf-8")
text = Path("foo.txt").read_text(*args)
text = Path("foo.txt").read_text(**kwargs)
Path("foo.txt").write_text(text, encoding="utf-8")
Path("foo.txt").write_text(text, *args)
Path("foo.txt").write_text(text, **kwargs)
```

Path values inferred from assignments or annotations are recognized, while an explicitly encoded `codecs.open` call is accepted.

```py
# https://github.com/astral-sh/ruff/issues/19294
x = Path("foo.txt")
# snapshot: unspecified-encoding
x.open()

# https://github.com/astral-sh/ruff/issues/18107
codecs.open("plw1514.py", "r", "utf-8").close()  # this is fine

# function argument annotated as Path
from pathlib import Path


def format_file(file: Path):
    # snapshot: unspecified-encoding
    with file.open() as f:
        contents = f.read()
```

```snapshot
error[PLW1514]: `pathlib.Path(...).open` in text mode without explicit `encoding` argument
   --> src/mdtest_snippet.py:113:1
    |
113 | x.open()
    | ^^^^^^
help: Add explicit `encoding` argument
    |
112 | # snapshot: unspecified-encoding
    - x.open()
113 + x.open(encoding="utf-8")
114 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PLW1514]: `pathlib.Path(...).open` in text mode without explicit `encoding` argument
   --> src/mdtest_snippet.py:124:10
    |
124 |     with file.open() as f:
    |          ^^^^^^^^^
help: Add explicit `encoding` argument
    |
123 |     # snapshot: unspecified-encoding
    -     with file.open() as f:
124 +     with file.open(encoding="utf-8") as f:
125 |         contents = f.read()
    |
note: This is an unsafe fix and may change runtime behavior
```
