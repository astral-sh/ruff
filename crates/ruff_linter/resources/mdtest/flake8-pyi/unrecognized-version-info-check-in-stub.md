# `unrecognized-version-info-check-in-stub` (`PYI003`)

```toml
target-version = "py315"
lint.select = ["PYI003"]
```

## Indexed version components

The major version can be indexed with `0` and compared with an integer. Boolean, floating-point,
complex, tuple, and string values do not form recognized checks.

```pyi
import sys

if sys.version_info[0] == 2: ...
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info[0] == True: ...
# snapshot: unrecognized-version-info-check-in-stub
if sys.version_info[0.0] == 2: ...
```

```snapshot
error[PYI003]: Unrecognized `sys.version_info` check
 --> src/mdtest_snippet.pyi:7:4
  |
7 | if sys.version_info[0.0] == 2: ...
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info[False] == 2: ...
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info[0j] == 2: ...
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info[0] == (2, 7): ...
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info[0] == "2": ...
```

## Slices and tuples

Only the leading major or major-and-minor components are recognized. Slice bounds and tuple elements
must be integers, and the comparison value must be a tuple rather than a list or string.

```pyi
import sys
```

```pyi
# snapshot: unrecognized-version-info-check-in-stub
if sys.version_info[1:] >= (7, 11): ...
```

```snapshot
error[PYI003]: Unrecognized `sys.version_info` check
 --> src/mdtest_snippet.pyi:3:4
  |
3 | if sys.version_info[1:] >= (7, 11): ...
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info[::-1] < (11, 7): ...
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info[:3] >= (2, 7): ...
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info[:True] >= (2, 7): ...
if sys.version_info[:1] == (2,): ...
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info[:1] == (True,): ...
if sys.version_info[:1] == (2, 7): ...
if sys.version_info[:2] == (2, 7): ...
if sys.version_info[:2] == (2,): ...
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info[:2] == "lol": ...
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info[:2.0] >= (3, 9): ...
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info[:2j] >= (3, 9): ...
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info[:, :] >= (2, 7): ...
# snapshot: unrecognized-version-info-check-in-stub
if sys.version_info < [3, 0]: ...
```

```snapshot
error[PYI003]: Unrecognized `sys.version_info` check
  --> src/mdtest_snippet.pyi:25:4
   |
25 | if sys.version_info < [3, 0]: ...
   |    ^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
# error: [unrecognized-version-info-check-in-stub]
if sys.version_info < ("3", "0"): ...

if sys.version_info >= (3, 4, 3): ...
if sys.version_info == (3, 4): ...
if sys.version_info > (3, 0): ...
if sys.version_info <= (3, 0): ...
if sys.version_info < (3, 5): ...
if sys.version_info >= (3, 5): ...
if (2, 7) <= sys.version_info < (3, 5): ...
```
