# `redefined-while-unused` (`F811`)

```toml
target-version = "py315"
lint.select = ["F811"]
```

## Repeated names in one import

An import can bind the same alias twice. Ruff highlights both bindings on the same line.

### Import statement

```py
import fu as FU, bar as FU  # snapshot: redefined-while-unused
```

```snapshot
error[F811]: Redefinition of unused `FU` from line 1
 --> src/mdtest_snippet.py:1:25
  |
1 | import fu as FU, bar as FU  # snapshot: redefined-while-unused
  |              --         ^^ `FU` redefined here
  |              |
  |              previous definition of `FU` here
help: Remove definition: `FU`
```

### From-import statement

```py
# error: 34 [redefined-while-unused] "Redefinition of unused `FU` from line 2"
from moo import fu as FU, bar as FU
```

## Assignment on the same line as an import

Assigning an imported name on the same line redefines the unused binding. The assignment may also unpack a tuple or list.

### Scalar target

<!-- fmt:off -->

```py
import fu; fu = 3  # snapshot: redefined-while-unused
```

```snapshot
error[F811]: Redefinition of unused `fu` from line 1
 --> src/mdtest_snippet.py:1:12
  |
1 | import fu; fu = 3  # snapshot: redefined-while-unused
  |        --  ^^ `fu` redefined here
  |        |
  |        previous definition of `fu` here
help: Remove definition: `fu`
```

<!-- fmt:on -->

### Tuple target

<!-- fmt:off -->

```py
import fu; fu, bar = 3  # error: 12 [redefined-while-unused] "Redefinition of unused `fu` from line 1"
```

<!-- fmt:on -->

### List target

<!-- fmt:off -->

```py
import fu; [fu, bar] = 3  # error: 13 [redefined-while-unused] "Redefinition of unused `fu` from line 1"
```

<!-- fmt:on -->

## Decorated functions

A decorated function can be redefined by another function with the same name.

```py
def foo(x):
    return x


@foo
def bar():
    pass


def bar():  # error: 5 [redefined-while-unused] "Redefinition of unused `bar` from line 6"
    pass
```

## Conditional and exception branches

### Repeated import in one conditional branch

The second import is redundant and can be removed safely.

```py
i = 2
if i == 1:
    import os

    # snapshot: redefined-while-unused
    import os
os.path
```

```snapshot
error[F811]: Redefinition of unused `os` from line 3
 --> src/mdtest_snippet.py:6:12
  |
3 |     import os
  |            -- previous definition of `os` here
4 |
5 |     # snapshot: redefined-while-unused
6 |     import os
  |            ^^ `os` redefined here
help: Remove definition: `os`
  |
5 |     # snapshot: redefined-while-unused
  -     import os
6 | os.path
  |
```

### Imports in opposite conditional branches

Imports in mutually exclusive branches do not redefine one another.

```py
i = 2
if i == 1:
    import os
else:
    import os
os.path
```

### Repeated import in a try suite

Two imports in the same `try` suite redefine the same name.

```py
try:
    import os

    # error: 12 [redefined-while-unused] "Redefinition of unused `os` from line 2"
    import os
except:
    pass
os.path
```

### Imports in try and except suites

An import in the exception handler is an accepted fallback.

```py
try:
    import os
except:
    import os
os.path
```

### Nested conditionals and exception handlers

A fallback import is accepted even when the first import is nested in conditional branches.

```py
try:
    if True:
        if True:
            import os
except:
    import os
os.path
```

### Multiple exception handlers

Imports in separate handlers are mutually exclusive.

```py
try:
    from aa import mixer
except AttributeError:
    from bb import mixer
except RuntimeError:
    from cc import mixer
except:
    from dd import mixer
mixer(123)
```

### Try and else suites

The `else` suite runs after a successful `try`, so its import redefines the first one.

```py
try:
    from aa import mixer
except ImportError:
    pass
else:
    # error: 20 [redefined-while-unused] "Redefinition of unused `mixer` from line 2"
    from bb import mixer
mixer(123)
```

### Exception and else fallbacks

Names imported in the exception handler and `else` suite can supply alternative fallbacks.

```py
try:
    import funca
except ImportError:
    from bb import funca
    from bb import funcb
else:
    from bbb import funcb
print(funca, funcb)
```

### Finally assignments

The final assignment and the imported alternatives are accepted when their uses refer to the resulting bindings.

```py
try:
    import b
except ImportError:
    b = Ellipsis
    from bb import a
else:
    from aa import a
finally:
    a = 42
print(a, b)
```

## Functions and nested scopes

### A function replaces an import

A function definition redefines an unused import.

```py
import fu


# error: 5 [redefined-while-unused] "Redefinition of unused `fu` from line 1"
def fu():
    pass
```

### A nested function replaces a global import

A nested function can shadow an unused import from the module scope without a removable import fix.

```py
import fu


def bar():
    def baz():
        # snapshot: redefined-while-unused
        def fu():
            pass
```

```snapshot
error[F811]: Redefinition of unused `fu` from line 1
 --> src/mdtest_snippet.py:7:13
  |
7 |         def fu():
  |             ^^ `fu` redefined here
  |
 ::: src/mdtest_snippet.py:1:8
  |
1 | import fu
  |        -- previous definition of `fu` here
help: Remove definition: `fu`
```

### A nested import and function

The nested import can be removed safely; a deeper function then redefines that nested binding.

```py
import fu


def bar():
    # snapshot: redefined-while-unused
    import fu

    def baz():
        # error: 13 [redefined-while-unused] "Redefinition of unused `fu` from line 6"
        def fu():
            pass
```

```snapshot
error[F811]: Redefinition of unused `fu` from line 1
 --> src/mdtest_snippet.py:6:12
  |
6 |     import fu
  |            ^^ `fu` redefined here
  |
 ::: src/mdtest_snippet.py:1:8
  |
1 | import fu
  |        -- previous definition of `fu` here
help: Remove definition: `fu`
  |
5 |     # snapshot: redefined-while-unused
  -     import fu
6 |
  |
```

### An import used by another scope

A local assignment is accepted when the module import is used by a different scope.

```py
import unittest, transport


class GetTransportTestCase(unittest.TestCase):
    def test_get_transport(self):
        transport = "transport"
        self.assertIsNotNone(transport)


class TestTransportMethodArgs(unittest.TestCase):
    def test_send_defaults(self):
        transport.Transport()
```

### A class inherits an imported name

Using an imported name as the new class base keeps the original binding in use.

```py
from fu import bar


class bar(bar):
    pass
```

### A class attribute does not shadow a module import

A class attribute and module import belong to different scopes.

```py
import fu


class bar:
    fu = 1


print(fu)
```

## Explicit re-export

A second import can redefine a name that was explicitly re-exported by the first import.

```py
"""Test that shadowing an explicit re-export produces a warning."""

import foo as foo
import bar as foo  # snapshot: redefined-while-unused
```

```snapshot
error[F811]: Redefinition of unused `foo` from line 3
 --> src/mdtest_snippet.py:4:15
  |
3 | import foo as foo
  |               --- previous definition of `foo` here
4 | import bar as foo  # snapshot: redefined-while-unused
  |               ^^^ `foo` redefined here
help: Remove definition: `foo`
```

## Match branches

Functions defined in mutually exclusive `match` arms do not redefine one another.

```py
def redef(value):
    match value:
        case True:

            def fun(x, y):
                return x

        case False:

            def fun(x, y):
                return y

    return fun
```

## Future import

An ordinary import can reuse the name of a future feature without being reported.

```py
"""Test that shadowing a `__future__` import does not produce a warning."""

from __future__ import annotations

import annotations
```

## Version-dependent imports

Imports in mutually exclusive version and exception branches are accepted.

```py
# Regression test for branch detection from
# https://github.com/pypa/build/blob/5800521541e5e749d4429617420d1ef8cdb40b46/src/build/_importlib.py
import sys

if sys.version_info < (3, 8):
    import importlib_metadata as metadata
elif sys.version_info < (3, 9, 10) or (3, 10, 0) <= sys.version_info < (3, 10, 2):
    try:
        import importlib_metadata as metadata
    except ModuleNotFoundError:
        from importlib import metadata
else:
    from importlib import metadata

__all__ = ["metadata"]
```

## Duplicate method

A method definition can redefine an unused earlier method in the same class.

```py
class Class:
    def func(self):
        pass

    def func(self):  # snapshot: redefined-while-unused
        pass
```

```snapshot
error[F811]: Redefinition of unused `func` from line 2
 --> src/mdtest_snippet.py:5:9
  |
2 |     def func(self):
  |         ---- previous definition of `func` here
3 |         pass
4 |
5 |     def func(self):  # snapshot: redefined-while-unused
  |         ^^^^ `func` redefined here
help: Remove definition: `func`
```

## Conditional re-import

An import inside the conditional is accepted after this module-level import.

```py
import os

x = 1

if x > 0:
    import os
```

## Module and imported member

Importing a member with the same name as an unused module import redefines the module binding.

```py
"""Regression test for: https://github.com/astral-sh/ruff/issues/10384"""

import datetime
from datetime import datetime  # snapshot: redefined-while-unused

datetime(1, 2, 3)
```

```snapshot
error[F811]: Redefinition of unused `datetime` from line 3
 --> src/mdtest_snippet.py:4:22
  |
3 | import datetime
  |        -------- previous definition of `datetime` here
4 | from datetime import datetime  # snapshot: redefined-while-unused
  |                      ^^^^^^^^ `datetime` redefined here
help: Remove definition: `datetime`
```

## Assignment after a stub re-export

A class attribute does not redefine a module-level explicit re-export, but a later module assignment does.

```pyi
"""Regression test for: https://github.com/astral-sh/ruff/issues/10509"""

from foo import Bar as Bar

class Eggs:
    Bar: int  # OK

Bar = 1  # snapshot: redefined-while-unused
```

```snapshot
error[F811]: Redefinition of unused `Bar` from line 3
 --> src/mdtest_snippet.pyi:8:1
  |
3 | from foo import Bar as Bar
  |                        --- previous definition of `Bar` here
4 |
5 | class Eggs:
6 |     Bar: int  # OK
7 |
8 | Bar = 1  # snapshot: redefined-while-unused
  | ^^^ `Bar` redefined here
help: Remove definition: `Bar`
```

## Class attributes and methods

A method can redefine a name that was assigned to another method.

```py
"""Regression test for: https://github.com/astral-sh/ruff/issues/11828"""


class A:
    """A."""

    def foo(self) -> None:
        """Foo."""

    bar = foo

    def bar(self) -> None:  # snapshot: redefined-while-unused
        """Bar."""
```

```snapshot
error[F811]: Redefinition of unused `bar` from line 10
  --> src/mdtest_snippet.py:12:9
   |
10 |     bar = foo
   |     --- previous definition of `bar` here
11 |
12 |     def bar(self) -> None:  # snapshot: redefined-while-unused
   |         ^^^ `bar` redefined here
help: Remove definition: `bar`
```

Assigning to a method name redefines that method.

```py
class B:
    """B."""

    def baz(self) -> None:
        """Baz."""

    baz = 1  # snapshot: redefined-while-unused
```

```snapshot
error[F811]: Redefinition of unused `baz` from line 17
  --> src/mdtest_snippet.py:20:5
   |
17 |     def baz(self) -> None:
   |         --- previous definition of `baz` here
18 |         """Baz."""
19 |
20 |     baz = 1  # snapshot: redefined-while-unused
   |     ^^^ `baz` redefined here
help: Remove definition: `baz`
```

An assignment expression can redefine a method as well.

```py
class C:
    """C."""

    def foo(self) -> None:
        """Foo."""

    bar = (foo := 1)  # snapshot: redefined-while-unused
```

```snapshot
error[F811]: Redefinition of unused `foo` from line 24
  --> src/mdtest_snippet.py:27:12
   |
24 |     def foo(self) -> None:
   |         --- previous definition of `foo` here
25 |         """Foo."""
26 |
27 |     bar = (foo := 1)  # snapshot: redefined-while-unused
   |            ^^^ `foo` redefined here
help: Remove definition: `foo`
```

Repeated ordinary assignments are not reported in this class.

```py
class D:
    """D."""

    foo = 1
    foo = 2
    bar = (foo := 3)
    bar = (foo := 4)
```

## Conditional import fallbacks

Fallback imports after an earlier assignment are accepted in the `with` and outer `try` forms.

```py
"""Regression test for: https://github.com/astral-sh/ruff/issues/12309"""

import contextlib

foo = None
with contextlib.suppress(ImportError):
    from some_module import foo

bar = None
try:
    from some_module import bar
except ImportError:
    pass
```

An assignment followed by another import in the same `try` suite is reported.

```py
try:
    baz = None

    from some_module import baz  # snapshot: redefined-while-unused
except ImportError:
    pass
```

```snapshot
error[F811]: Redefinition of unused `baz` from line 15
  --> src/mdtest_snippet.py:17:29
   |
15 |     baz = None
   |     --- previous definition of `baz` here
16 |
17 |     from some_module import baz  # snapshot: redefined-while-unused
   |                             ^^^ `baz` redefined here
help: Remove definition: `baz`
```

## Class attribute and stub re-export

The class attribute does not redefine the explicit re-export in the module scope.

```pyi
# Regression test for https://github.com/astral-sh/ruff/issues/10874
# Explicit re-exports at module scope should not be flagged as redefined
# by class-scoped attributes with the same name.
from x import y as y

class Foo:
    y = 42  # OK — class attribute, different scope from module-level re-export
```

## Method and module definitions

A duplicate method and a module function that reuses an imported name are separate redefinitions.

```py
"""Regression test for: https://github.com/astral-sh/ruff/issues/24915"""

from foo import bar


class Foo:
    def bar(self): ...

    def bar(self): ...  # snapshot: redefined-while-unused


def bar(): ...  # snapshot: redefined-while-unused
```

```snapshot
error[F811]: Redefinition of unused `bar` from line 7
 --> src/mdtest_snippet.py:9:9
  |
7 |     def bar(self): ...
  |         --- previous definition of `bar` here
8 |
9 |     def bar(self): ...  # snapshot: redefined-while-unused
  |         ^^^ `bar` redefined here
help: Remove definition: `bar`


error[F811]: Redefinition of unused `bar` from line 3
  --> src/mdtest_snippet.py:12:5
   |
12 | def bar(): ...  # snapshot: redefined-while-unused
   |     ^^^ `bar` redefined here
   |
  ::: src/mdtest_snippet.py:3:17
   |
 3 | from foo import bar
   |                 --- previous definition of `bar` here
help: Remove definition: `bar`
```

## Custom typing module

```toml
target-version = "py315"
lint.select = ["F811"]
lint.typing-modules = ["std"]
```

Overloads imported from the configured typing module are recognized and do not redefine each other.

```py
# Regression test for https://github.com/astral-sh/ruff/issues/19632
# When @overload is imported from a custom module listed in typing-modules,
# Ruff should recognize it as typing.overload and not emit false F811
# diagnostics for each overloaded function definition.
#
# Requires: typing-modules = ["std"]
from std import overload


@overload
def func(a: str, b: int) -> int: ...


@overload
def func(a: int, b: str) -> int: ...


def func(a: int | str, b: int | str) -> int:
    return 0
```

## Annotated assignments in preview

```toml
target-version = "py315"
lint.select = ["F811"]
lint.preview = true
```

Preview mode reports repeated annotated assignments when the previous binding is unused; plain assignments and intervening uses are accepted.

```py
"""Regression test for: https://github.com/astral-sh/ruff/issues/23802"""

# F811: both annotated assignments, first unused
bar: int = 1
bar: int = 2  # snapshot: redefined-while-unused

x: str = "hello"
x: str = "world"  # snapshot: redefined-while-unused

# OK: plain reassignment (no annotation)
y = 1
y = 2

# OK: first is plain, second is annotated
z = 1
z: int = 2

# OK: first is annotated, second is plain
w: int = 1
w = 2

# OK: used between assignments
a: int = 1
print(a)
a: int = 2
```

```snapshot
error[F811]: Redefinition of unused `bar` from line 4
 --> src/mdtest_snippet.py:5:1
  |
4 | bar: int = 1
  | --- previous definition of `bar` here
5 | bar: int = 2  # snapshot: redefined-while-unused
  | ^^^ `bar` redefined here
help: Remove definition: `bar`


error[F811]: Redefinition of unused `x` from line 7
 --> src/mdtest_snippet.py:8:1
  |
7 | x: str = "hello"
  | - previous definition of `x` here
8 | x: str = "world"  # snapshot: redefined-while-unused
  | ^ `x` redefined here
help: Remove definition: `x`
```

## Stable and preview behavior

Stable mode accepts a repeated import under `TYPE_CHECKING`; preview reports the redefinition when
the runtime import is unconditional.

```py
from typing import TYPE_CHECKING
from module import Name

if TYPE_CHECKING:
    from module import Name  # error(preview): [redefined-while-unused]
```

## Runtime and type-checking imports

```toml
target-version = "py315"
lint.select = ["F811"]
lint.preview = true
```

In preview, importing an already-bound name again under `TYPE_CHECKING` is reported when the
runtime import is unconditional. Stable mode accepts the repeated import.

```py
from typing import TYPE_CHECKING
from faststream._internal.broker import BrokerUsecase

if TYPE_CHECKING:
    # See: https://github.com/astral-sh/ruff/issues/22554
    # should detect -------------------------vvvvvvvvvvvvv
    # snapshot: redefined-while-unused
    from faststream._internal.broker import BrokerUsecase
    from faststream.specification.schema import Contact, License
```

```snapshot
error[F811]: Redefinition of unused `BrokerUsecase` from line 2
 --> src/mdtest_snippet.py:8:45
  |
8 |     from faststream._internal.broker import BrokerUsecase
  |                                             ^^^^^^^^^^^^^ `BrokerUsecase` redefined here
  |
 ::: src/mdtest_snippet.py:2:41
  |
2 | from faststream._internal.broker import BrokerUsecase
  |                                         ------------- previous definition of `BrokerUsecase` here
help: Remove definition: `BrokerUsecase`
  |
7 |     # snapshot: redefined-while-unused
  -     from faststream._internal.broker import BrokerUsecase
8 |     from faststream.specification.schema import Contact, License
  |
```

## Accepted import orders

A conditional runtime import is accepted. Imports in separate scopes and type-checking imports
that precede their runtime imports are also accepted in both modes.

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    # See: https://github.com/astral-sh/ruff/pull/22560#discussion_r2866237036
    # should not detect
    import pyarrow_hotfix


def foo():
    import pyarrow_hotfix


# Should NOT detect: the runtime import is itself conditional, so the
# TYPE_CHECKING import is not redundant (e.g., needed for type checkers
# when the condition is False).
HAS_THING = True

if HAS_THING:
    from foo import Bar

if TYPE_CHECKING:
    from foo import Bar

if TYPE_CHECKING:
    from langchain_huggingface.llms.huggingface_endpoint import HuggingFaceEndpoint
    from langchain_huggingface.llms.huggingface_pipeline import HuggingFacePipeline

from langchain_huggingface.llms.huggingface_endpoint import HuggingFaceEndpoint
from langchain_huggingface.llms.huggingface_pipeline import HuggingFacePipeline
```

## Duplicate aliases within a multiline import

A repeated alias within the same import is reported and removed without changing the alias used
by the annotation.

<!-- fmt:off -->

```py
"""Regression test for: https://github.com/astral-sh/ruff/issues/15583"""

from typing import (
    List,
    # snapshot: redefined-while-unused
    List,
)


def foo() -> List[int]: ...

```

```snapshot
error[F811]: Redefinition of unused `List` from line 4
 --> src/mdtest_snippet.py:6:5
  |
4 |     List,
  |     ---- previous definition of `List` here
5 |     # snapshot: redefined-while-unused
6 |     List,
  |     ^^^^ `List` redefined here
help: Remove definition: `List`
  |
4 |     List,
  -     # snapshot: redefined-while-unused
  -     List,
5 | )
  |
```

<!-- fmt:on -->

## Suppression positions in repeated imports

A directive can suppress a whole import or a single alias. A directive on `List` leaves the
redefinition of `Sequence` visible; the fix removes that import block.

<!-- fmt:off -->

```py
"""Test: noqa directives."""

from typing_extensions import List, Sequence

# This should ignore both errors.
from typing import (  # noqa: F811
    List,
    Sequence,
)

# This should ignore both errors.
from typing import (  # noqa
    List,
    Sequence,
)

# This should ignore both errors.
from typing import (
    List,  # noqa: F811
    Sequence,  # noqa: F811
)

# This should ignore both errors.
from typing import (
    List,  # noqa
    Sequence,  # noqa
)

# This should ignore the first error.
from typing import (
    List,  # noqa: F811
    Sequence,  # snapshot: redefined-while-unused
)

# This should ignore both errors.
from typing import (  # noqa
    List,
    Sequence,
)

# This should ignore both errors.
from typing import List, Sequence  # noqa: F811

# This should ignore both errors.
from typing import List, Sequence  # noqa


def f():
    # This should ignore both errors.
    from typing import (  # noqa: F811
        List,
        Sequence,
    )

```

```snapshot
error[F811]: Redefinition of unused `Sequence` from line 26
  --> src/mdtest_snippet.py:32:5
   |
32 |     Sequence,  # snapshot: redefined-while-unused
   |     ^^^^^^^^ `Sequence` redefined here
   |
  ::: src/mdtest_snippet.py:26:5
   |
26 |     Sequence,  # noqa
   |     -------- previous definition of `Sequence` here
help: Remove definition: `Sequence`
   |
29 | # This should ignore the first error.
   - from typing import (
   -     List,  # noqa: F811
   -     Sequence,  # snapshot: redefined-while-unused
   - )
30 |
   |
```

<!-- fmt:on -->
