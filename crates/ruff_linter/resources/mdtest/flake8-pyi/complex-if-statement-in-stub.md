# `complex-if-statement-in-stub` (`PYI002`)

```toml
target-version = "py315"
lint.select = ["PYI002"]
```

## Conditional checks

Ruff reports conditions that inspect unrelated `sys` attributes, reverse a platform comparison, or
call `hasattr`.

```pyi
import sys
```

```pyi
# snapshot: complex-if-statement-in-stub
if sys.version == "Python 2.7.10": ...
```

```snapshot
error[PYI002]: `if` test in a stub file must be a simple comparison against `sys.platform` or `sys.version_info`
 --> src/mdtest_snippet.pyi:3:4
  |
3 | if sys.version == "Python 2.7.10": ...
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
# error: [complex-if-statement-in-stub]
if "linux" == sys.platform: ...
# error: [complex-if-statement-in-stub]
if hasattr(sys, "maxint"): ...
# error: [complex-if-statement-in-stub]
if sys.maxsize == 42: ...
```

## Python source

Runtime modules can use arbitrary conditions.

```py
import sys

if sys.version == "Python 2.7.10":
    ...
if "linux" == sys.platform:
    ...
if hasattr(sys, "maxint"):
    ...
if sys.maxsize == 42:
    ...
```
