# `manual-path-read` (`FURB101`)

```toml
target-version = "py315"
lint.select = ["FURB101"]
lint.preview = true
```

## Reading through open

A complete file read can use `Path.read_text` or `Path.read_bytes`. Unsupported modes or arguments, file descriptors, and partial reads are accepted; nontrivial contexts can be reported without a fix.

```py
def foo(): ...
def bar(x): ...
```

```py
# snapshot: manual-path-read
with open("file.txt") as f:
    x = f.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_text()`
 --> src/mdtest_snippet.py:4:6
  |
4 | with open("file.txt") as f:
  |      ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text()`
  |
1 + import pathlib
2 | def foo(): ...
3 | def bar(x): ...
4 | # snapshot: manual-path-read
  - with open("file.txt") as f:
  -     x = f.read()
5 + x = pathlib.Path("file.txt").read_text()
6 | # snapshot: manual-path-read
  |
```

```py
# snapshot: manual-path-read
with open("file.txt", "rb") as f:
    x = f.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_bytes()`
 --> src/mdtest_snippet.py:7:6
  |
7 | with open("file.txt", "rb") as f:
  |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_bytes()`
  |
1 + import pathlib
2 | def foo(): ...
--------------------------------------------------------------------------------
7 | # snapshot: manual-path-read
  - with open("file.txt", "rb") as f:
  -     x = f.read()
8 + x = pathlib.Path("file.txt").read_bytes()
9 | # snapshot: manual-path-read
  |
```

```py
# snapshot: manual-path-read
with open("file.txt", mode="rb") as f:
    x = f.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_bytes()`
  --> src/mdtest_snippet.py:10:6
   |
10 | with open("file.txt", mode="rb") as f:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_bytes()`
   |
1  + import pathlib
2  | def foo(): ...
--------------------------------------------------------------------------------
10 | # snapshot: manual-path-read
   - with open("file.txt", mode="rb") as f:
   -     x = f.read()
11 + x = pathlib.Path("file.txt").read_bytes()
12 | # snapshot: manual-path-read
   |
```

```py
# snapshot: manual-path-read
with open("file.txt", encoding="utf8") as f:
    x = f.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_text(encoding="utf8")`
  --> src/mdtest_snippet.py:13:6
   |
13 | with open("file.txt", encoding="utf8") as f:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text(encoding="utf8")`
   |
1  + import pathlib
2  | def foo(): ...
--------------------------------------------------------------------------------
13 | # snapshot: manual-path-read
   - with open("file.txt", encoding="utf8") as f:
   -     x = f.read()
14 + x = pathlib.Path("file.txt").read_text(encoding="utf8")
15 | # snapshot: manual-path-read
   |
```

```py
# snapshot: manual-path-read
with open("file.txt", errors="ignore") as f:
    x = f.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_text(errors="ignore")`
  --> src/mdtest_snippet.py:16:6
   |
16 | with open("file.txt", errors="ignore") as f:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text(errors="ignore")`
   |
1  + import pathlib
2  | def foo(): ...
--------------------------------------------------------------------------------
16 | # snapshot: manual-path-read
   - with open("file.txt", errors="ignore") as f:
   -     x = f.read()
17 + x = pathlib.Path("file.txt").read_text(errors="ignore")
18 | # snapshot: manual-path-read
   |
```

```py
# snapshot: manual-path-read
with open("file.txt", mode="r") as f:  # noqa: FURB120
    x = f.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_text()`
  --> src/mdtest_snippet.py:19:6
   |
19 | with open("file.txt", mode="r") as f:  # noqa: FURB120
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text()`
   |
1  + import pathlib
2  | def foo(): ...
--------------------------------------------------------------------------------
19 | # snapshot: manual-path-read
   - with open("file.txt", mode="r") as f:  # noqa: FURB120
   -     x = f.read()
20 + x = pathlib.Path("file.txt").read_text()
21 | # snapshot: manual-path-read
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: manual-path-read
with open(foo(), "rb") as f:
    # The body of `with` is non-trivial, but the recommendation holds.
    bar("pre")
    bar(f.read())
    bar("post")
    print("Done")
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path(foo()).read_bytes()`
  --> src/mdtest_snippet.py:22:6
   |
22 | with open(foo(), "rb") as f:
   |      ^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path(foo()).read_bytes()`
```

```py
# snapshot: manual-path-read
# snapshot: manual-path-read
with open("a.txt") as a, open("b.txt", "rb") as b:
    x = a.read()
    y = b.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("a.txt").read_text()`
  --> src/mdtest_snippet.py:30:6
   |
30 | with open("a.txt") as a, open("b.txt", "rb") as b:
   |      ^^^^^^^^^^^^^^^^^^
help: Replace with `Path("a.txt").read_text()`


error[FURB101]: `open` and `read` should be replaced by `Path("b.txt").read_bytes()`
  --> src/mdtest_snippet.py:30:26
   |
30 | with open("a.txt") as a, open("b.txt", "rb") as b:
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("b.txt").read_bytes()`
```

```py
# snapshot: manual-path-read
with foo() as a, open("file.txt") as b, foo() as c:
    # We have other things in here, multiple with items, but
    # the user reads the whole file and that bit they can replace.
    bar(a)
    bar(bar(a + b.read()))
    bar(c)
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_text()`
  --> src/mdtest_snippet.py:34:18
   |
34 | with foo() as a, open("file.txt") as b, foo() as c:
   |                  ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text()`
```

Unsupported modes, partial reads, and arguments that `Path` cannot accept are left unchanged.

```py
# Path.read_bytes does not support any kwargs
with open("file.txt", errors="ignore", mode="rb") as f:
    x = f.read()
f2 = open("file2.txt")
with open("file.txt") as f:
    x = f2.read()
with open("file.txt") as f:
    # Path.read_text() does not support size, so ignore this
    x = f.read(100)
# mode is dynamic
with open("file.txt", foo()) as f:
    x = f.read()
# keyword mode is incorrect
with open("file.txt", mode="a+") as f:
    x = f.read()
# enables line buffering, not supported in read_text()
with open("file.txt", buffering=1) as f:
    x = f.read()
```

The `newline` argument is passed through to `Path.read_text` on supported Python versions.

```py
# error: 6 [manual-path-read] "`open` and `read` should be replaced by"
with open("file.txt", newline="\r\n") as f:
    x = f.read()
```

```py
# snapshot: manual-path-read
with open("file.txt", newline="b") as f:
    x = f.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_text(newline="b")`
  --> src/mdtest_snippet.py:62:6
   |
62 | with open("file.txt", newline="b") as f:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text(newline="b")`
   |
1  + import pathlib
2  | def foo(): ...
--------------------------------------------------------------------------------
62 | # snapshot: manual-path-read
   - with open("file.txt", newline="b") as f:
   -     x = f.read()
63 + x = pathlib.Path("file.txt").read_text(newline="b")
64 | # I guess we can possibly also report this case, but the question
   |
```

```py
# I guess we can possibly also report this case, but the question
# is why the user would put "r+" here in the first place.
with open("file.txt", "r+") as f:
    x = f.read()
# Even though we read the whole file, we do other things.
with open("file.txt") as f:
    x = f.read()
    f.seek(0)
    x += f.read(100)
# This shouldn't error, since it could contain unsupported arguments, like `buffering`.
with open(*filename) as f:
    x = f.read()
# This shouldn't error, since it could contain unsupported arguments, like `buffering`.
with open(**kwargs) as f:
    x = f.read()
# This shouldn't error, since it could contain unsupported arguments, like `buffering`.
with open("file.txt", **kwargs) as f:
    x = f.read()
# This shouldn't error, since it could contain unsupported arguments, like `buffering`.
with open("file.txt", mode="r", **kwargs) as f:
    x = f.read()
# This could error (but doesn't), since it can't contain unsupported arguments, like
# `buffering`.
with open(*filename, mode="r") as f:
    x = f.read()
# This could error (but doesn't), since it can't contain unsupported arguments, like
# `buffering`.
with open(*filename, file="file.txt", mode="r") as f:
    x = f.read()
```

A simple annotated assignment is replaced, but Ruff withholds the fix when it would discard another assignment or a surrounding call.

```py
# snapshot: manual-path-read
with open("file.txt", encoding="utf-8") as f:
    contents: str = f.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_text(encoding="utf-8")`
  --> src/mdtest_snippet.py:94:6
   |
94 | with open("file.txt", encoding="utf-8") as f:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text(encoding="utf-8")`
   |
1  + import pathlib
2  | def foo(): ...
--------------------------------------------------------------------------------
94 | # snapshot: manual-path-read
   - with open("file.txt", encoding="utf-8") as f:
   -     contents: str = f.read()
95 + contents: str = pathlib.Path("file.txt").read_text(encoding="utf-8")
96 | # snapshot: manual-path-read
   |
```

```py
# snapshot: manual-path-read
with open("file.txt", encoding="utf-8") as f:
    contents, x = f.read(), 2
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_text(encoding="utf-8")`
  --> src/mdtest_snippet.py:97:6
   |
97 | with open("file.txt", encoding="utf-8") as f:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text(encoding="utf-8")`
```

```py
# snapshot: manual-path-read
with open("file.txt", encoding="utf-8") as f:
    contents = process_contents(f.read())
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_text(encoding="utf-8")`
   --> src/mdtest_snippet.py:100:6
    |
100 | with open("file.txt", encoding="utf-8") as f:
    |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text(encoding="utf-8")`
```

```py
# snapshot: manual-path-read
with open("file1.txt", encoding="utf-8") as f:
    contents: str = process_contents(f.read())
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file1.txt").read_text(encoding="utf-8")`
   --> src/mdtest_snippet.py:103:6
    |
103 | with open("file1.txt", encoding="utf-8") as f:
    |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file1.txt").read_text(encoding="utf-8")`
```

```py
# `open` accepts a file descriptor, but `Path` does not
with open(3) as f:
    x = f.read()
```

## Reading through Path.open

Reads through `Path.open` can use the corresponding path method directly.

```py
from pathlib import Path
```

```py
# snapshot: manual-path-read
with Path("file.txt").open() as f:
    contents = f.read()
```

```snapshot
error[FURB101]: `Path.open()` followed by `read()` can be replaced by `Path("file.txt").read_text()`
 --> src/mdtest_snippet.py:3:6
  |
3 | with Path("file.txt").open() as f:
  |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text()`
  |
2 | # snapshot: manual-path-read
  - with Path("file.txt").open() as f:
  -     contents = f.read()
3 + contents = Path("file.txt").read_text()
4 | # error: 6 [manual-path-read] "`Path.open()` followed by `read()` can be replaced by"
  |
```

```py
# error: 6 [manual-path-read] "`Path.open()` followed by `read()` can be replaced by"
with Path("file.txt").open("r") as f:
    contents = f.read()
```

## Uses after the context

Rebinding the context variable later does not suppress a read; accessing it after the context can prevent the replacement.

```py
# snapshot: manual-path-read
with open("file.txt", encoding="utf-8") as f:
    _ = f.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_text(encoding="utf-8")`
 --> src/mdtest_snippet.py:2:6
  |
2 | with open("file.txt", encoding="utf-8") as f:
  |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text(encoding="utf-8")`
  |
1 | # snapshot: manual-path-read
  - with open("file.txt", encoding="utf-8") as f:
  -     _ = f.read()
2 + import pathlib
3 + _ = pathlib.Path("file.txt").read_text(encoding="utf-8")
4 | f = object()
  |
```

```py
f = object()
print(f)
# See: https://github.com/astral-sh/ruff/issues/21483
with open("file.txt", encoding="utf-8") as f:
    _ = f.read()
print(f.mode)
```

```py
# snapshot: manual-path-read # Rebinding in a later `with ... as config_file` should not suppress this one.
with open("config.yaml", encoding="utf-8") as config_file:
    config_raw = config_file.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("config.yaml").read_text(encoding="utf-8")`
  --> src/mdtest_snippet.py:11:6
   |
11 | with open("config.yaml", encoding="utf-8") as config_file:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("config.yaml").read_text(encoding="utf-8")`
   |
1  | # snapshot: manual-path-read
2  + import pathlib
3  | with open("file.txt", encoding="utf-8") as f:
--------------------------------------------------------------------------------
11 | # snapshot: manual-path-read # Rebinding in a later `with ... as config_file` should not suppress this one.
   - with open("config.yaml", encoding="utf-8") as config_file:
   -     config_raw = config_file.read()
12 + config_raw = pathlib.Path("config.yaml").read_text(encoding="utf-8")
13 | if "tts:" in config_raw:
   |
```

```py
if "tts:" in config_raw:
    try:
        with open("config.yaml", "w", encoding="utf-8") as config_file:
            config_file.write(config_raw.replace("tts:", "google_translate:"))
    except OSError:
        pass
```

## Newline support in Python 3.13

```toml
target-version = "py313"
lint.select = ["FURB101"]
lint.preview = true
```

Python 3.13 adds the `newline` argument to `Path.read_text`.

```py
# Tests for Python 3.13+ where `pathlib.Path.read_text` supports `newline`.

# snapshot: manual-path-read # FURB101 (newline is supported in read_text on Python 3.13+)
with open("file.txt", newline="\r\n") as f:
    x = f.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_text(newline="\r\n")`
 --> src/mdtest_snippet.py:4:6
  |
4 | with open("file.txt", newline="\r\n") as f:
  |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text(newline="\r\n")`
  |
3 | # snapshot: manual-path-read # FURB101 (newline is supported in read_text on Python 3.13+)
  - with open("file.txt", newline="\r\n") as f:
  -     x = f.read()
4 + import pathlib
5 + x = pathlib.Path("file.txt").read_text(newline="\r\n")
6 | # snapshot: manual-path-read # FURB101 (newline with encoding)
  |
```

```py
# snapshot: manual-path-read # FURB101 (newline with encoding)
with open("file.txt", encoding="utf-8", newline="") as f:
    x = f.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_text(encoding="utf-8", newline="")`
 --> src/mdtest_snippet.py:7:6
  |
7 | with open("file.txt", encoding="utf-8", newline="") as f:
  |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text(encoding="utf-8", newline="")`
  |
3 | # snapshot: manual-path-read # FURB101 (newline is supported in read_text on Python 3.13+)
4 + import pathlib
5 | with open("file.txt", newline="\r\n") as f:
6 |     x = f.read()
7 | # snapshot: manual-path-read # FURB101 (newline with encoding)
  - with open("file.txt", encoding="utf-8", newline="") as f:
  -     x = f.read()
8 + x = pathlib.Path("file.txt").read_text(encoding="utf-8", newline="")
9 | # snapshot: manual-path-read # FURB101 (newline=None is also valid)
  |
```

```py
# snapshot: manual-path-read # FURB101 (newline=None is also valid)
with open("file.txt", newline=None) as f:
    x = f.read()
```

```snapshot
error[FURB101]: `open` and `read` should be replaced by `Path("file.txt").read_text(newline=None)`
  --> src/mdtest_snippet.py:10:6
   |
10 | with open("file.txt", newline=None) as f:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").read_text(newline=None)`
   |
3  | # snapshot: manual-path-read # FURB101 (newline is supported in read_text on Python 3.13+)
4  + import pathlib
5  | with open("file.txt", newline="\r\n") as f:
--------------------------------------------------------------------------------
10 | # snapshot: manual-path-read # FURB101 (newline=None is also valid)
   - with open("file.txt", newline=None) as f:
   -     x = f.read()
11 + x = pathlib.Path("file.txt").read_text(newline=None)
   |
```

## Newline support before Python 3.13

```toml
target-version = "py312"
lint.select = ["FURB101"]
lint.preview = true
```

Earlier Python versions leave these reads unchanged.

```py
with open("file.txt", newline="\r\n") as f:
    x = f.read()

with open("file.txt", encoding="utf-8", newline="") as f:
    x = f.read()

with open("file.txt", newline=None) as f:
    x = f.read()
```
