# `implicit-cwd` (`FURB177`)

```toml
target-version = "py315"
lint.select = ["FURB177"]
```

## Current directory lookups

Resolving a `Path` with no positional path, an empty string, or `"."` can be replaced with
`Path.cwd()`. The fix is unsafe and uses the available imported `Path` binding even for a
qualified original call.

```py
import pathlib
from pathlib import Path

# snapshot: implicit-cwd
_ = Path().resolve()
# snapshot: implicit-cwd
_ = pathlib.Path().resolve()

# snapshot: implicit-cwd
_ = Path("").resolve()
# error: [implicit-cwd] "Prefer `Path.cwd()` over `Path().resolve()` for current-directory lookups"
_ = pathlib.Path("").resolve()

# error: [implicit-cwd] "Prefer `Path.cwd()` over `Path().resolve()` for current-directory lookups"
_ = Path(".").resolve()
# snapshot: implicit-cwd
_ = pathlib.Path(".").resolve()
```

```snapshot
error[FURB177]: Prefer `Path.cwd()` over `Path().resolve()` for current-directory lookups
 --> src/mdtest_snippet.py:5:5
  |
5 | _ = Path().resolve()
  |     ^^^^^^^^^^^^^^^^
help: Replace `Path().resolve()` with `Path.cwd()`
  |
4 | # snapshot: implicit-cwd
  - _ = Path().resolve()
5 + _ = Path.cwd()
6 | # snapshot: implicit-cwd
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB177]: Prefer `Path.cwd()` over `Path().resolve()` for current-directory lookups
 --> src/mdtest_snippet.py:7:5
  |
7 | _ = pathlib.Path().resolve()
  |     ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `Path().resolve()` with `Path.cwd()`
  |
6 | # snapshot: implicit-cwd
  - _ = pathlib.Path().resolve()
7 + _ = Path.cwd()
8 |
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB177]: Prefer `Path.cwd()` over `Path().resolve()` for current-directory lookups
  --> src/mdtest_snippet.py:10:5
   |
10 | _ = Path("").resolve()
   |     ^^^^^^^^^^^^^^^^^^
help: Replace `Path().resolve()` with `Path.cwd()`
   |
9  | # snapshot: implicit-cwd
   - _ = Path("").resolve()
10 + _ = Path.cwd()
11 | # error: [implicit-cwd] "Prefer `Path.cwd()` over `Path().resolve()` for current-directory lookups"
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB177]: Prefer `Path.cwd()` over `Path().resolve()` for current-directory lookups
  --> src/mdtest_snippet.py:17:5
   |
17 | _ = pathlib.Path(".").resolve()
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `Path().resolve()` with `Path.cwd()`
   |
16 | # snapshot: implicit-cwd
   - _ = pathlib.Path(".").resolve()
17 + _ = Path.cwd()
18 | # snapshot: implicit-cwd
   |
note: This is an unsafe fix and may change runtime behavior
```

Keyword arguments passed to the original `Path` constructor are removed by the same unsafe fix.

```py
# snapshot: implicit-cwd
_ = Path("", **kwargs).resolve()
# snapshot: implicit-cwd
_ = pathlib.Path("", **kwargs).resolve()

# error: [implicit-cwd] "Prefer `Path.cwd()` over `Path().resolve()` for current-directory lookups"
_ = Path(".", **kwargs).resolve()
# error: [implicit-cwd] "Prefer `Path.cwd()` over `Path().resolve()` for current-directory lookups"
_ = pathlib.Path(".", **kwargs).resolve()
```

```snapshot
error[FURB177]: Prefer `Path.cwd()` over `Path().resolve()` for current-directory lookups
  --> src/mdtest_snippet.py:19:5
   |
19 | _ = Path("", **kwargs).resolve()
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `Path().resolve()` with `Path.cwd()`
   |
18 | # snapshot: implicit-cwd
   - _ = Path("", **kwargs).resolve()
19 + _ = Path.cwd()
20 | # snapshot: implicit-cwd
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB177]: Prefer `Path.cwd()` over `Path().resolve()` for current-directory lookups
  --> src/mdtest_snippet.py:21:5
   |
21 | _ = pathlib.Path("", **kwargs).resolve()
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `Path().resolve()` with `Path.cwd()`
   |
20 | # snapshot: implicit-cwd
   - _ = pathlib.Path("", **kwargs).resolve()
21 + _ = Path.cwd()
22 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Existing `cwd` calls, non-current paths, multiple path components, and starred positional
arguments are not reported.

```py
_ = Path.cwd()
_ = pathlib.Path.cwd()

_ = Path("foo").resolve()
_ = pathlib.Path("foo").resolve()

_ = Path(".", "foo").resolve()
_ = pathlib.Path(".", "foo").resolve()

_ = Path(*args).resolve()
_ = pathlib.Path(*args).resolve()
```
