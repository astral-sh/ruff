## What it does

Checks for `@final` classes that leave abstract methods or required protocol attributes
unimplemented.

## Why is this bad?

A class decorated with `@final` cannot rely on a subclass to implement its abstract members. For
example, if a final class explicitly inherits from a protocol that declares `name: str` without a
default, the class must provide `name`, such as by assigning `self.name` in `__init__`.

ty checks methods marked with `@abstractmethod` even on classes that lack the runtime enforcement
provided by `ABCMeta`. It also checks implicitly abstract protocol members. Protocol classes
themselves are exempt from this rule because other classes can implement a protocol without
inheriting from it.

## Example

```python
from abc import ABC, abstractmethod
from typing import final


class Base(ABC):
    @abstractmethod
    def method(self) -> int: ...


@final
# `Derived` does not implement `method`
class Derived(Base):  # error
    pass
```
