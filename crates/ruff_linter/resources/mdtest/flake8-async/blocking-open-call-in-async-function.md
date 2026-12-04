# `blocking-open-call-in-async-function` (`ASYNC230`)

```toml
lint.select = ["ASYNC230"]
```

## Builtin imports

Opening a file blocks an async function whether `open` is referenced directly, through `builtins`,
or through an imported alias. `io.open` is also a blocking call.

```py
import builtins
import io
from builtins import open as builtin_open

async def read_file():
    open("data.txt")  # error: [blocking-open-call-in-async-function]
    builtins.open("data.txt")  # error: [blocking-open-call-in-async-function]
    builtin_open("data.txt")  # error: [blocking-open-call-in-async-function]
    io.open("data.txt")  # error: [blocking-open-call-in-async-function]
```

## Synchronous functions

The rule only checks calls in async contexts.

```py
import builtins

def read_file():
    builtins.open("data.txt")
```

## Shadowed names

A parameter named `open` does not refer to the builtin.

```py
async def custom_open(open):
    open("data.txt")
```

## Blocking file APIs

```toml
target-version = "py315"
lint.select = ["ASYNC230"]
```

A builtin or `io.open_code` call in an async function is reported, including when it appears in a
context manager.

```py
import io
from pathlib import Path

async def foo():
    open("")  # snapshot: blocking-open-call-in-async-function
    io.open_code("")  # snapshot: blocking-open-call-in-async-function

    # error: 10 [blocking-open-call-in-async-function] "Async functions should not open files with blocking methods like `open`"
    with open(""):
        ...

    # error: 10 [blocking-open-call-in-async-function] "Async functions should not open files with blocking methods like `open`"
    with open("") as f:
        ...

    # error: 17 [blocking-open-call-in-async-function] "Async functions should not open files with blocking methods like `open`"
    with foo(), open(""):
        ...

    # error: 16 [blocking-open-call-in-async-function] "Async functions should not open files with blocking methods like `open`"
    async with open(""):
        ...
```

```snapshot
error[ASYNC230]: Async functions should not open files with blocking methods like `open`
 --> src/mdtest_snippet.py:5:5
  |
5 |     open("")  # snapshot: blocking-open-call-in-async-function
  |     ^^^^


error[ASYNC230]: Async functions should not open files with blocking methods like `open`
 --> src/mdtest_snippet.py:6:5
  |
6 |     io.open_code("")  # snapshot: blocking-open-call-in-async-function
  |     ^^^^^^^^^^^^
```

The builtin is accepted in a synchronous function and reported in an async function.

```py
def foo_sync():
    open("")

async def func():
    # error: 5 [blocking-open-call-in-async-function] "Async functions should not open files with blocking methods like `open`"
    open("foo")
```

Opening a `pathlib.Path` blocks too, whether the path is constructed inline, stored in a variable,
or used as a context manager.

```py
async def func():
    Path("foo").open()  # snapshot: blocking-open-call-in-async-function

async def func():
    p = Path("foo")
    p.open()  # snapshot: blocking-open-call-in-async-function

async def func():
    with Path("foo").open() as f:  # snapshot: blocking-open-call-in-async-function
        pass
```

```snapshot
error[ASYNC230]: Async functions should not open files with blocking methods like `open`
  --> src/mdtest_snippet.py:30:5
   |
30 |     Path("foo").open()  # snapshot: blocking-open-call-in-async-function
   |     ^^^^^^^^^^^^^^^^


error[ASYNC230]: Async functions should not open files with blocking methods like `open`
  --> src/mdtest_snippet.py:34:5
   |
34 |     p.open()  # snapshot: blocking-open-call-in-async-function
   |     ^^^^^^


error[ASYNC230]: Async functions should not open files with blocking methods like `open`
  --> src/mdtest_snippet.py:37:10
   |
37 |     with Path("foo").open() as f:  # snapshot: blocking-open-call-in-async-function
   |          ^^^^^^^^^^^^^^^^
```

Path values remain recognizable in nested async functions and tuple assignments.

```py
async def func() -> None:
    p = Path("foo")

    async def bar():
        p.open()  # snapshot: blocking-open-call-in-async-function

async def func() -> None:
    (p1, p2) = (Path("foo"), Path("bar"))

    p1.open()  # snapshot: blocking-open-call-in-async-function
```

```snapshot
error[ASYNC230]: Async functions should not open files with blocking methods like `open`
  --> src/mdtest_snippet.py:43:9
   |
43 |         p.open()  # snapshot: blocking-open-call-in-async-function
   |         ^^^^^^


error[ASYNC230]: Async functions should not open files with blocking methods like `open`
  --> src/mdtest_snippet.py:48:5
   |
48 |     p1.open()  # snapshot: blocking-open-call-in-async-function
   |     ^^^^^^^
```

Unrelated methods, shadowed builtins, and synchronous path operations are accepted.

```py
class Foo:
    def open(self):
        pass

async def func():
    Foo().open()  # OK

async def func():
    def open():
        pass

    open()  # OK

def func():
    Path("foo").open()  # OK

```
