# `future-rewritable-type-annotation` (`FA100`)

```toml
target-version = "py37"
lint.select = ["FA100"]
```

## Mixed import forms

Both a directly imported type in a parameter annotation and an aliased module type in a local annotation
can be simplified after postponing annotation evaluation. The import insertion is unsafe because it
changes when annotations are evaluated.

```py
from typing import List
import typing as t


def main(_: List[int]) -> None:  # snapshot: future-rewritable-type-annotation
    a_list: t.List[str] = []  # snapshot: future-rewritable-type-annotation
    a_list.append("hello")

```

```snapshot
error[FA100]: Add `from __future__ import annotations` to simplify `typing.List`
 --> src/mdtest_snippet.py:5:13
  |
5 | def main(_: List[int]) -> None:  # snapshot: future-rewritable-type-annotation
  |             ^^^^
help: Add `from __future__ import annotations`
  |
1 + from __future__ import annotations
2 | from typing import List
  |
note: This is an unsafe fix and may change runtime behavior


error[FA100]: Add `from __future__ import annotations` to simplify `typing.List`
 --> src/mdtest_snippet.py:6:13
  |
6 |     a_list: t.List[str] = []  # snapshot: future-rewritable-type-annotation
  |             ^^^^^^
help: Add `from __future__ import annotations`
  |
1 + from __future__ import annotations
2 | from typing import List
  |
note: This is an unsafe fix and may change runtime behavior
```

## Direct type import

A directly imported legacy `typing.List` is highlighted by its imported name.

```py
from typing import List


def main() -> None:
    a_list: List[str] = []  # snapshot: future-rewritable-type-annotation
    a_list.append("hello")

```

```snapshot
error[FA100]: Add `from __future__ import annotations` to simplify `typing.List`
 --> src/mdtest_snippet.py:5:13
  |
5 |     a_list: List[str] = []  # snapshot: future-rewritable-type-annotation
  |             ^^^^
help: Add `from __future__ import annotations`
  |
1 + from __future__ import annotations
2 | from typing import List
  |
note: This is an unsafe fix and may change runtime behavior
```

## Nested legacy types

Both `List` and nested `Optional` are reported independently. The `cast` expression is not an
annotation and is left alone.

```py
from typing import Dict, List, Optional, Set, Union, cast


def main() -> None:
    # snapshot: future-rewritable-type-annotation
    # snapshot: future-rewritable-type-annotation
    a_list: List[Optional[str]] = []
    a_list.append("hello")
    a_dict = cast(Dict[int | None, Union[int, Set[bool]]], {})
    a_dict[1] = {True, False}

```

```snapshot
error[FA100]: Add `from __future__ import annotations` to simplify `typing.List`
 --> src/mdtest_snippet.py:7:13
  |
7 |     a_list: List[Optional[str]] = []
  |             ^^^^
help: Add `from __future__ import annotations`
  |
1 + from __future__ import annotations
2 | from typing import Dict, List, Optional, Set, Union, cast
  |
note: This is an unsafe fix and may change runtime behavior


error[FA100]: Add `from __future__ import annotations` to simplify `typing.Optional`
 --> src/mdtest_snippet.py:7:18
  |
7 |     a_list: List[Optional[str]] = []
  |                  ^^^^^^^^
help: Add `from __future__ import annotations`
  |
1 + from __future__ import annotations
2 | from typing import Dict, List, Optional, Set, Union, cast
  |
note: This is an unsafe fix and may change runtime behavior
```

## Qualified module import

A module-qualified annotation highlights the complete `typing.List` expression.

```py
import typing


def main() -> None:
    a_list: typing.List[str] = []  # snapshot: future-rewritable-type-annotation
    a_list.append("hello")

```

```snapshot
error[FA100]: Add `from __future__ import annotations` to simplify `typing.List`
 --> src/mdtest_snippet.py:5:13
  |
5 |     a_list: typing.List[str] = []  # snapshot: future-rewritable-type-annotation
  |             ^^^^^^^^^^^
help: Add `from __future__ import annotations`
  |
1 + from __future__ import annotations
2 | import typing
  |
note: This is an unsafe fix and may change runtime behavior
```

## Aliased module import

The highlighted expression retains the module alias used by the annotation.

```py
import typing as t


def main() -> None:
    a_list: t.List[str] = []  # snapshot: future-rewritable-type-annotation
    a_list.append("hello")

```

```snapshot
error[FA100]: Add `from __future__ import annotations` to simplify `typing.List`
 --> src/mdtest_snippet.py:5:13
  |
5 |     a_list: t.List[str] = []  # snapshot: future-rewritable-type-annotation
  |             ^^^^^^
help: Add `from __future__ import annotations`
  |
1 + from __future__ import annotations
2 | import typing as t
  |
note: This is an unsafe fix and may change runtime behavior
```

## Type without a simplification

Inheriting from `NamedTuple` does not create an annotation that this rule can simplify.

```py
from typing import NamedTuple


class Stuff(NamedTuple):
    x: int


def main() -> None:
    a_list = Stuff(5)
    print(a_list)

```

## Names used as values or variables

Using a typing object as a value or naming a local variable `List` does not make it a legacy type
annotation.

```py
import typing

IRRELEVANT = typing.TypeVar


def main() -> None:
    List: list[str] = []
    List.append("hello")

```
