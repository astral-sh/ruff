# Subscript assignment diagnostics

## Invalid value type

### For a `list`

```py
numbers: list[int] = []
numbers[0] = "three"  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Invalid subscript assignment with key of type `Literal[0]` and value of type `Literal["three"]` on object of type `list[int]`
 --> src/mdtest_snippet.py:2:1
  |
2 | numbers[0] = "three"  # snapshot: invalid-assignment
  | ^^^^^^^^^^^^^^^^^^^^
```

### For a `dict`

```py
config: dict[str, int] = {}
config["retries"] = "three"  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Invalid subscript assignment with key of type `Literal["retries"]` and value of type `Literal["three"]` on object of type `dict[str, int]`
 --> src/mdtest_snippet.py:2:1
  |
2 | config["retries"] = "three"  # snapshot: invalid-assignment
  | ^^^^^^^^^^^^^^^^^^^^-------
  |                     |
  |                     Expected value of type `int`, got `Literal["three"]`
```

## Annotated subscript targets

Annotations on subscript targets are ignored, and the assignment is checked against the collection's
element type.

```py
numbers: list[int] = []
# snapshot: invalid-type-form
# snapshot: invalid-assignment
numbers[0]: str = "three"
```

```snapshot
error[invalid-assignment]: Invalid subscript assignment with key of type `Literal[0]` and value of type `Literal["three"]` on object of type `list[int]`
 --> src/mdtest_snippet.py:4:1
  |
4 | numbers[0]: str = "three"
  | ^^^^^^^^^^^^^^^^^^^^^^^^^


error[invalid-type-form]: Type annotations are not allowed on subscripted expressions
 --> src/mdtest_snippet.py:4:13
  |
4 | numbers[0]: str = "three"
  |             ^^^
```

## Invalid key type

### For a `list`

```py
numbers: list[int] = []
numbers["zero"] = 3  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Invalid subscript assignment with key of type `Literal["zero"]` and value of type `Literal[3]` on object of type `list[int]`
 --> src/mdtest_snippet.py:2:1
  |
2 | numbers["zero"] = 3  # snapshot: invalid-assignment
  | ^^^^^^^^^^^^^^^^^^^
```

### For a `dict`

```py
config: dict[str, int] = {}
config[0] = 3  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Invalid subscript assignment with key of type `Literal[0]` and value of type `Literal[3]` on object of type `dict[str, int]`
 --> src/mdtest_snippet.py:2:1
  |
2 | config[0] = 3  # snapshot: invalid-assignment
  | ^^^^^^^-^^^^^
  |        |
  |        Expected key of type `str`, got `Literal[0]`
```

## Invalid value type for `TypedDict`

```py
from typing import TypedDict

class Config(TypedDict):
    retries: int

def _(config: Config) -> None:
    config["retries"] = "three"  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Invalid assignment to key "retries" with declared type `int` on TypedDict `Config`
 --> src/mdtest_snippet.py:7:25
  |
7 |     config["retries"] = "three"  # snapshot: invalid-assignment
  |     ------ ---------    ^^^^^^^ value of type `Literal["three"]`
  |     |      |
  |     |      key has declared type `int`
  |     TypedDict `Config`
info: Item declaration
 --> src/mdtest_snippet.py:4:5
  |
4 |     retries: int
  |     ------------ Item declared here
```

## Invalid key type for `TypedDict`

```py
from typing import TypedDict

class Config(TypedDict):
    retries: int

def _(config: Config) -> None:
    config[0] = 3  # snapshot: invalid-typed-dict-key
```

```snapshot
error[invalid-typed-dict-key]: TypedDict `Config` can only be subscripted with a string literal key, got key of type `Literal[0]`.
 --> src/mdtest_snippet.py:7:12
  |
7 |     config[0] = 3  # snapshot: invalid-typed-dict-key
  |            ^
```

## Misspelled key for `TypedDict`

```py
from typing import TypedDict

class Config(TypedDict):
    retries: int

def _(config: Config) -> None:
    config["Retries"] = 30.0  # snapshot: invalid-typed-dict-key
```

```snapshot
error[invalid-typed-dict-key]: Unknown key "Retries" for TypedDict `Config`
 --> src/mdtest_snippet.py:7:12
  |
7 |     config["Retries"] = 30.0  # snapshot: invalid-typed-dict-key
  |     ------ ^^^^^^^^^ Did you mean "retries"?
  |     |
  |     TypedDict `Config`
help: Replace with "retries"
  |
6 | def _(config: Config) -> None:
  -     config["Retries"] = 30.0  # snapshot: invalid-typed-dict-key
7 +     config["retries"] = 30.0  # snapshot: invalid-typed-dict-key
  |
note: This is an unsafe fix and may change runtime behavior
```

## No `__setitem__` method

```py
class ReadOnlyDict:
    def __getitem__(self, key: str) -> int:
        return 42

config = ReadOnlyDict()
config["retries"] = 3  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Cannot assign to a subscript on an object of type `ReadOnlyDict`
 --> src/mdtest_snippet.py:6:1
  |
6 | config["retries"] = 3  # snapshot: invalid-assignment
  | ^^^^^^^^^^^^^^^^^
help: Consider adding a `__setitem__` method to `ReadOnlyDict`.
```

## Possibly missing `__setitem__` method

```py
def _(config: dict[str, int] | None) -> None:
    config["retries"] = 3  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Cannot assign to a subscript on an object of type `None`
 --> src/mdtest_snippet.py:2:5
  |
2 |     config["retries"] = 3  # snapshot: invalid-assignment
  |     ^^^^^^^^^^^^^^^^^
info: The full type of the subscripted object is `dict[str, int] | None`
info: `None` does not have a `__setitem__` method.
```

## Unknown key for one element of a union

```py
from typing import TypedDict

class Person(TypedDict):
    name: str
    phone_number: str

class Animal(TypedDict):
    name: str
    legs: int

def _(being: Person | Animal) -> None:
    being["legs"] = 4  # snapshot: invalid-typed-dict-key
```

```snapshot
error[invalid-typed-dict-key]: Unknown key "legs" for TypedDict `Person`
  --> src/mdtest_snippet.py:12:11
   |
12 |     being["legs"] = 4  # snapshot: invalid-typed-dict-key
   |     ----- ^^^^^^ Unknown key "legs"
   |     |
   |     TypedDict `Person` in union type `Person | Animal`
```

## Unknown key for all elements of a union

```py
from typing import TypedDict

class Person(TypedDict):
    name: str
    phone_number: str

class Animal(TypedDict):
    name: str
    legs: int

def _(being: Person | Animal) -> None:
    # snapshot: invalid-typed-dict-key
    # snapshot: invalid-typed-dict-key
    being["nane"] = "unknown"
```

```snapshot
error[invalid-typed-dict-key]: Unknown key "nane" for TypedDict `Animal`
  --> src/mdtest_snippet.py:14:11
   |
14 |     being["nane"] = "unknown"
   |     ----- ^^^^^^ Unknown key "nane"
   |     |
   |     TypedDict `Animal` in union type `Person | Animal`


error[invalid-typed-dict-key]: Unknown key "nane" for TypedDict `Person`
  --> src/mdtest_snippet.py:14:11
   |
14 |     being["nane"] = "unknown"
   |     ----- ^^^^^^ Unknown key "nane"
   |     |
   |     TypedDict `Person` in union type `Person | Animal`
```

## Wrong value type for one element of a union

```py
def _(config: dict[str, int] | dict[str, str]) -> None:
    config["retries"] = 3  # snapshot: invalid-assignment
```

```snapshot
error[invalid-assignment]: Invalid subscript assignment with key of type `Literal["retries"]` and value of type `Literal[3]` on object of type `dict[str, str]`
 --> src/mdtest_snippet.py:2:5
  |
2 |     config["retries"] = 3  # snapshot: invalid-assignment
  |     ^^^^^^^^^^^^^^^^^^^^-
  |                         |
  |                         Expected value of type `str`, got `Literal[3]`
info: The full type of the subscripted object is `dict[str, int] | dict[str, str]`
```

## Wrong value type for all elements of a union

```py
def _(config: dict[str, int] | dict[str, str]) -> None:
    # snapshot: invalid-assignment
    # snapshot: invalid-assignment
    config["retries"] = 3.0
```

```snapshot
error[invalid-assignment]: Invalid subscript assignment with key of type `Literal["retries"]` and value of type `float*` on object of type `dict[str, int]`
 --> src/mdtest_snippet.py:4:5
  |
4 |     config["retries"] = 3.0
  |     ^^^^^^^^^^^^^^^^^^^^---
  |                         |
  |                         Expected value of type `int`, got `float*`
info: The full type of the subscripted object is `dict[str, int] | dict[str, str]`


error[invalid-assignment]: Invalid subscript assignment with key of type `Literal["retries"]` and value of type `float*` on object of type `dict[str, str]`
 --> src/mdtest_snippet.py:4:5
  |
4 |     config["retries"] = 3.0
  |     ^^^^^^^^^^^^^^^^^^^^---
  |                         |
  |                         Expected value of type `str`, got `float*`
info: The full type of the subscripted object is `dict[str, int] | dict[str, str]`
```
