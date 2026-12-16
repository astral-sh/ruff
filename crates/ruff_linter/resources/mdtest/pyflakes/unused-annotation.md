# `unused-annotation` (`F842`)

```toml
target-version = "py315"
lint.select = ["F"]
```

## Local and class annotations

```toml
target-version = "py315"
lint.select = ["F842"]
```

An annotation without a value in a function is reported when its local name is never used.

```py
def f():
    name: str  # snapshot: unused-annotation
    age: int  # error: [unused-annotation] "Local variable `age` is annotated but never used"
```

```snapshot
error[F842]: Local variable `name` is annotated but never used
 --> src/mdtest_snippet.py:2:5
  |
2 |     name: str  # snapshot: unused-annotation
  |     ^^^^
```

Class annotations are accepted, with or without a value.

```py
class A:
    name: str
    age: int


class B:
    name: str = "Bob"
    age: int = 18
```

## Module annotations

Annotations at module scope are accepted.

```py
name: str
age: int
```

## Initialized module annotations

Module annotations with values are accepted as well.

```py
name: str = "Bob"
age: int = 18
```

## Class annotations

The full Pyflakes selection permits annotations in a class body.

```py
class C:
    name: str
    age: int
```

## Initialized class annotations

Initializing those class attributes does not produce a diagnostic.

```py
class C:
    name: str = "Bob"
    age: int = 18
```

## Unused function annotations

Each unused local annotation is reported.

```py
def f():
    name: str  # error: [unused-annotation] "Local variable `name` is annotated but never used"
    age: int  # error: [unused-annotation] "Local variable `age` is annotated but never used"
```

## Imported annotation type

Using an imported type in an annotation does not count as using the annotated local variable.

```py
from typing import Any


def f():
    a: Any  # error: [unused-annotation] "Local variable `a` is annotated but never used"
```

## Module and class scopes together

Neither the module annotation nor the class annotation is an unused local.

```py
x: int


class Cls:
    y: int
```

## Single unused local

A single local annotation is reported in the same way.

```py
def f():
    x: int  # error: [unused-annotation] "Local variable `x` is annotated but never used"
```
