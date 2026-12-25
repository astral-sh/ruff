# `banned-api` (`TID251`)

```toml
target-version = "py315"
lint.select = ["TID251"]

[lint.flake8-tidy-imports.banned-api]
"cgi".msg = "The cgi module is deprecated."
"typing.TypedDict".msg = "Use typing_extensions.TypedDict instead."
".dict.fromkeys".msg = "Use a dict comprehension instead."
```

## Banned modules

A banned module cannot be imported directly or through a `from` import. The ban also applies to its submodules.

```py
import cgi  # snapshot: banned-api
```

```snapshot
error[TID251]: `cgi` is banned: The cgi module is deprecated.
 --> src/mdtest_snippet.py:1:8
  |
1 | import cgi  # snapshot: banned-api
  |        ^^^
```

```py
from cgi import *  # snapshot: banned-api
```

```snapshot
error[TID251]: `cgi` is banned: The cgi module is deprecated.
 --> src/mdtest_snippet.py:2:1
  |
2 | from cgi import *  # snapshot: banned-api
  | ^^^^^^^^^^^^^^^^^
```

```py
# error: 1 [banned-api] "`cgi` is banned: The cgi module is deprecated."
from cgi import a, b, c

import cgi.foo.bar  # snapshot: banned-api
```

```snapshot
error[TID251]: `cgi` is banned: The cgi module is deprecated.
 --> src/mdtest_snippet.py:6:8
  |
6 | import cgi.foo.bar  # snapshot: banned-api
  |        ^^^^^^^^^^^
```

```py
# error: 1 [banned-api] "`cgi` is banned: The cgi module is deprecated."
from cgi.foo import bar

from cgi.foo.bar import *  # error: 1 [banned-api] "`cgi` is banned: The cgi module is deprecated."
```

## Banned members

A banned module member is reported when imported, accessed through the module, called, or accessed through an alias. A relative import with the same spelling is unrelated.

```py
from typing import TypedDict  # snapshot: banned-api
```

```snapshot
error[TID251]: `typing.TypedDict` is banned: Use typing_extensions.TypedDict instead.
 --> src/mdtest_snippet.py:1:20
  |
1 | from typing import TypedDict  # snapshot: banned-api
  |                    ^^^^^^^^^
```

```py
import typing

typing.TypedDict  # snapshot: banned-api
```

```snapshot
error[TID251]: `typing.TypedDict` is banned: Use typing_extensions.TypedDict instead.
 --> src/mdtest_snippet.py:4:1
  |
4 | typing.TypedDict  # snapshot: banned-api
  | ^^^^^^^^^^^^^^^^
```

```py
typing.TypedDict.anything  # error: 1 [banned-api] "`typing.TypedDict` is banned: Use typing_extensions.TypedDict instead."

typing.TypedDict()  # error: 1 [banned-api] "`typing.TypedDict` is banned: Use typing_extensions.TypedDict instead."

typing.TypedDict.anything()  # error: 1 [banned-api] "`typing.TypedDict` is banned: Use typing_extensions.TypedDict instead."

import typing as totally_not_typing

totally_not_typing.TypedDict  # snapshot: banned-api
```

```snapshot
error[TID251]: `typing.TypedDict` is banned: Use typing_extensions.TypedDict instead.
  --> src/mdtest_snippet.py:13:1
   |
13 | totally_not_typing.TypedDict  # snapshot: banned-api
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
from .typing import TypedDict
```

## Implicit builtins

A ban on `.dict.fromkeys` matches the implicit builtin, but not the explicitly qualified `builtins.dict.fromkeys`.

```py
import builtins

dict.fromkeys([])  # snapshot: banned-api
```

```snapshot
error[TID251]: `.dict.fromkeys` is banned: Use a dict comprehension instead.
 --> src/mdtest_snippet.py:3:1
  |
3 | dict.fromkeys([])  # snapshot: banned-api
  | ^^^^^^^^^^^^^
```

```py
builtins.dict.fromkeys([])
```

## Banned methods on annotated receivers

In preview mode, a banned method is also reported when it is called on a value whose type is
known from a type annotation, whether the annotation is on a parameter or on an assignment.
`Annotated` wrappers are unwrapped. The class-level call is reported with or without preview.

### Preview enabled

```toml
target-version = "py315"
lint.select = ["TID251"]
lint.preview = true

[lint.flake8-tidy-imports.banned-api]
"pathlib.Path.unlink".msg = "Use the project cleanup helper."
"pytest.MonkeyPatch.setattr".msg = "Avoid patching attributes in tests."
```

```py
from pathlib import Path
from typing import Annotated

import pytest


def remove(path: Path) -> None:
    path.unlink()  # error: [banned-api] "`pathlib.Path.unlink` is banned: Use the project cleanup helper."
    Path.unlink(path)  # error: [banned-api] "`pathlib.Path.unlink` is banned: Use the project cleanup helper."


def test_example(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr("os.getcwd", lambda: "/")  # error: [banned-api] "`pytest.MonkeyPatch.setattr` is banned: Avoid patching attributes in tests."
    pytest.MonkeyPatch.setattr(monkeypatch, "os.getcwd", lambda: "/")  # error: [banned-api] "`pytest.MonkeyPatch.setattr` is banned: Avoid patching attributes in tests."


def remove_annotated(path: Annotated[Path, "meta"]) -> None:
    path.unlink()  # error: [banned-api] "`pathlib.Path.unlink` is banned: Use the project cleanup helper."


def remove_assigned() -> None:
    target: Path = Path("file.txt")
    target.unlink()  # error: [banned-api] "`pathlib.Path.unlink` is banned: Use the project cleanup helper."
```

Receivers without an annotation, receivers annotated with an unrelated type, and non-banned
methods on annotated receivers are not reported.

```py
from pathlib import Path


def remove_unannotated(path) -> None:
    path.unlink()


def remove_other(path: str) -> None:
    path.unlink()


def read(path: Path) -> None:
    path.read_text()
```

### Preview disabled

Without preview, only the class-level call is reported; calls on annotated receivers are not.

```toml
target-version = "py315"
lint.select = ["TID251"]
lint.preview = false

[lint.flake8-tidy-imports.banned-api]
"pathlib.Path.unlink".msg = "Use the project cleanup helper."
```

```py
from pathlib import Path


def remove(path: Path) -> None:
    path.unlink()
    Path.unlink(path)  # error: [banned-api] "`pathlib.Path.unlink` is banned: Use the project cleanup helper."
```
