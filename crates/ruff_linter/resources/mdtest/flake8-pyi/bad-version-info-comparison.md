# `bad-version-info-comparison` (`PYI006`)

```toml
target-version = "py315"
lint.select = ["PYI006"]
```

## Version comparisons

Version checks use `<` or `>=`; equality, `<=`, and `>` comparisons are reported.

```pyi
import sys
from sys import version_info as python_version

if sys.version_info < (3, 9): ...
if sys.version_info >= (3, 9): ...
if sys.version_info == (3, 9): ...  # snapshot: bad-version-info-comparison
```

```snapshot
error[PYI006]: Use `<` or `>=` for `sys.version_info` comparisons
 --> src/mdtest_snippet.pyi:6:4
  |
6 | if sys.version_info == (3, 9): ...  # snapshot: bad-version-info-comparison
  |    ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
if sys.version_info == (3, 9): ...  # error: [bad-version-info-comparison]
if sys.version_info <= (3, 10): ...  # error: [bad-version-info-comparison]
if sys.version_info <= (3, 10): ...  # error: [bad-version-info-comparison]
```

The same comparison restriction applies to `elif` clauses and imported aliases.

```pyi
if sys.version_info > (3, 10): ...  # error: [bad-version-info-comparison]
elif sys.version_info > (3, 11): ...  # snapshot: bad-version-info-comparison
```

```snapshot
error[PYI006]: Use `<` or `>=` for `sys.version_info` comparisons
  --> src/mdtest_snippet.pyi:11:6
   |
11 | elif sys.version_info > (3, 11): ...  # snapshot: bad-version-info-comparison
   |      ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
if python_version > (3, 10): ...  # error: [bad-version-info-comparison]
elif python_version == (3, 11): ...  # error: [bad-version-info-comparison]
```
