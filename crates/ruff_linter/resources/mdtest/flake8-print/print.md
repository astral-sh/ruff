# `print` (`T201`)

```toml
target-version = "py315"
lint.select = ["T201"]
```

## Standard streams

A standalone `print` call is reported when its `file` argument is omitted or is `None`,
`sys.stdout`, or `sys.stderr`. The fix removes the statement and is unsafe because the output may be intentional.

```py
import sys

print("Hello, world!")  # snapshot: print
```

```snapshot
error[T201]: `print` found
 --> src/mdtest_snippet.py:3:1
  |
3 | print("Hello, world!")  # snapshot: print
  | ^^^^^
help: Remove `print`
  |
2 |
  - print("Hello, world!")  # snapshot: print
3 | print("Hello, world!", file=None)  # error: [print]
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
print("Hello, world!", file=None)  # error: [print]
print("Hello, world!", file=sys.stdout)  # error: [print]
print("Hello, world!", file=sys.stderr)  # snapshot: print
```

```snapshot
error[T201]: `print` found
 --> src/mdtest_snippet.py:6:1
  |
6 | print("Hello, world!", file=sys.stderr)  # snapshot: print
  | ^^^^^
help: Remove `print`
  |
5 | print("Hello, world!", file=sys.stdout)  # error: [print]
  - print("Hello, world!", file=sys.stderr)  # snapshot: print
  |
note: This is an unsafe fix and may change runtime behavior
```

## Other output files

Printing to a different file is accepted.

```py
import tempfile

with tempfile.NamedTemporaryFile() as fp:
    print("Hello, world!", file=fp)  # ok
```

## `termcolor.cprint`

`termcolor.cprint` delegates to `print` and is reported unless a non-default `file` is passed.

```py
import sys
import tempfile
import termcolor
from termcolor import cprint

cprint("Hello, world!")  # error: [print]
termcolor.cprint("Hello, world!")  # error: [print]
cprint("Hello, world!", file=sys.stderr)  # error: [print]

with tempfile.NamedTemporaryFile() as fp:
    cprint("Hello, world!", file=fp)  # ok
```
