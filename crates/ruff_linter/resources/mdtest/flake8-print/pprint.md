# `pprint` (`T203`)

Calls to `pprint.pprint` that write to stdout or stderr are reported. The fix removes a standalone
call statement and is unsafe because the output may be intentional.

```toml
target-version = "py315"
lint.select = ["T203"]
```

## Output streams and import styles

A directly imported `pprint` call is reported when no stream is specified.

```py
import sys
import tempfile
from pprint import pprint

pprint("Hello, world!")  # snapshot: pprint
```

```snapshot
error[T203]: `pprint` found
 --> src/mdtest_snippet.py:5:1
  |
5 | pprint("Hello, world!")  # snapshot: pprint
  | ^^^^^^
help: Remove `pprint`
  |
4 |
  - pprint("Hello, world!")  # snapshot: pprint
5 | pprint("Hello, world!", stream=None)  # error: [pprint]
  |
note: This is an unsafe fix and may change runtime behavior
```

Passing `stream=None`, `stream=sys.stdout`, or `stream=sys.stderr` is also reported; a file
stream is accepted.

```py
pprint("Hello, world!", stream=None)  # error: [pprint]
pprint("Hello, world!", stream=sys.stdout)  # error: [pprint]
pprint("Hello, world!", stream=sys.stderr)  # error: [pprint]

with tempfile.NamedTemporaryFile() as fp:
    pprint("Hello, world!", stream=fp)
```

The module-qualified form is checked too, and the diagnostic highlights `pprint.pprint`.

```py
import pprint

pprint.pprint("Hello, world!")  # snapshot: pprint
```

```snapshot
error[T203]: `pprint` found
  --> src/mdtest_snippet.py:14:1
   |
14 | pprint.pprint("Hello, world!")  # snapshot: pprint
   | ^^^^^^^^^^^^^
help: Remove `pprint`
   |
13 |
   - pprint.pprint("Hello, world!")  # snapshot: pprint
14 | pprint.pprint("Hello, world!", stream=None)  # error: [pprint]
   |
note: This is an unsafe fix and may change runtime behavior
```

The same stream checks apply to the qualified call.

```py
pprint.pprint("Hello, world!", stream=None)  # error: [pprint]
pprint.pprint("Hello, world!", stream=sys.stdout)  # error: [pprint]
```

The unsafe fix also removes a standalone call that explicitly writes to stderr.

```py
pprint.pprint("Hello, world!", stream=sys.stderr)  # snapshot: pprint
```

```snapshot
error[T203]: `pprint` found
  --> src/mdtest_snippet.py:17:1
   |
17 | pprint.pprint("Hello, world!", stream=sys.stderr)  # snapshot: pprint
   | ^^^^^^^^^^^^^
help: Remove `pprint`
   |
16 | pprint.pprint("Hello, world!", stream=sys.stdout)  # error: [pprint]
   - pprint.pprint("Hello, world!", stream=sys.stderr)  # snapshot: pprint
17 | with tempfile.NamedTemporaryFile() as fp:
   |
note: This is an unsafe fix and may change runtime behavior
```

A file stream is accepted. `pformat` returns a string and is not reported.

```py
with tempfile.NamedTemporaryFile() as fp:
    pprint.pprint("Hello, world!", stream=fp)

pprint.pformat("Hello, world!")
```
