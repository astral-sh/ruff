# `open-alias` (`UP020`)

```toml
target-version = "py315"
lint.select = ["UP020"]
```

## The builtin open function

The `io.open` alias can be replaced with the builtin `open` without changing the call arguments.

```py
import io

# snapshot: open-alias
with io.open("f.txt", mode="r", buffering=-1, **kwargs) as f:
    print(f.read())
```

```snapshot
error[UP020]: Use builtin `open`
 --> src/mdtest_snippet.py:4:6
  |
4 | with io.open("f.txt", mode="r", buffering=-1, **kwargs) as f:
  |      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with builtin `open`
  |
3 | # snapshot: open-alias
  - with io.open("f.txt", mode="r", buffering=-1, **kwargs) as f:
4 + with open("f.txt", mode="r", buffering=-1, **kwargs) as f:
5 |     print(f.read())
  |
```

A directly imported `io.open` shadows the builtin name, so the fix imports `builtins` and calls `builtins.open`.

```py
from io import open

# snapshot: open-alias
with open("f.txt") as f:
    print(f.read())
```

```snapshot
error[UP020]: Use builtin `open`
 --> src/mdtest_snippet.py:9:6
  |
9 | with open("f.txt") as f:
  |      ^^^^^^^^^^^^^
help: Replace with builtin `open`
   |
6  | from io import open
7  + import builtins
8  |
9  | # snapshot: open-alias
   - with open("f.txt") as f:
10 + with builtins.open("f.txt") as f:
11 |     print(f.read())
   |
```

If comments separate the receiver from `.open`, the fix removes those comments and is unsafe.

```py
with (
    # snapshot: open-alias
    io  # text
    # text
    .open("file.txt") as f
):
    ...
```

```snapshot
error[UP020]: Use builtin `open`
  --> src/mdtest_snippet.py:13:5
   |
13 | /     io  # text
14 | |     # text
15 | |     .open("file.txt") as f
   | |_____________________^
help: Replace with builtin `open`
   |
6  | from io import open
7  + import builtins
8  |
--------------------------------------------------------------------------------
13 |     # snapshot: open-alias
   -     io  # text
   -     # text
   -     .open("file.txt") as f
14 +     builtins.open("file.txt") as f
15 | ):
   |
note: This is an unsafe fix and may change runtime behavior
```
