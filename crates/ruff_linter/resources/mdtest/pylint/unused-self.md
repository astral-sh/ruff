# `unused-self` (`PLR6301`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLR6301"]
```

## Instance receiver use

An instance method that does not use its receiver is reported.

```py
import abc

from typing_extensions import override


class Person:
    # snapshot: unused-self
    def developer_greeting(self, name):  # [no-self-use]
        print(f"Greetings {name}!")

    # error: 9 [unused-self] "`greeting_1`"
    def greeting_1(self):  # [no-self-use]
        print("Hello!")

    # error: 9 [unused-self] "`greeting_2`"
    def greeting_2(self):  # [no-self-use]
        print("Hi!")
```

```snapshot
error[PLR6301]: Method `developer_greeting` could be a function, class method, or static method
 --> src/mdtest_snippet.py:8:9
  |
8 |     def developer_greeting(self, name):  # [no-self-use]
  |         ^^^^^^^^^^^^^^^^^^
help: Consider adding `@typing.override` if this method overrides a method from a superclass
```

Module functions, receiver uses, special methods, properties, overrides, and `super()` calls are accepted.

```py
def developer_greeting():
    print("Greetings developer!")


class Person:
    name = "Paris"

    def __init__(self):
        pass

    def __cmp__(self, other):
        print(24)

    def __repr__(self):
        return "Person"

    def func(self): ...

    def greeting_1(self):
        print(f"Hello from {self.name} !")

    @staticmethod
    def greeting_2():
        print("Hi!")


class Base(abc.ABC):
    """abstract class"""

    @abstractmethod
    def abstract_method(self):
        """abstract method could not be a function"""
        raise NotImplementedError


class Sub(Base):
    @override
    def abstract_method(self):
        print("concrete method")


class Prop:
    @property
    def count(self):
        return 24


class A:
    def foo(self): ...


class B(A):
    @override
    def foo(self): ...

    def foobar(self):
        super()

    def bar(self):
        super().foo()

    def baz(self):
        if super().foo():
            ...
```

An unresolved attrs validator decorator does not exempt the method.

```py
# See: https://github.com/astral-sh/ruff/issues/12568
from attrs import define, field


@define
class Foo:
    x: int = field()
    y: int

    @x.validator
    def validate_x(self, attribute, value):
        if value <= 0:
            raise ValueError("x must be a positive integer")

    @y.validator
    # snapshot: unused-self
    def validate_y(self, attribute, value):
        if value <= 0:
            raise ValueError("y must be a positive integer")
```

```snapshot
error[PLR6301]: Method `validate_y` could be a function, class method, or static method
  --> src/mdtest_snippet.py:98:9
   |
98 |     def validate_y(self, attribute, value):
   |         ^^^^^^^^^^
help: Consider adding `@typing.override` if this method overrides a method from a superclass
```

A simple `NotImplementedError` placeholder is accepted, but unrelated or non-simple message assignments are reported.

```py
class Foo:
    # No errors

    def string(self):
        msg = ""
        raise NotImplementedError(msg)

    def fstring(self, x):
        msg = f"{x}"
        raise NotImplementedError(msg)

    def docstring(self):
        """Lorem ipsum dolor sit amet."""
        msg = ""
        raise NotImplementedError(msg)

    # snapshot: unused-self
    def non_simple_assignment(self):
        msg = foo = ""
        raise NotImplementedError(msg)

    # error: 9 [unused-self] "`non_simple_assignment_2`"
    def non_simple_assignment_2(self):
        msg[0] = ""
        raise NotImplementedError(msg)

    # error: 9 [unused-self] "`unused_message`"
    def unused_message(self):
        msg = ""
        raise NotImplementedError("")

    # error: 9 [unused-self] "`unused_message_2`"
    def unused_message_2(self, x):
        msg = ""
        raise NotImplementedError(x)
```

```snapshot
error[PLR6301]: Method `non_simple_assignment` could be a function, class method, or static method
   --> src/mdtest_snippet.py:118:9
    |
118 |     def non_simple_assignment(self):
    |         ^^^^^^^^^^^^^^^^^^^^^
help: Consider adding `@typing.override` if this method overrides a method from a superclass
```

Template strings are analyzed for receiver references as well.

```py
class TPerson:
    # snapshot: unused-self
    def developer_greeting(self, name):  # [no-self-use]
        print(t"Greetings {name}!")

    def greeting_1(self):
        print(t"Hello from {self.name} !")

    # snapshot: unused-self
    def tstring(self, x):
        msg = t"{x}"
        raise NotImplementedError(msg)
```

```snapshot
error[PLR6301]: Method `developer_greeting` could be a function, class method, or static method
   --> src/mdtest_snippet.py:138:9
    |
138 |     def developer_greeting(self, name):  # [no-self-use]
    |         ^^^^^^^^^^^^^^^^^^
help: Consider adding `@typing.override` if this method overrides a method from a superclass


error[PLR6301]: Method `tstring` could be a function, class method, or static method
   --> src/mdtest_snippet.py:145:9
    |
145 |     def tstring(self, x):
    |         ^^^^^^^
help: Consider adding `@typing.override` if this method overrides a method from a superclass
```
