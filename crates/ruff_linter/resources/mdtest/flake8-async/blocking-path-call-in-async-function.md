# `blocking-path-call-in-async-function` (`ASYNC240`)

```toml
target-version = "py315"
lint.select = ["ASYNC240"]
```

## Path operations

Synchronous functions and non-I/O path methods are accepted.

```py
import os
from typing import Optional
from pathlib import Path

def os_path_in_foo():
    file = "file.txt"

    os.path.abspath(file) # OK
    os.path.exists(file) # OK
    os.path.split() # OK

async def non_io_os_path_methods():
    os.path.split() # OK
    os.path.dirname() # OK
    os.path.basename() # OK
    os.path.join() # OK

def pathlib_path_in_foo():
    path = Path("src/my_text.txt") # OK
    path.exists() # OK
    with path.open() as f: # OK
        ...
    path = Path("src/my_text.txt").open() # OK

async def non_io_pathlib_path_methods():
    path = Path("src/my_text.txt")
    path.is_absolute() # OK
    path.is_relative_to() # OK
    path.as_posix() # OK
    path.relative_to() # OK

def inline_path_method_call():
    Path("src/my_text.txt").open() # OK
    Path("src/my_text.txt").open().flush() # OK
    with Path("src/my_text.txt").open() as f: # OK
        ...
```

Async path implementations from Trio and AnyIO are accepted. Opening a standard path is handled by
the separate blocking-open rule.

```py
async def trio_path_in_foo():
    from trio import Path

    path = Path("src/my_text.txt") # OK
    await path.absolute() # OK
    await path.exists() # OK
    with Path("src/my_text.txt").open() as f: # OK
        ...

async def anyio_path_in_foo():
    from anyio import Path

    path = Path("src/my_text.txt") # OK
    await path.absolute() # OK
    await path.exists() # OK
    with Path("src/my_text.txt").open() as f: # OK
        ...

async def path_open_in_foo():
    path = Path("src/my_text.txt") # OK
    path.open() # OK, covered by ASYNC230
```

Blocking `os.path` operations in an async function are reported.

```py
async def os_path_in_foo():
    file = "file.txt"

    os.path.abspath(file)  # snapshot: blocking-path-call-in-async-function
    # error: 5 [blocking-path-call-in-async-function] "Async functions should not perform blocking os.path operations"
    os.path.exists(file)
```

```snapshot
error[ASYNC240]: Async functions should not perform blocking os.path operations
  --> src/mdtest_snippet.py:61:5
   |
61 |     os.path.abspath(file)  # snapshot: blocking-path-call-in-async-function
   |     ^^^^^^^^^^^^^^^
```

The same check recognizes standard-library `Path` values and module-qualified constructors.

```py
async def pathlib_path_in_foo():
    path = Path("src/my_text.txt")
    path.exists()  # snapshot: blocking-path-call-in-async-function

async def pathlib_path_in_foo():
    import pathlib

    path = pathlib.Path("src/my_text.txt")
    path.exists()  # error: 5 [blocking-path-call-in-async-function] "Async functions should not perform blocking pathlib.Path operations"
```

```snapshot
error[ASYNC240]: Async functions should not perform blocking pathlib.Path operations
  --> src/mdtest_snippet.py:66:5
   |
66 |     path.exists()  # snapshot: blocking-path-call-in-async-function
   |     ^^^^^^^^^^^
```

For a path temporary or chained operation, the diagnostic highlights the blocking method expression.

```py
async def inline_path_method_call():
    Path("src/my_text.txt").exists()  # snapshot: blocking-path-call-in-async-function
    # snapshot: blocking-path-call-in-async-function
    Path("src/my_text.txt").absolute().exists()
```

```snapshot
error[ASYNC240]: Async functions should not perform blocking pathlib.Path operations
  --> src/mdtest_snippet.py:74:5
   |
74 |     Path("src/my_text.txt").exists()  # snapshot: blocking-path-call-in-async-function
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[ASYNC240]: Async functions should not perform blocking pathlib.Path operations
  --> src/mdtest_snippet.py:76:5
   |
76 |     Path("src/my_text.txt").absolute().exists()
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Imported aliases, globals, and typed parameters are recognized as path values.

```py
async def aliased_path_in_foo():
    from pathlib import Path as PathAlias

    path = PathAlias("src/my_text.txt")
    path.exists()  # error: 5 [blocking-path-call-in-async-function] "Async functions should not perform blocking pathlib.Path operations"

global_path = Path("src/my_text.txt")

async def global_path_in_foo():
    global_path.exists()  # snapshot: blocking-path-call-in-async-function

async def path_as_simple_parameter_type(path: Path):
    path.exists()  # error: 5 [blocking-path-call-in-async-function] "Async functions should not perform blocking pathlib.Path operations"

async def path_as_union_parameter_type(path: Path | None):
    path.exists()  # error: 5 [blocking-path-call-in-async-function] "Async functions should not perform blocking pathlib.Path operations"

async def path_as_optional_parameter_type(path: Optional[Path]):
    path.exists()  # error: 5 [blocking-path-call-in-async-function] "Async functions should not perform blocking pathlib.Path operations"



```

```snapshot
error[ASYNC240]: Async functions should not perform blocking pathlib.Path operations
  --> src/mdtest_snippet.py:86:5
   |
86 |     global_path.exists()  # snapshot: blocking-path-call-in-async-function
   |     ^^^^^^^^^^^^^^^^^^
```
