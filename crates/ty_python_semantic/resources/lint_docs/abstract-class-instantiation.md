## What it does

Checks for direct instantiation of protocol classes and classes with unimplemented abstract methods
or missing protocol attributes.

## Why is this bad?

Abstract methods describe behavior that a subclass must implement before it can be instantiated.
Classes using `ABCMeta` enforce this at runtime for methods marked with `@abstractmethod`. ty also
checks classes without `ABCMeta` and rejects direct instantiation of protocols.

A concrete subclass of a protocol must also provide any attributes the protocol declares without a
default. Otherwise, reading those attributes can raise `AttributeError`.

## Examples

```python
from abc import ABC, abstractmethod


class Abstract(ABC):
    @abstractmethod
    def method(self) -> int: ...


# `method` has not been implemented.
Abstract()  # error


class Concrete(Abstract):
    def method(self) -> int:
        return 42


Concrete()  # OK
```

```python
from typing import Protocol


class HasName(Protocol):
    name: str


HasName()  # error


class Incomplete(HasName):
    pass


Incomplete()  # error


class Person(HasName):
    def __init__(self, name: str) -> None:
        self.name = name


Person("Alice")  # OK
```
