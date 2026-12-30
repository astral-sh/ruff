# `os-listdir` (`PTH208`)

```toml
target-version = "py315"
lint.select = ["PTH208"]
```

## Directory listings

`os.listdir` can be expressed with `Path.iterdir`, but the suggestion requires manual review because
it changes the result from a list to an iterator.

```py
# fmt: off
import os

# snapshot: os-listdir
os.listdir('.')
# fmt: on
```

```snapshot
error[PTH208]: Use `pathlib.Path.iterdir()` instead.
 --> src/mdtest_snippet.py:5:1
  |
5 | os.listdir('.')
  | ^^^^^^^^^^
help: Replace with `Path(...).iterdir()`
  |
2 | import os
3 + import pathlib
4 |
5 | # snapshot: os-listdir
  - os.listdir('.')
6 + pathlib.Path('.').iterdir()
7 | # fmt: on
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

A bytes argument is also reported, even though the suggested `Path` construction may be invalid.

```py
# fmt: off
# snapshot: os-listdir
os.listdir(b'.')
# fmt: on
```

```snapshot
error[PTH208]: Use `pathlib.Path.iterdir()` instead.
 --> src/mdtest_snippet.py:9:1
  |
9 | os.listdir(b'.')
  | ^^^^^^^^^^
help: Replace with `Path(...).iterdir()`
   |
2  | import os
3  + import pathlib
4  |
--------------------------------------------------------------------------------
9  | # snapshot: os-listdir
   - os.listdir(b'.')
10 + pathlib.Path(b'.').iterdir()
11 | # fmt: on
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

The same suggestion is offered for a string stored in a variable.

```py
string_path = "."

# snapshot: os-listdir
os.listdir(string_path)
```

```snapshot
error[PTH208]: Use `pathlib.Path.iterdir()` instead.
  --> src/mdtest_snippet.py:14:1
   |
14 | os.listdir(string_path)
   | ^^^^^^^^^^
help: Replace with `Path(...).iterdir()`
   |
2  | import os
3  + import pathlib
4  |
--------------------------------------------------------------------------------
14 | # snapshot: os-listdir
   - os.listdir(string_path)
15 + pathlib.Path(string_path).iterdir()
16 | bytes_path = b"."
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

A bytes-valued variable is reported as well.

```py
bytes_path = b"."

# snapshot: os-listdir
os.listdir(bytes_path)
```

```snapshot
error[PTH208]: Use `pathlib.Path.iterdir()` instead.
  --> src/mdtest_snippet.py:18:1
   |
18 | os.listdir(bytes_path)
   | ^^^^^^^^^^
help: Replace with `Path(...).iterdir()`
   |
2  | import os
3  + import pathlib
4  |
--------------------------------------------------------------------------------
18 | # snapshot: os-listdir
   - os.listdir(bytes_path)
19 + pathlib.Path(bytes_path).iterdir()
20 | from pathlib import Path
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

When `Path` has already been imported, the suggestion reuses it.

```py
from pathlib import Path

path_path = Path(".")

# snapshot: os-listdir
os.listdir(path_path)
```

```snapshot
error[PTH208]: Use `pathlib.Path.iterdir()` instead.
  --> src/mdtest_snippet.py:24:1
   |
24 | os.listdir(path_path)
   | ^^^^^^^^^^
help: Replace with `Path(...).iterdir()`
   |
23 | # snapshot: os-listdir
   - os.listdir(path_path)
24 + Path(path_path).iterdir()
25 | # snapshot: os-listdir
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

A listing used as a condition still receives the manual-review suggestion.

```py
# snapshot: os-listdir
if os.listdir("dir"):
    ...
```

```snapshot
error[PTH208]: Use `pathlib.Path.iterdir()` instead.
  --> src/mdtest_snippet.py:26:4
   |
26 | if os.listdir("dir"):
   |    ^^^^^^^^^^
help: Replace with `Path(...).iterdir()`
   |
25 | # snapshot: os-listdir
   - if os.listdir("dir"):
26 + if Path("dir").iterdir():
27 |     ...
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

The membership-test context is reported too.

```py
# snapshot: os-listdir
if "file" in os.listdir("dir"):
    ...
```

```snapshot
error[PTH208]: Use `pathlib.Path.iterdir()` instead.
  --> src/mdtest_snippet.py:29:14
   |
29 | if "file" in os.listdir("dir"):
   |              ^^^^^^^^^^
help: Replace with `Path(...).iterdir()`
   |
28 | # snapshot: os-listdir
   - if "file" in os.listdir("dir"):
29 + if "file" in Path("dir").iterdir():
30 |     ...
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

File-descriptor arguments are accepted.

```py
os.listdir(1)

os.listdir(path=1)
```

## Current directory

Omitting the path or passing `None` lists the current directory. These calls should suggest
`Path().iterdir()`, since `Path(None)` raises `TypeError`.

```py
import os

# snapshot: os-listdir
os.listdir()

# snapshot: os-listdir
os.listdir(None)

# snapshot: os-listdir
os.listdir(path=None)
```

```snapshot
error[PTH208]: Use `pathlib.Path.iterdir()` instead.
 --> src/mdtest_snippet.py:4:1
  |
4 | os.listdir()
  | ^^^^^^^^^^
help: Replace with `Path(...).iterdir()`
  |
1 | import os
2 + import pathlib
3 |
4 | # snapshot: os-listdir
  - os.listdir()
5 + pathlib.Path().iterdir()
6 |
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically

error[PTH208]: Use `pathlib.Path.iterdir()` instead.
 --> src/mdtest_snippet.py:7:1
  |
7 | os.listdir(None)
  | ^^^^^^^^^^
help: Replace with `Path(...).iterdir()`
  |
1 | import os
2 + import pathlib
3 |
--------------------------------------------------------------------------------
7 | # snapshot: os-listdir
  - os.listdir(None)
8 + pathlib.Path().iterdir()
9 |
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically

error[PTH208]: Use `pathlib.Path.iterdir()` instead.
  --> src/mdtest_snippet.py:10:1
   |
10 | os.listdir(path=None)
   | ^^^^^^^^^^
help: Replace with `Path(...).iterdir()`
   |
1  | import os
2  + import pathlib
3  |
--------------------------------------------------------------------------------
10 | # snapshot: os-listdir
   - os.listdir(path=None)
11 + pathlib.Path().iterdir()
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

## Imported aliases

The current-directory suggestion reuses an existing `Path` alias.

```py
from os import listdir as entries
from pathlib import Path as Directory

# snapshot: os-listdir
entries(None)
```

```snapshot
error[PTH208]: Use `pathlib.Path.iterdir()` instead.
 --> src/mdtest_snippet.py:5:1
  |
5 | entries(None)
  | ^^^^^^^
help: Replace with `Path(...).iterdir()`
  |
4 | # snapshot: os-listdir
  - entries(None)
5 + Directory().iterdir()
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

## Unpacked arguments

The path cannot be determined from unpacked arguments. Report the diagnostic without a suggestion.

```py
import os

# snapshot: os-listdir
os.listdir(*paths)

# snapshot: os-listdir
os.listdir(**kwargs)
```

```snapshot
error[PTH208]: Use `pathlib.Path.iterdir()` instead.
 --> src/mdtest_snippet.py:4:1
  |
4 | os.listdir(*paths)
  | ^^^^^^^^^^
help: Replace with `Path(...).iterdir()`

error[PTH208]: Use `pathlib.Path.iterdir()` instead.
 --> src/mdtest_snippet.py:7:1
  |
7 | os.listdir(**kwargs)
  | ^^^^^^^^^^
help: Replace with `Path(...).iterdir()`
```
