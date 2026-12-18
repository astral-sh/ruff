# `subprocess-run-with-piped-stdout-and-stderr` (`UP022`)

```toml
target-version = "py315"
lint.select = ["UP022"]
```

## Capturing both output streams

Ruff reports `subprocess.run` calls that send both output streams to `subprocess.PIPE`. The unsafe
fix replaces the first pipe keyword with `capture_output=True` and removes the other.

Directly imported and qualified calls receive the same `capture_output=True` replacement.

```py
from subprocess import run
import subprocess

# snapshot: subprocess-run-with-piped-stdout-and-stderr
output = run(["foo"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
```

```snapshot
error[UP022]: Prefer `capture_output` over sending `stdout` and `stderr` to `PIPE`
 --> src/mdtest_snippet.py:5:10
  |
5 | output = run(["foo"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `capture_output` keyword argument
  |
4 | # snapshot: subprocess-run-with-piped-stdout-and-stderr
  - output = run(["foo"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
5 + output = run(["foo"], capture_output=True)
6 | # snapshot: subprocess-run-with-piped-stdout-and-stderr
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: subprocess-run-with-piped-stdout-and-stderr
output = subprocess.run(["foo"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
```

```snapshot
error[UP022]: Prefer `capture_output` over sending `stdout` and `stderr` to `PIPE`
 --> src/mdtest_snippet.py:7:10
  |
7 | output = subprocess.run(["foo"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `capture_output` keyword argument
  |
6 | # snapshot: subprocess-run-with-piped-stdout-and-stderr
  - output = subprocess.run(["foo"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)
7 + output = subprocess.run(["foo"], capture_output=True)
8 | # snapshot: subprocess-run-with-piped-stdout-and-stderr
  |
note: This is an unsafe fix and may change runtime behavior
```

The replacement respects argument order and preserves unrelated arguments.

<!-- fmt:off -->

```py
# snapshot: subprocess-run-with-piped-stdout-and-stderr
output = subprocess.run(stdout=subprocess.PIPE, args=["foo"],  stderr=subprocess.PIPE)
```

```snapshot
error[UP022]: Prefer `capture_output` over sending `stdout` and `stderr` to `PIPE`
 --> src/mdtest_snippet.py:9:10
  |
9 | output = subprocess.run(stdout=subprocess.PIPE, args=["foo"],  stderr=subprocess.PIPE)
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `capture_output` keyword argument
   |
8  | # snapshot: subprocess-run-with-piped-stdout-and-stderr
   - output = subprocess.run(stdout=subprocess.PIPE, args=["foo"],  stderr=subprocess.PIPE)
9  + output = subprocess.run(capture_output=True, args=["foo"])
10 | # snapshot: subprocess-run-with-piped-stdout-and-stderr
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

```py
# snapshot: subprocess-run-with-piped-stdout-and-stderr
output = subprocess.run(
    ["foo"], stdout=subprocess.PIPE, check=True, stderr=subprocess.PIPE
)
```

```snapshot
error[UP022]: Prefer `capture_output` over sending `stdout` and `stderr` to `PIPE`
  --> src/mdtest_snippet.py:11:10
   |
11 |   output = subprocess.run(
   |  __________^
12 | |     ["foo"], stdout=subprocess.PIPE, check=True, stderr=subprocess.PIPE
13 | | )
   | |_^
help: Replace with `capture_output` keyword argument
   |
11 | output = subprocess.run(
   -     ["foo"], stdout=subprocess.PIPE, check=True, stderr=subprocess.PIPE
12 +     ["foo"], capture_output=True, check=True
13 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: subprocess-run-with-piped-stdout-and-stderr
output = subprocess.run(
    ["foo"], stderr=subprocess.PIPE, check=True, stdout=subprocess.PIPE
)
```

```snapshot
error[UP022]: Prefer `capture_output` over sending `stdout` and `stderr` to `PIPE`
  --> src/mdtest_snippet.py:15:10
   |
15 |   output = subprocess.run(
   |  __________^
16 | |     ["foo"], stderr=subprocess.PIPE, check=True, stdout=subprocess.PIPE
17 | | )
   | |_^
help: Replace with `capture_output` keyword argument
   |
15 | output = subprocess.run(
   -     ["foo"], stderr=subprocess.PIPE, check=True, stdout=subprocess.PIPE
16 +     ["foo"], capture_output=True, check=True
17 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: subprocess-run-with-piped-stdout-and-stderr
output = subprocess.run(
    ["foo"],
    stdout=subprocess.PIPE,
    check=True,
    stderr=subprocess.PIPE,
    text=True,
    encoding="utf-8",
    close_fds=True,
)
```

```snapshot
error[UP022]: Prefer `capture_output` over sending `stdout` and `stderr` to `PIPE`
  --> src/mdtest_snippet.py:19:10
   |
19 |   output = subprocess.run(
   |  __________^
20 | |     ["foo"],
21 | |     stdout=subprocess.PIPE,
22 | |     check=True,
23 | |     stderr=subprocess.PIPE,
24 | |     text=True,
25 | |     encoding="utf-8",
26 | |     close_fds=True,
27 | | )
   | |_^
help: Replace with `capture_output` keyword argument
   |
20 |     ["foo"],
   -     stdout=subprocess.PIPE,
21 +     capture_output=True,
22 |     check=True,
   -     stderr=subprocess.PIPE,
23 |     text=True,
   |
note: This is an unsafe fix and may change runtime behavior
```

Indented calls retain the same keyword edits.

```py
if output:
    # snapshot: subprocess-run-with-piped-stdout-and-stderr
    output = subprocess.run(
        ["foo"],
        stdout=subprocess.PIPE,
        check=True,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
    )
```

```snapshot
error[UP022]: Prefer `capture_output` over sending `stdout` and `stderr` to `PIPE`
  --> src/mdtest_snippet.py:30:14
   |
30 |       output = subprocess.run(
   |  ______________^
31 | |         ["foo"],
32 | |         stdout=subprocess.PIPE,
33 | |         check=True,
34 | |         stderr=subprocess.PIPE,
35 | |         text=True,
36 | |         encoding="utf-8",
37 | |     )
   | |_____^
help: Replace with `capture_output` keyword argument
   |
31 |         ["foo"],
   -         stdout=subprocess.PIPE,
32 +         capture_output=True,
33 |         check=True,
   -         stderr=subprocess.PIPE,
34 |         text=True,
   |
note: This is an unsafe fix and may change runtime behavior
```

If `capture_output` is already present, Ruff reports the call without offering a fix.

```py
# snapshot: subprocess-run-with-piped-stdout-and-stderr
output = subprocess.run(
    ["foo"], stdout=subprocess.PIPE, capture_output=True, stderr=subprocess.PIPE
)
```

```snapshot
error[UP022]: Prefer `capture_output` over sending `stdout` and `stderr` to `PIPE`
  --> src/mdtest_snippet.py:39:10
   |
39 |   output = subprocess.run(
   |  __________^
40 | |     ["foo"], stdout=subprocess.PIPE, capture_output=True, stderr=subprocess.PIPE
41 | | )
   | |_^
help: Replace with `capture_output` keyword argument
```

```py
# snapshot: subprocess-run-with-piped-stdout-and-stderr
output = subprocess.run(
    ["foo"], stdout=subprocess.PIPE, capture_output=False, stderr=subprocess.PIPE
)

# snapshot: subprocess-run-with-piped-stdout-and-stderr
output = subprocess.run(
    ["foo"], capture_output=False, stdout=subprocess.PIPE, stderr=subprocess.PIPE
)
```

```snapshot
error[UP022]: Prefer `capture_output` over sending `stdout` and `stderr` to `PIPE`
  --> src/mdtest_snippet.py:43:10
   |
43 |   output = subprocess.run(
   |  __________^
44 | |     ["foo"], stdout=subprocess.PIPE, capture_output=False, stderr=subprocess.PIPE
45 | | )
   | |_^
help: Replace with `capture_output` keyword argument


error[UP022]: Prefer `capture_output` over sending `stdout` and `stderr` to `PIPE`
  --> src/mdtest_snippet.py:48:10
   |
48 |   output = subprocess.run(
   |  __________^
49 | |     ["foo"], capture_output=False, stdout=subprocess.PIPE, stderr=subprocess.PIPE
50 | | )
   | |_^
help: Replace with `capture_output` keyword argument
```

Parentheses around either removed value are handled even when another keyword follows.

```py
# A removed keyword argument with a parenthesized value that is not the last argument
# snapshot: subprocess-run-with-piped-stdout-and-stderr
subprocess.run(["foo"], stdout=subprocess.PIPE, stderr=(subprocess.PIPE), text=True)
```

```snapshot
error[UP022]: Prefer `capture_output` over sending `stdout` and `stderr` to `PIPE`
  --> src/mdtest_snippet.py:53:1
   |
53 | subprocess.run(["foo"], stdout=subprocess.PIPE, stderr=(subprocess.PIPE), text=True)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `capture_output` keyword argument
   |
52 | # snapshot: subprocess-run-with-piped-stdout-and-stderr
   - subprocess.run(["foo"], stdout=subprocess.PIPE, stderr=(subprocess.PIPE), text=True)
53 + subprocess.run(["foo"], capture_output=True, text=True)
54 | # snapshot: subprocess-run-with-piped-stdout-and-stderr
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: subprocess-run-with-piped-stdout-and-stderr
subprocess.run(["foo"], stdout=(subprocess.PIPE), stderr=subprocess.PIPE, text=True)
```

```snapshot
error[UP022]: Prefer `capture_output` over sending `stdout` and `stderr` to `PIPE`
  --> src/mdtest_snippet.py:55:1
   |
55 | subprocess.run(["foo"], stdout=(subprocess.PIPE), stderr=subprocess.PIPE, text=True)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `capture_output` keyword argument
   |
54 | # snapshot: subprocess-run-with-piped-stdout-and-stderr
   - subprocess.run(["foo"], stdout=(subprocess.PIPE), stderr=subprocess.PIPE, text=True)
55 + subprocess.run(["foo"], capture_output=True, text=True)
56 | # OK
   |
note: This is an unsafe fix and may change runtime behavior
```

Unrelated `PIPE` names and values other than `subprocess.PIPE` are not reported.

```py
# OK
from foo import PIPE

subprocess.run(["foo"], stdout=PIPE, stderr=PIPE)
run(["foo"], stdout=None, stderr=PIPE)
```
