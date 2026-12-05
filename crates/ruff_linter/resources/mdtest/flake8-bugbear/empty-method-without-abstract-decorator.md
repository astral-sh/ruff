# `empty-method-without-abstract-decorator` (`B027`)

```toml
target-version = "py315"
lint.select = ["B027"]
```

## Empty abstract methods

Ruff reports empty methods in abstract base classes unless they have an abstract decorator. Ellipses,
`pass`, and docstrings do not make the method concrete. Ruff highlights the entire empty method.

```py
import abc
from abc import ABC
from abc import (
    abstractmethod,
    abstractproperty,
    abstractclassmethod,
    abstractstaticmethod,
)
from abc import abstractmethod as notabstract
from abc import abstractproperty as notabstract_property
```

<!-- fmt:off -->

```py
class AbstractClass(ABC):
    def empty_1(self):  # snapshot: empty-method-without-abstract-decorator
        ...

    def empty_2(self):  # error: 5 [empty-method-without-abstract-decorator] "`AbstractClass.empty_2` is an empty method in an abstract base class, but has no abstract decorator"
        pass

    def empty_3(self):  # error: 5 [empty-method-without-abstract-decorator] "`AbstractClass.empty_3` is an empty method in an abstract base class, but has no abstract decorator"
        """docstring"""
        ...

    def empty_4(self):  # snapshot: empty-method-without-abstract-decorator
        """multiple ellipsis/pass"""
        ...
        pass
        ...
        pass
```

```snapshot
error[B027]: `AbstractClass.empty_1` is an empty method in an abstract base class, but has no abstract decorator
  --> src/mdtest_snippet.py:12:5
   |
12 | /     def empty_1(self):  # snapshot: empty-method-without-abstract-decorator
13 | |         ...
   | |___________^


error[B027]: `AbstractClass.empty_4` is an empty method in an abstract base class, but has no abstract decorator
  --> src/mdtest_snippet.py:22:5
   |
22 | /     def empty_4(self):  # snapshot: empty-method-without-abstract-decorator
23 | |         """multiple ellipsis/pass"""
24 | |         ...
25 | |         pass
26 | |         ...
27 | |         pass
   | |____________^
```

<!-- fmt:on -->

Abstract decorators, including imported aliases and the property, classmethod, and staticmethod
variants, make empty methods valid. Nonempty methods need no abstract decorator.

```py
class AbstractClass(ABC):
    @notabstract
    def abstract_0(self): ...

    @abstractmethod
    def abstract_1(self): ...

    @abstractmethod
    def abstract_2(self):
        pass

    @abc.abstractmethod
    def abstract_3(self): ...

    @abc.abstractproperty
    def abstract_4(self): ...

    @abstractproperty
    def abstract_5(self): ...

    @notabstract_property
    def abstract_6(self): ...

    @abstractclassmethod
    def abstract_7(self):
        pass

    @abc.abstractclassmethod
    def abstract_8(self): ...

    @abstractstaticmethod
    def abstract_9(self):
        pass

    @abc.abstractstaticmethod
    def abstract_10(self): ...

    def body_1(self):
        print("foo")
        ...

    def body_2(self):
        self.body_1()
```

An empty method in a non-abstract class is accepted.

```py
class NonAbstractClass:
    def empty_1(self):  # safe
        ...

    def empty_2(self):  # safe
        pass
```

## Overloads and dataclasses

Overload declarations are accepted regardless of the spelling of `typing.overload`.

```py
import typing
import typing as t
import typing as anything
from typing import Union, overload
```

```py
from abc import ABC, abstractmethod
```

```py
class AbstractClass(ABC):
    @overload
    def empty_1(self, foo: str): ...

    @typing.overload
    def empty_1(self, foo: int): ...

    @t.overload
    def empty_1(self, foo: list): ...

    @anything.overload
    def empty_1(self, foo: float): ...

    @abstractmethod
    def empty_1(self, foo: Union[str, int, list, float]): ...
```

An empty abstract dataclass is accepted.

```py
from dataclasses import dataclass


@dataclass
class Foo(ABC):  # noqa: B024
    ...
```
