# `os-path-splitext` (`PTH122`)

## Reading the stem or extension

```toml
preview = true
lint.select = ["PTH122"]
```

Ruff can preserve the result when indexing the tuple for a simple filename.

<!-- fmt:off -->

```py
import os

extension = os.path.splitext("archive.tar.gz")[1]  # snapshot: os-path-splitext
stem = os.path.splitext("archive.tar.gz")[0]  # snapshot: os-path-splitext
```

```snapshot
error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
 --> src/mdtest_snippet.py:3:13
  |
3 | extension = os.path.splitext("archive.tar.gz")[1]  # snapshot: os-path-splitext
  |             ^^^^^^^^^^^^^^^^
help: Use `Path.suffix`
  |
1 | import os
2 + import pathlib
3 |
  - extension = os.path.splitext("archive.tar.gz")[1]  # snapshot: os-path-splitext
4 + extension = pathlib.Path("archive.tar.gz").suffix  # snapshot: os-path-splitext
5 | stem = os.path.splitext("archive.tar.gz")[0]  # snapshot: os-path-splitext
  |

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
 --> src/mdtest_snippet.py:4:8
  |
4 | stem = os.path.splitext("archive.tar.gz")[0]  # snapshot: os-path-splitext
  |        ^^^^^^^^^^^^^^^^
help: Use `Path.stem`
  |
1 | import os
2 + import pathlib
3 |
4 | extension = os.path.splitext("archive.tar.gz")[1]  # snapshot: os-path-splitext
  - stem = os.path.splitext("archive.tar.gz")[0]  # snapshot: os-path-splitext
5 + stem = pathlib.Path("archive.tar.gz").stem  # snapshot: os-path-splitext
  |
```

<!-- fmt:on -->

## Negative indices and import aliases

```toml
preview = true
lint.select = ["PTH122"]
```

Negative indices select the same fields. The fix reuses an existing `Path` import
and preserves operations outside the subscript.

<!-- fmt:off -->

```py
from os.path import splitext as split_extension
from pathlib import Path as FilePath

stem = split_extension("TEAM_1-final.TXT")[-2]  # snapshot: os-path-splitext
extension = (split_extension("TEAM_1-final.TXT"))[-1].lower()  # snapshot: os-path-splitext
```

```snapshot
error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
 --> src/mdtest_snippet.py:4:8
  |
4 | stem = split_extension("TEAM_1-final.TXT")[-2]  # snapshot: os-path-splitext
  |        ^^^^^^^^^^^^^^^
help: Use `Path.stem`
  |
3 |
  - stem = split_extension("TEAM_1-final.TXT")[-2]  # snapshot: os-path-splitext
4 + stem = FilePath("TEAM_1-final.TXT").stem  # snapshot: os-path-splitext
5 | extension = (split_extension("TEAM_1-final.TXT"))[-1].lower()  # snapshot: os-path-splitext
  |

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
 --> src/mdtest_snippet.py:5:14
  |
5 | extension = (split_extension("TEAM_1-final.TXT"))[-1].lower()  # snapshot: os-path-splitext
  |              ^^^^^^^^^^^^^^^
help: Use `Path.suffix`
  |
4 | stem = split_extension("TEAM_1-final.TXT")[-2]  # snapshot: os-path-splitext
  - extension = (split_extension("TEAM_1-final.TXT"))[-1].lower()  # snapshot: os-path-splitext
5 + extension = FilePath("TEAM_1-final.TXT").suffix.lower()  # snapshot: os-path-splitext
  |
```

<!-- fmt:on -->

## Adjacent keywords

```toml
preview = true
lint.select = ["PTH122"]
```

The replacement stays separate from adjacent keywords when the original
expression has no whitespace around it.

<!-- fmt:off -->

```py
import os

def extension():
    return(os.path.splitext("report.csv"))[1]or "unknown"  # snapshot: os-path-splitext
```

```snapshot
error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
 --> src/mdtest_snippet.py:4:12
  |
4 |     return(os.path.splitext("report.csv"))[1]or "unknown"  # snapshot: os-path-splitext
  |            ^^^^^^^^^^^^^^^^
help: Use `Path.suffix`
  |
1 | import os
2 + import pathlib
3 |
4 | def extension():
  -     return(os.path.splitext("report.csv"))[1]or "unknown"  # snapshot: os-path-splitext
5 +     return pathlib.Path("report.csv").suffix or "unknown"  # snapshot: os-path-splitext
  |
```

<!-- fmt:on -->

## Paths and expressions that require manual review

```toml
preview = true
lint.select = ["PTH122"]
```

Ruff keeps reporting calls when the filename, index, or way the result is used
does not allow a fix. It also leaves comments within the expression intact.

<!-- fmt:off -->

```py
from os.path import splitext

stem, extension = splitext("report.csv")  # snapshot: os-path-splitext
index = 1
extension = splitext("report.csv")[index]  # snapshot: os-path-splitext
extension = splitext("report.csv")[2]  # snapshot: os-path-splitext
extension = splitext("report.csv")[1:]  # snapshot: os-path-splitext
data = {}
item = data[splitext("report.csv")]  # snapshot: os-path-splitext
splitext("report.csv")[1] = "txt"  # snapshot: os-path-splitext
del splitext("report.csv")[0]  # snapshot: os-path-splitext

filename = "report.csv"
extension = splitext(filename)[1]  # snapshot: os-path-splitext
extension = splitext(p="report.csv")[1]  # snapshot: os-path-splitext
extension = splitext(b"report.csv")[1]  # snapshot: os-path-splitext
extension = splitext("report.csv/")[1]  # snapshot: os-path-splitext
extension = splitext("report.")[1]  # snapshot: os-path-splitext
extension = splitext(".env")[1]  # snapshot: os-path-splitext
extension = splitext(  # snapshot: os-path-splitext
    "report.csv",  # Default report format.
)[1]
```

```snapshot
error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
 --> src/mdtest_snippet.py:3:19
  |
3 | stem, extension = splitext("report.csv")  # snapshot: os-path-splitext
  |                   ^^^^^^^^

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
 --> src/mdtest_snippet.py:5:13
  |
5 | extension = splitext("report.csv")[index]  # snapshot: os-path-splitext
  |             ^^^^^^^^

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
 --> src/mdtest_snippet.py:6:13
  |
6 | extension = splitext("report.csv")[2]  # snapshot: os-path-splitext
  |             ^^^^^^^^

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
 --> src/mdtest_snippet.py:7:13
  |
7 | extension = splitext("report.csv")[1:]  # snapshot: os-path-splitext
  |             ^^^^^^^^

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
 --> src/mdtest_snippet.py:9:13
  |
9 | item = data[splitext("report.csv")]  # snapshot: os-path-splitext
  |             ^^^^^^^^

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
  --> src/mdtest_snippet.py:10:1
   |
10 | splitext("report.csv")[1] = "txt"  # snapshot: os-path-splitext
   | ^^^^^^^^

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
  --> src/mdtest_snippet.py:11:5
   |
11 | del splitext("report.csv")[0]  # snapshot: os-path-splitext
   |     ^^^^^^^^

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
  --> src/mdtest_snippet.py:14:13
   |
14 | extension = splitext(filename)[1]  # snapshot: os-path-splitext
   |             ^^^^^^^^

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
  --> src/mdtest_snippet.py:15:13
   |
15 | extension = splitext(p="report.csv")[1]  # snapshot: os-path-splitext
   |             ^^^^^^^^

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
  --> src/mdtest_snippet.py:16:13
   |
16 | extension = splitext(b"report.csv")[1]  # snapshot: os-path-splitext
   |             ^^^^^^^^

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
  --> src/mdtest_snippet.py:17:13
   |
17 | extension = splitext("report.csv/")[1]  # snapshot: os-path-splitext
   |             ^^^^^^^^

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
  --> src/mdtest_snippet.py:18:13
   |
18 | extension = splitext("report.")[1]  # snapshot: os-path-splitext
   |             ^^^^^^^^

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
  --> src/mdtest_snippet.py:19:13
   |
19 | extension = splitext(".env")[1]  # snapshot: os-path-splitext
   |             ^^^^^^^^

error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
  --> src/mdtest_snippet.py:20:13
   |
20 | extension = splitext(  # snapshot: os-path-splitext
   |             ^^^^^^^^
```

<!-- fmt:on -->

## Stable mode

```toml
preview = false
lint.select = ["PTH122"]
```

The rule reports the diagnostic in stable mode without offering a fix.

<!-- fmt:off -->

```py
import os

extension = os.path.splitext("report.csv")[1]  # snapshot: os-path-splitext
```

```snapshot
error[PTH122]: `os.path.splitext()` should be replaced by `Path.suffix`, `Path.stem`, and `Path.parent`
 --> src/mdtest_snippet.py:3:13
  |
3 | extension = os.path.splitext("report.csv")[1]  # snapshot: os-path-splitext
  |             ^^^^^^^^^^^^^^^^
```

<!-- fmt:on -->
