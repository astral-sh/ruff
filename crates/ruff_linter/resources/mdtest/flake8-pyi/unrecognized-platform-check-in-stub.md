# `unrecognized-platform-check-in-stub` (`PYI007`)

```toml
target-version = "py315"
lint.select = ["PYI007"]
```

## Platform comparisons

A stub platform check uses equality or inequality with a string. Membership, ordering, and numeric
comparisons are rejected.

```pyi
import sys

if sys.platform == "platform_name_1": ...
if sys.platform != "platform_name_2": ...
```

```pyi
# snapshot: unrecognized-platform-check-in-stub
if sys.platform in ["linux"]: ...
```

```snapshot
error[PYI007]: Unrecognized `sys.platform` check
 --> src/mdtest_snippet.pyi:6:4
  |
6 | if sys.platform in ["linux"]: ...
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
# error: [unrecognized-platform-check-in-stub]
if sys.platform > 3: ...
# error: [unrecognized-platform-check-in-stub]
if sys.platform == 10.12: ...
```

## Python source

Runtime modules can use these comparisons.

```py
import sys

if sys.platform == "platform_name_1":
    ...
if sys.platform != "platform_name_2":
    ...
if sys.platform in ["linux"]:
    ...
if sys.platform > 3:
    ...
if sys.platform == 10.12:
    ...
```
