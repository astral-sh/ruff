# `unrecognized-platform-name-in-stub` (`PYI008`)

```toml
target-version = "py315"
lint.select = ["PYI008"]
```

## Platform names

A stub platform comparison must use a recognized platform name.

```pyi
import sys
```

```pyi
# snapshot: unrecognized-platform-name-in-stub
if sys.platform == "linus": ...
```

```snapshot
error[PYI008]: Unrecognized platform `linus`
 --> src/mdtest_snippet.pyi:3:20
  |
3 | if sys.platform == "linus": ...
  |                    ^^^^^^^
```

```pyi
if sys.platform != "linux": ...
if sys.platform == "win32": ...
if sys.platform != "darwin": ...
if sys.platform == "cygwin": ...
```

## Python source

Runtime modules can compare platform names not recognized by the stub rule.

```py
import sys

if sys.platform == "linus":
    ...
if sys.platform != "linux":
    ...
if sys.platform == "win32":
    ...
if sys.platform != "darwin":
    ...
if sys.platform == "cygwin":
    ...
```
