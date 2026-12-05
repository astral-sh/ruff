# Name resolution in annotations (`F821`)

```toml
target-version = "py315"
lint.select = ["F"]
```

## Variable and signature annotations

A bare annotation does not assign a runtime value. Annotation expressions resolve imported names and
forward references, while unknown names are reported.

### Read after a bare local annotation

```py
def f():
    name: str
    # snapshot: undefined-name
    print(name)
```

```snapshot
error[F821]: Undefined name `name`
 --> src/mdtest_snippet.py:4:11
  |
4 |     print(name)
  |           ^^^^
```

### Module annotation

```py
# snapshot: undefined-name
foo: not_a_real_type
```

```snapshot
error[F821]: Undefined name `not_a_real_type`
 --> src/mdtest_snippet.py:2:6
  |
2 | foo: not_a_real_type
  |      ^^^^^^^^^^^^^^^
```

### Module annotated assignment

```py
# error: 6 [undefined-name] "Undefined name `not_a_real_type`"
foo: not_a_real_type = None
```

### Class annotation

```py
class C:
    # error: 10 [undefined-name] "Undefined name `not_a_real_type`"
    foo: not_a_real_type
```

### Class annotated assignment

```py
class C:
    # error: 10 [undefined-name] "Undefined name `not_a_real_type`"
    foo: not_a_real_type = None
```

### Nested class annotation

```py
def f():
    class C:
        # error: 14 [undefined-name] "Undefined name `not_a_real_type`"
        foo: not_a_real_type
```

### Nested class annotated assignment

```py
def f():
    class C:
        # error: 14 [undefined-name] "Undefined name `not_a_real_type`"
        foo: not_a_real_type = None
```

### Imported variable type

```py
from foo import Bar

bar: Bar
```

### Quoted imported variable type

```py
from foo import Bar

bar: "Bar"
```

### Qualified variable type

```py
import foo

bar: foo.Bar
```

### Quoted qualified variable type

```py
import foo

bar: "foo.Bar"
```

### Imported parameter type

```py
from foo import Bar


def f(bar: Bar):
    pass
```

### Quoted parameter type

```py
from foo import Bar


def f(bar: "Bar"):
    pass
```

### Imported return type

```py
from foo import Bar


def f(bar) -> Bar:
    return bar
```

### Quoted return type

```py
from foo import Bar


def f(bar) -> "Bar":
    return bar
```

### Undefined quoted type

```py
# snapshot: undefined-name
bar: "Bar"
```

```snapshot
error[F821]: Undefined name `Bar`
 --> src/mdtest_snippet.py:2:7
  |
2 | bar: "Bar"
  |       ^^^
```

### Undefined quoted module

```py
# snapshot: undefined-name
bar: "foo.Bar"
```

```snapshot
error[F821]: Undefined name `foo`
 --> src/mdtest_snippet.py:2:7
  |
2 | bar: "foo.Bar"
  |       ^^^
```

### Forward class in a signature

```py
def f(a: A) -> A:
    pass


class A:
    pass
```

### Quoted forward class in a signature

```py
def f(a: "A") -> "A":
    return a


class A:
    pass
```

### Forward class in a module annotation

```py
a: A


class A:
    pass
```

### Quoted forward class in a module annotation

```py
a: "A"


class A:
    pass
```

### Bare annotated parameter type

```py
T: object


# error: 10 [undefined-name] "Undefined name `T`"
def f(t: T):
    pass
```

### Quoted bare annotated parameter type

```py
T: object


# error: 11 [undefined-name] "Undefined name `T`"
def g(t: "T"):
    pass
```

### Assigned parameter type

```py
T = object


def f(t: T):
    pass
```

### Quoted assigned parameter type

```py
T = object


def g(t: "T"):
    pass
```

### Self-reference in an annotated assignment

```py
# error: 10 [undefined-name] "Undefined name `x`"
x: int = x
```

### Read after a module annotation

```py
name: str
# error: 7 [undefined-name] "Undefined name `name`"
print(name)
```

### Class binding in a return annotation

```py
from typing import TypeVar


class Test:
    Y = TypeVar("Y")

    def t(self, x: Y) -> Y:
        return x
```

### Function-local binding in its return annotation

```py
class Test:
    # error: 20 [undefined-name] "Undefined name `Y`"
    def t(self) -> Y:
        Y = 2
        return Y
```

### Positional-only parameter annotation

```py
from x import C


def f(c: C, /): ...
```

## Postponed annotations and guards

Postponed annotations can refer to later definitions, but still report names with no binding.
Imports under recognized typing guards remain available to annotations.

### Forward classes

```py
from __future__ import annotations


def f(a: A) -> A:
    pass


class A:
    b: B


class B:
    pass
```

### Undefined class annotation

```py
from __future__ import annotations


def f(a: A) -> A:
    pass


class A:
    # error: 8 [undefined-name] "Undefined name `Undefined`"
    b: Undefined


class B:
    pass
```

### Bare annotated name in signatures

```py
from __future__ import annotations

T: object


# error: 10 [undefined-name] "Undefined name `T`"
def f(t: T):
    pass


# snapshot: undefined-name
def g(t: "T"):
    pass
```

```snapshot
error[F821]: Undefined name `T`
  --> src/mdtest_snippet.py:12:11
   |
12 | def g(t: "T"):
   |           ^
```

### Assigned name in signatures

```py
from __future__ import annotations

T = object


def f(t: T):
    pass


def g(t: "T"):
    pass
```

### TYPE_CHECKING guard

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from t import T


def f() -> T:
    pass
```

### False guard

```py
if False:
    from t import T


def f() -> T:
    pass
```

### Named false guard

```py
MYPY = False

if MYPY:
    from t import T


def f() -> T:
    pass
```

### Protocol defined across guard branches

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from typing import Protocol
else:
    Protocol = object


class C(Protocol):
    def f() -> int:
        pass
```

### Exports and a type-only annotation

```py
from typing import TYPE_CHECKING, List

from y import z

if not TYPE_CHECKING:
    __all__ = ("z",)
else:
    __all__: List[str]
```

## Quoted and nested annotations

Quoted type expressions are resolved as annotations, including when nested inside other type
arguments.

### Partially quoted annotation

```py
from queue import Queue
from typing import Optional


def f() -> Optional["Queue[str]"]:
    return None
```

### Partially quoted postponed annotation

```py
from __future__ import annotations

from queue import Queue
from typing import Optional


def f() -> Optional["Queue[str]"]:
    return None
```

### Forward references inside a nested class

```py
from typing import Optional


def f():
    class C:
        a: "D"
        b: Optional["D"]
        c: "Optional[D]"

    class D:
        pass
```

### Quoted type in an assignment

```py
from queue import Queue
from typing import Optional

MaybeQueue = Optional["Queue[str]"]
```

### Quoted type in a nested assignment

```py
from queue import Queue
from typing import Callable

Func = Callable[["Queue[str]"], None]
```
