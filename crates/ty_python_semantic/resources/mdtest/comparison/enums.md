# Comparison: Enums

## Member comparisons

```py
from enum import Enum

class Answer(Enum):
    NO = 0
    YES = 1

reveal_type(Answer.NO == Answer.NO)  # revealed: Literal[True]
reveal_type(Answer.NO == Answer.YES)  # revealed: Literal[False]

reveal_type(Answer.NO != Answer.NO)  # revealed: Literal[False]
reveal_type(Answer.NO != Answer.YES)  # revealed: Literal[True]

reveal_type(Answer.NO is Answer.NO)  # revealed: Literal[True]
reveal_type(Answer.NO is Answer.YES)  # revealed: Literal[False]

reveal_type(Answer.NO is not Answer.NO)  # revealed: Literal[False]
reveal_type(Answer.NO is not Answer.YES)  # revealed: Literal[True]
```

Members that alias each other through `int`/`bool` equality or shared singleton values such as
`None` compare identical:

```py
from enum import Enum

class State(Enum):
    ACTIVE = 1
    YES = True
    UNKNOWN = None
    MISSING = None
    ALSO_MISSING = UNKNOWN

reveal_type(State.YES is State.ACTIVE)  # revealed: Literal[True]
reveal_type(State.YES == State.ACTIVE)  # revealed: Literal[True]
reveal_type(State.MISSING is State.UNKNOWN)  # revealed: Literal[True]
reveal_type(State.MISSING == State.UNKNOWN)  # revealed: Literal[True]
reveal_type(State.ALSO_MISSING is State.UNKNOWN)  # revealed: Literal[True]
reveal_type(State.YES is State.UNKNOWN)  # revealed: Literal[False]
reveal_type(State.YES == State.UNKNOWN)  # revealed: Literal[False]
```

Equality result inference uses the same runtime semantics as equality narrowing. This allows us to
recognize when two enum domains cannot contain equal values, even if neither operand is a singleton:

```py
from enum import Enum
from typing import Literal

class Choice(str, Enum):
    FIRST = "first"
    SECOND = "second"
    THIRD = "third"
    FOURTH = "fourth"

def compare(
    left: Literal[Choice.FIRST, Choice.SECOND],
    right: Literal[Choice.THIRD, Choice.FOURTH],
):
    reveal_type(left == right)  # revealed: Literal[False]
    reveal_type(left != right)  # revealed: Literal[True]
```

Scalar enum members from different classes compare according to their underlying values:

```py
from enum import Enum

class X(str, Enum):
    A = "a"
    B = "b"

class Y(str, Enum):
    A = "a"
    B = "b"

reveal_type(X.A == Y.A)  # revealed: Literal[True]
reveal_type(X.A != Y.A)  # revealed: Literal[False]
reveal_type(X.A == Y.B)  # revealed: Literal[False]
```

When equality semantics are custom, result inference falls back to the corresponding dunder method:

```py
from enum import Enum

class EqResult: ...
class NeResult: ...

class CustomEquality(Enum):
    MEMBER = 1

    def __eq__(self, other: object) -> EqResult:  # error: [incompatible-method-override]
        return EqResult()

    def __ne__(self, other: object) -> NeResult:  # error: [incompatible-method-override]
        return NeResult()

reveal_type(CustomEquality.MEMBER == CustomEquality.MEMBER)  # revealed: EqResult
reveal_type(CustomEquality.MEMBER != CustomEquality.MEMBER)  # revealed: NeResult
```

## Comparing members after excluding an alias

```py
from enum import IntEnum

class Command(IntEnum):
    START = 1
    BEGIN = START
    STOP = 2
    PAUSE = 3

    def __ne__(self, other: object, /) -> str:  # error: [incompatible-method-override]
        return self.name

def compare(command: Command):
    if command is Command.BEGIN:
        return
    reveal_type(command == Command.START)  # revealed: Literal[False]
    reveal_type(Command.STOP == command)  # revealed: bool
    reveal_type(command != Command.BEGIN)  # revealed: str
```

## Comparing a computed enum value with an excluded member

After an identity guard, ty may still need to call the inherited comparison methods because the
remaining member's integer value is unknown. These stubs omit the return annotations on those
methods.

```toml
[environment]
typeshed = "/typeshed"
```

`/typeshed/stdlib/builtins.pyi`:

```pyi
class object: ...

class int:
    def __eq__(self, other: object, /): ...
    def __ne__(self, other: object, /): ...

class bool(int): ...
```

`/typeshed/stdlib/enum.pyi`:

```pyi
class Enum: ...
```

`/typeshed/stdlib/typing_extensions.pyi`:

```pyi
def reveal_type(obj, /): ...
```

```py
from enum import Enum

def read_value() -> int:
    return 2

class Code(int, Enum):
    FIRST = 1
    SECOND = read_value()

def compare(code: Code):
    if code is Code.FIRST:
        return
    reveal_type(code == Code.FIRST)  # revealed: Unknown
    reveal_type(Code.FIRST != code)  # revealed: Unknown
```
