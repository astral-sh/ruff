# `deprecated-byte-string-type` (`PYI057`)

```toml
target-version = "py315"
lint.select = ["PYI057"]
```

## Imports and annotations

`ByteString` from `typing` or `collections.abc` is deprecated and has unclear semantics. Ruff
reports both direct imports and qualified annotations; an unrelated module's `ByteString` is
accepted.

```pyi
import typing
import collections.abc
import foo
from typing import ByteString  # snapshot: deprecated-byte-string-type
```

```snapshot
error[PYI057]: Do not use `typing.ByteString`, which has unclear semantics and is deprecated
 --> src/mdtest_snippet.pyi:4:20
  |
4 | from typing import ByteString  # snapshot: deprecated-byte-string-type
  |                    ^^^^^^^^^^
```

```pyi
# error: [deprecated-byte-string-type] "Do not use `collections.abc.ByteString`"
from collections.abc import ByteString
from foo import ByteString

a: typing.ByteString  # snapshot: deprecated-byte-string-type
```

```snapshot
error[PYI057]: Do not use `typing.ByteString`, which has unclear semantics and is deprecated
 --> src/mdtest_snippet.pyi:9:4
  |
9 | a: typing.ByteString  # snapshot: deprecated-byte-string-type
  |    ^^^^^^^^^^^^^^^^^
```

```pyi
# error: [deprecated-byte-string-type] "Do not use `collections.abc.ByteString`"
b: collections.abc.ByteString
c: foo.ByteString
```
