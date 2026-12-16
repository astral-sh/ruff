# `manual-path-write` (`FURB103`)

```toml
target-version = "py315"
lint.select = ["FURB103"]
lint.preview = true
```

## Writing through Path.open

Writes through `Path.open` can use the path method directly.

```py
from pathlib import Path
```

```py
# snapshot: manual-path-write
with Path("file.txt").open("w") as f:
    f.write("test")
```

```snapshot
error[FURB103]: `Path.open()` followed by `write()` can be replaced by `Path("file.txt").write_text("test")`
 --> src/mdtest_snippet.py:3:6
  |
3 | with Path("file.txt").open("w") as f:
  |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").write_text("test")`
  |
2 | # snapshot: manual-path-write
  - with Path("file.txt").open("w") as f:
  -     f.write("test")
3 + Path("file.txt").write_text("test")
4 | # snapshot: manual-path-write
  |
```

```py
# snapshot: manual-path-write
with Path("file.txt").open("wb") as f:
    f.write(b"test")
```

```snapshot
error[FURB103]: `Path.open()` followed by `write()` can be replaced by `Path("file.txt").write_bytes(b"test")`
 --> src/mdtest_snippet.py:6:6
  |
6 | with Path("file.txt").open("wb") as f:
  |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").write_bytes(b"test")`
  |
5 | # snapshot: manual-path-write
  - with Path("file.txt").open("wb") as f:
  -     f.write(b"test")
6 + Path("file.txt").write_bytes(b"test")
7 | # error: 6 [manual-path-write] "`Path.open()` followed by `write()` can be replaced by"
  |
```

```py
# error: 6 [manual-path-write] "`Path.open()` followed by `write()` can be replaced by"
with Path("file.txt").open(mode="w") as f:
    f.write("test")
```

```py
# snapshot: manual-path-write
with Path("file.txt").open("w", encoding="utf8") as f:
    f.write("test")
```

```snapshot
error[FURB103]: `Path.open()` followed by `write()` can be replaced by `Path("file.txt").write_text("test", encoding="utf8")`
  --> src/mdtest_snippet.py:12:6
   |
12 | with Path("file.txt").open("w", encoding="utf8") as f:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").write_text("test", encoding="utf8")`
   |
11 | # snapshot: manual-path-write
   - with Path("file.txt").open("w", encoding="utf8") as f:
   -     f.write("test")
12 + Path("file.txt").write_text("test", encoding="utf8")
13 | # snapshot: manual-path-write
   |
```

```py
# snapshot: manual-path-write
with Path("file.txt").open("w", errors="ignore") as f:
    f.write("test")
```

```snapshot
error[FURB103]: `Path.open()` followed by `write()` can be replaced by `Path("file.txt").write_text("test", errors="ignore")`
  --> src/mdtest_snippet.py:15:6
   |
15 | with Path("file.txt").open("w", errors="ignore") as f:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").write_text("test", errors="ignore")`
   |
14 | # snapshot: manual-path-write
   - with Path("file.txt").open("w", errors="ignore") as f:
   -     f.write("test")
15 + Path("file.txt").write_text("test", errors="ignore")
16 | # snapshot: manual-path-write
   |
```

```py
# snapshot: manual-path-write
with Path(foo()).open("w") as f:
    f.write("test")
```

```snapshot
error[FURB103]: `Path.open()` followed by `write()` can be replaced by `Path(foo()).write_text("test")`
  --> src/mdtest_snippet.py:18:6
   |
18 | with Path(foo()).open("w") as f:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path(foo()).write_text("test")`
   |
17 | # snapshot: manual-path-write
   - with Path(foo()).open("w") as f:
   -     f.write("test")
18 + Path(foo()).write_text("test")
19 | p = Path("file.txt")
   |
```

```py
p = Path("file.txt")
```

```py
# snapshot: manual-path-write
with p.open("w") as f:
    f.write("test")
```

```snapshot
error[FURB103]: `Path.open()` followed by `write()` can be replaced by `p.write_text("test")`
  --> src/mdtest_snippet.py:22:6
   |
22 | with p.open("w") as f:
   |      ^^^^^^^^^^^^^^^^
help: Replace with `p.write_text("test")`
   |
21 | # snapshot: manual-path-write
   - with p.open("w") as f:
   -     f.write("test")
22 + p.write_text("test")
23 | # snapshot: manual-path-write
   |
```

```py
# snapshot: manual-path-write
with Path("foo", "bar", "baz").open("w") as f:
    f.write("test")
```

```snapshot
error[FURB103]: `Path.open()` followed by `write()` can be replaced by `Path("foo", "bar", "baz").write_text("test")`
  --> src/mdtest_snippet.py:25:6
   |
25 | with Path("foo", "bar", "baz").open("w") as f:
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("foo", "bar", "baz").write_text("test")`
   |
24 | # snapshot: manual-path-write
   - with Path("foo", "bar", "baz").open("w") as f:
   -     f.write("test")
25 + Path("foo", "bar", "baz").write_text("test")
   |
```

## Uses after the context

A later rebinding is accepted, but uses of the original file object after the context can prevent the replacement.

```py
# snapshot: manual-path-write
with open("file.txt", "w", encoding="utf-8") as f:
    f.write("\n")
```

```snapshot
error[FURB103]: `open` and `write` should be replaced by `Path("file.txt").write_text("\n", encoding="utf-8")`
 --> src/mdtest_snippet.py:2:6
  |
2 | with open("file.txt", "w", encoding="utf-8") as f:
  |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").write_text("\n", encoding="utf-8")`
  |
1 | # snapshot: manual-path-write
  - with open("file.txt", "w", encoding="utf-8") as f:
  -     f.write("\n")
2 + import pathlib
3 + pathlib.Path("file.txt").write_text("\n", encoding="utf-8")
4 | f = object()
  |
```

```py
f = object()
print(f)
# See: https://github.com/astral-sh/ruff/issues/21483
with open("file.txt", "w") as f:
    f.write("\n")
print(f.encoding)
```

```py
def _():
    # snapshot: manual-path-write
    with open("file.txt", "w") as f:
        f.write("\n")
    return (f.name for _ in [0])
```

```snapshot
error[FURB103]: `open` and `write` should be replaced by `Path("file.txt").write_text("\n")`
  --> src/mdtest_snippet.py:12:10
   |
12 |     with open("file.txt", "w") as f:
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").write_text("\n")`
   |
1  | # snapshot: manual-path-write
2  + import pathlib
3  | with open("file.txt", "w", encoding="utf-8") as f:
--------------------------------------------------------------------------------
12 |     # snapshot: manual-path-write
   -     with open("file.txt", "w") as f:
   -         f.write("\n")
13 +     pathlib.Path("file.txt").write_text("\n")
14 |     return (f.name for _ in [0])
   |
```

```py
def _set():
    # snapshot: manual-path-write
    with open("file.txt", "w") as f:
        f.write("\n")
    g = {f.name for _ in [0]}
    return g
```

```snapshot
error[FURB103]: `open` and `write` should be replaced by `Path("file.txt").write_text("\n")`
  --> src/mdtest_snippet.py:17:10
   |
17 |     with open("file.txt", "w") as f:
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `Path("file.txt").write_text("\n")`
   |
1  | # snapshot: manual-path-write
2  + import pathlib
3  | with open("file.txt", "w", encoding="utf-8") as f:
--------------------------------------------------------------------------------
17 |     # snapshot: manual-path-write
   -     with open("file.txt", "w") as f:
   -         f.write("\n")
18 +     pathlib.Path("file.txt").write_text("\n")
19 |     g = {f.name for _ in [0]}
   |
```
