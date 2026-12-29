# `os-path-join` (`PTH118`)

```toml
preview = true
lint.select = ["PTH118"]
```

## `os.path.join()`

`os.path.join()` can be replaced with `Path.joinpath()`.

```py
import os

# snapshot: os-path-join
os.path.join("root", "folder", "file.py")

# snapshot: os-path-join
os.path.join("single")
```

```snapshot
error[PTH118]: `os.path.join()` should be replaced by `Path.joinpath()`
 --> src/mdtest_snippet.py:4:1
  |
4 | os.path.join("root", "folder", "file.py")
  | ^^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`
  |
1 | import os
2 + import pathlib
3 |
4 | # snapshot: os-path-join
  - os.path.join("root", "folder", "file.py")
5 + pathlib.Path("root").joinpath("folder", "file.py")
6 |
  |
note: This is an unsafe fix and may change runtime behavior

error[PTH118]: `os.path.join()` should be replaced by `Path.joinpath()`
 --> src/mdtest_snippet.py:7:1
  |
7 | os.path.join("single")
  | ^^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`
  |
1 | import os
2 + import pathlib
3 |
--------------------------------------------------------------------------------
7 | # snapshot: os-path-join
  - os.path.join("single")
8 + pathlib.Path("single")
  |
note: This is an unsafe fix and may change runtime behavior
```

## Conditional arguments

Passing components as `joinpath()` arguments preserves conditional-expression grouping.

```py
import os

flag = True
# snapshot: os-path-join
os.path.join("src", "a" if flag else "b")

# snapshot: os-path-join
os.path.join("root", f"{name}/")
```

```snapshot
error[PTH118]: `os.path.join()` should be replaced by `Path.joinpath()`
 --> src/mdtest_snippet.py:5:1
  |
5 | os.path.join("src", "a" if flag else "b")
  | ^^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`
  |
1 | import os
2 + import pathlib
3 |
4 | flag = True
5 | # snapshot: os-path-join
  - os.path.join("src", "a" if flag else "b")
6 + pathlib.Path("src").joinpath("a" if flag else "b")
7 |
  |
note: This is an unsafe fix and may change runtime behavior

error[PTH118]: `os.path.join()` should be replaced by `Path.joinpath()`
 --> src/mdtest_snippet.py:8:1
  |
8 | os.path.join("root", f"{name}/")
  | ^^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`
```

## Nested `Path(...)` arguments

```py
from pathlib import Path
import os

# snapshot: os-path-join
os.path.join("root", Path("nested"), Path("leaf"))

# snapshot: os-path-join
os.path.join(Path("root"), Path("nested"))
```

```snapshot
error[PTH118]: `os.path.join()` should be replaced by `Path.joinpath()`
 --> src/mdtest_snippet.py:5:1
  |
5 | os.path.join("root", Path("nested"), Path("leaf"))
  | ^^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`
  |
4 | # snapshot: os-path-join
  - os.path.join("root", Path("nested"), Path("leaf"))
5 + Path("root").joinpath(Path("nested"), Path("leaf"))
6 |
  |
note: This is an unsafe fix and may change runtime behavior

error[PTH118]: `os.path.join()` should be replaced by `Path.joinpath()`
 --> src/mdtest_snippet.py:8:1
  |
8 | os.path.join(Path("root"), Path("nested"))
  | ^^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`
  |
7 | # snapshot: os-path-join
  - os.path.join(Path("root"), Path("nested"))
8 + Path("root").joinpath(Path("nested"))
  |
note: This is an unsafe fix and may change runtime behavior
```

## Starred arguments

```py
import os

# snapshot: os-path-join
os.path.join("root", *("foo", "bar"))

# snapshot: os-path-join
os.path.join("root", *["folder", "file.py"])

parts = ("foo", "bar")

# snapshot: os-path-join
os.path.join("root", *parts)
```

```snapshot
error[PTH118]: `os.path.join()` should be replaced by `Path.joinpath()`
 --> src/mdtest_snippet.py:4:1
  |
4 | os.path.join("root", *("foo", "bar"))
  | ^^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`
  |
1 | import os
2 + import pathlib
3 |
4 | # snapshot: os-path-join
  - os.path.join("root", *("foo", "bar"))
5 + pathlib.Path("root").joinpath(*("foo", "bar"))
6 |
  |
note: This is an unsafe fix and may change runtime behavior

error[PTH118]: `os.path.join()` should be replaced by `Path.joinpath()`
 --> src/mdtest_snippet.py:7:1
  |
7 | os.path.join("root", *["folder", "file.py"])
  | ^^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`
  |
1 | import os
2 + import pathlib
3 |
--------------------------------------------------------------------------------
7 | # snapshot: os-path-join
  - os.path.join("root", *["folder", "file.py"])
8 + pathlib.Path("root").joinpath(*["folder", "file.py"])
9 |
  |
note: This is an unsafe fix and may change runtime behavior

error[PTH118]: `os.path.join()` should be replaced by `Path.joinpath()`
  --> src/mdtest_snippet.py:12:1
   |
12 | os.path.join("root", *parts)
   | ^^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`
```

## `os.sep.join()`

A literal list or tuple passed to `os.sep.join()` can be converted into `Path.joinpath()`
arguments.

### Literal list and tuple

```py
import os

# snapshot: os-path-join
os.sep.join(["home", "user", "file.txt"])

# snapshot: os-path-join
os.sep.join(("home", "user", "file.txt"))

# snapshot: os-path-join
os.sep.join(["root", "/absolute"])

# snapshot: os-path-join
os.sep.join(["root", "", "tail"])

# snapshot: os-path-join
os.sep.join(["home", *("user", "file.txt")])

parts = ("user", "file.txt")

# snapshot: os-path-join
os.sep.join(["home", *parts])

from pathlib import Path

# snapshot: os-path-join
os.sep.join(["root", Path("leaf")])
```

```snapshot
error[PTH118]: `os.sep.join()` should be replaced by `Path.joinpath()`
 --> src/mdtest_snippet.py:4:1
  |
4 | os.sep.join(["home", "user", "file.txt"])
  | ^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`
  |
1 | import os
2 + import pathlib
3 |
4 | # snapshot: os-path-join
  - os.sep.join(["home", "user", "file.txt"])
5 + pathlib.Path("home").joinpath("user", "file.txt")
6 |
  |
note: This is an unsafe fix and may change runtime behavior

error[PTH118]: `os.sep.join()` should be replaced by `Path.joinpath()`
 --> src/mdtest_snippet.py:7:1
  |
7 | os.sep.join(("home", "user", "file.txt"))
  | ^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`
  |
1 | import os
2 + import pathlib
3 |
--------------------------------------------------------------------------------
7 | # snapshot: os-path-join
  - os.sep.join(("home", "user", "file.txt"))
8 + pathlib.Path("home").joinpath("user", "file.txt")
9 |
  |
note: This is an unsafe fix and may change runtime behavior

error[PTH118]: `os.sep.join()` should be replaced by `Path.joinpath()`
  --> src/mdtest_snippet.py:10:1
   |
10 | os.sep.join(["root", "/absolute"])
   | ^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`

error[PTH118]: `os.sep.join()` should be replaced by `Path.joinpath()`
  --> src/mdtest_snippet.py:13:1
   |
13 | os.sep.join(["root", "", "tail"])
   | ^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`

error[PTH118]: `os.sep.join()` should be replaced by `Path.joinpath()`
  --> src/mdtest_snippet.py:16:1
   |
16 | os.sep.join(["home", *("user", "file.txt")])
   | ^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`
   |
1  | import os
2  + import pathlib
3  |
--------------------------------------------------------------------------------
16 | # snapshot: os-path-join
   - os.sep.join(["home", *("user", "file.txt")])
17 + pathlib.Path("home").joinpath(*("user", "file.txt"))
18 |
   |
note: This is an unsafe fix and may change runtime behavior

error[PTH118]: `os.sep.join()` should be replaced by `Path.joinpath()`
  --> src/mdtest_snippet.py:21:1
   |
21 | os.sep.join(["home", *parts])
   | ^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`

error[PTH118]: `os.sep.join()` should be replaced by `Path.joinpath()`
  --> src/mdtest_snippet.py:26:1
   |
26 | os.sep.join(["root", Path("leaf")])
   | ^^^^^^^^^^^
help: Replace with `Path(...).joinpath(...)`
```
