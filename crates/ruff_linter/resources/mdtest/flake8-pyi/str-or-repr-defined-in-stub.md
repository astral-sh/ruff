# `str-or-repr-defined-in-stub` (`PYI029`)

```toml
target-version = "py315"
lint.select = ["PYI029"]
```

## Redundant methods

A stub normally omits `__str__` and `__repr__` methods with the default signature. Removing the only
method leaves a `pass`; when other class members remain, Ruff deletes the method instead. Top-level
functions with those names are accepted.

```pyi
import builtins
from abc import abstractmethod

def __repr__(self) -> str: ...
def __str__(self) -> builtins.str: ...
def __repr__(self, /, foo) -> str: ...
def __repr__(self, *, foo) -> str: ...
```

```pyi
class ShouldRemoveSingle:
    # snapshot: str-or-repr-defined-in-stub
    def __str__(self) -> builtins.str: ...  # Error: PYI029
```

```snapshot
error[PYI029]: Defining `__str__` in a stub is almost always redundant
  --> src/mdtest_snippet.pyi:10:9
   |
10 |     def __str__(self) -> builtins.str: ...  # Error: PYI029
   |         ^^^^^^^
help: Remove definition of `__str__`
   |
9  |     # snapshot: str-or-repr-defined-in-stub
   -     def __str__(self) -> builtins.str: ...  # Error: PYI029
10 +     pass  # Error: PYI029
11 | class ShouldRemove:
   |
```

```pyi
class ShouldRemove:
    # snapshot: str-or-repr-defined-in-stub
    def __repr__(self) -> str: ...  # Error: PYI029
    # snapshot: str-or-repr-defined-in-stub
    def __str__(self) -> builtins.str: ...  # Error: PYI029
```

```snapshot
error[PYI029]: Defining `__repr__` in a stub is almost always redundant
  --> src/mdtest_snippet.pyi:13:9
   |
13 |     def __repr__(self) -> str: ...  # Error: PYI029
   |         ^^^^^^^^
help: Remove definition of `__repr__`
   |
12 |     # snapshot: str-or-repr-defined-in-stub
   -     def __repr__(self) -> str: ...  # Error: PYI029
13 |     # snapshot: str-or-repr-defined-in-stub
   |

error[PYI029]: Defining `__str__` in a stub is almost always redundant
  --> src/mdtest_snippet.pyi:15:9
   |
15 |     def __str__(self) -> builtins.str: ...  # Error: PYI029
   |         ^^^^^^^
help: Remove definition of `__str__`
   |
14 |     # snapshot: str-or-repr-defined-in-stub
   -     def __str__(self) -> builtins.str: ...  # Error: PYI029
15 | class NoReturnSpecified:
   |
```

Absent return annotations, nonmatching signatures, and abstract methods are accepted.

```pyi
class NoReturnSpecified:
    def __str__(self): ...
    def __repr__(self): ...

class NonMatchingArgs:
    def __str__(self, *, extra) -> builtins.str: ...
    def __repr__(self, /, extra) -> str: ...

class MatchingArgsButAbstract:
    @abstractmethod
    def __str__(self) -> builtins.str: ...
    @abstractmethod
    def __repr__(self) -> str: ...
```

## Implementing abstract methods

Removing the implementation of an abstract method would leave the subclass abstract.
Once a base class provides a concrete implementation, a further override is redundant.

```pyi
from abc import abstractmethod
from typing import override

class Base:
    @abstractmethod
    def __str__(self) -> str: ...

class Child(Base):
    @override
    def __str__(self) -> str: ...
    def __repr__(self) -> str: ...  # error: [str-or-repr-defined-in-stub]

class Grandchild(Child):
    @override
    def __str__(self) -> str: ...  # error: [str-or-repr-defined-in-stub]

class GenericBase[T]:
    @abstractmethod
    def __repr__(self) -> str: ...

class Concrete(GenericBase[int]):
    def __repr__(self) -> str: ...
```

## Nested classes

A nested class can inherit from a sibling defined in the enclosing class.

```pyi
from abc import abstractmethod

class Outer:
    class Base:
        @abstractmethod
        def __str__(self) -> str: ...

    class Child(Base):
        def __str__(self) -> str: ...
```
