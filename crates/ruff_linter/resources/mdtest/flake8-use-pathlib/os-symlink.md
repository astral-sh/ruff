# `os-symlink` (`PTH211`)

```toml
target-version = "py315"
lint.select = ["PTH211"]
lint.preview = false
```

## Symbolic links

`os.symlink` is reported in favor of `Path.symlink_to`. The check accepts the `Path` spelling.

```py
import os

from pathlib import Path

# snapshot: os-symlink
os.symlink("usr/bin/python", "tmp/python")

# snapshot: os-symlink
os.symlink(b"usr/bin/python", b"tmp/python")

Path("tmp/python").symlink_to("usr/bin/python")  # Ok
```

```snapshot
error[PTH211]: `os.symlink` should be replaced by `Path.symlink_to`
 --> src/mdtest_snippet.py:6:1
  |
6 | os.symlink("usr/bin/python", "tmp/python")
  | ^^^^^^^^^^
help: Replace with `Path(...).symlink_to(...)`


error[PTH211]: `os.symlink` should be replaced by `Path.symlink_to`
 --> src/mdtest_snippet.py:9:1
  |
9 | os.symlink(b"usr/bin/python", b"tmp/python")
  | ^^^^^^^^^^
help: Replace with `Path(...).symlink_to(...)`
```

Setting `target_is_directory` does not change that recommendation.

```py
# snapshot: os-symlink
os.symlink("usr/bin/python", "tmp/python", target_is_directory=True)

# error: 1 [os-symlink] "`os.symlink` should be replaced by `Path.symlink_to`"
os.symlink(b"usr/bin/python", b"tmp/python", target_is_directory=True)

Path("tmp/python").symlink_to("usr/bin/python", target_is_directory=True)  # Ok
```

```snapshot
error[PTH211]: `os.symlink` should be replaced by `Path.symlink_to`
  --> src/mdtest_snippet.py:13:1
   |
13 | os.symlink("usr/bin/python", "tmp/python", target_is_directory=True)
   | ^^^^^^^^^^
help: Replace with `Path(...).symlink_to(...)`
```

A nondefault `dir_fd` cannot be represented by `Path.symlink_to`, so the call is accepted.

```py
fd = os.open(".", os.O_RDONLY)

os.symlink(
    "source.txt", "link.txt", dir_fd=fd
)  # Ok: dir_fd is not supported by pathlib

os.close(fd)
```

Keyword arguments, including unknown keywords, are still reported in stable mode.

```py
# snapshot: os-symlink
os.symlink(src="usr/bin/python", dst="tmp/python", unknown=True)

# error: 1 [os-symlink] "`os.symlink` should be replaced by `Path.symlink_to`"
os.symlink("usr/bin/python", dst="tmp/python", target_is_directory=False)
```

```snapshot
error[PTH211]: `os.symlink` should be replaced by `Path.symlink_to`
  --> src/mdtest_snippet.py:27:1
   |
27 | os.symlink(src="usr/bin/python", dst="tmp/python", unknown=True)
   | ^^^^^^^^^^
help: Replace with `Path(...).symlink_to(...)`
```

An explicitly default `dir_fd=None` remains eligible for the diagnostic.

```py
# snapshot: os-symlink
os.symlink(src="usr/bin/python", dst="tmp/python", dir_fd=None)
```

```snapshot
error[PTH211]: `os.symlink` should be replaced by `Path.symlink_to`
  --> src/mdtest_snippet.py:32:1
   |
32 | os.symlink(src="usr/bin/python", dst="tmp/python", dir_fd=None)
   | ^^^^^^^^^^
help: Replace with `Path(...).symlink_to(...)`
```

Unusual whitespace and a nonboolean directory flag do not suppress the diagnostic.

```py
# fmt: off
# snapshot: os-symlink
os.symlink("usr/bin/python",  dst="tmp/python", target_is_directory=     True    )

# snapshot: os-symlink
os.symlink("usr/bin/python",  dst="tmp/python", target_is_directory="nonboolean")
```

```snapshot
error[PTH211]: `os.symlink` should be replaced by `Path.symlink_to`
  --> src/mdtest_snippet.py:35:1
   |
35 | os.symlink("usr/bin/python",  dst="tmp/python", target_is_directory=     True    )
   | ^^^^^^^^^^
help: Replace with `Path(...).symlink_to(...)`


error[PTH211]: `os.symlink` should be replaced by `Path.symlink_to`
  --> src/mdtest_snippet.py:38:1
   |
38 | os.symlink("usr/bin/python",  dst="tmp/python", target_is_directory="nonboolean")
   | ^^^^^^^^^^
help: Replace with `Path(...).symlink_to(...)`
```
