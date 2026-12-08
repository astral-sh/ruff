# `private-member-access` (`SLF001`)

```toml
target-version = "py315"
lint.select = ["SLF001"]
```

## Instances and aliases of the current class

Instances created from the current class or annotated with that class may access its private
members, including generic and `Annotated` forms ([#9022](https://github.com/astral-sh/ruff/issues/9022)).

```py
from __future__ import annotations

from typing import Annotated


class Lorem[T]:
    def f(self):
        lorem_1 = Lorem()
        lorem_1._value = 1  # fine

        lorem_2 = Lorem[bytes]()
        lorem_2._value = 1  # fine


class Ipsum:
    def __new__(cls):
        instance = super().__new__(cls)
        instance._value = 1  # fine


class Dolor[T]:
    def f(
        self,
        a: Dolor,
        b: Dolor[int],
        c: Annotated[Dolor, ...],
        d: Annotated[Dolor[str], ...],
    ):
        a._value = 1  # fine
        b._value = 1  # fine
        c._value = 1  # fine
        d._value = 1  # fine

    @classmethod
    def m(cls):
        instance = cls()
        instance._value = 1  # fine


class M(type):
    @classmethod
    def f(mcs):
        cls = mcs()
        cls._value = 1
```

Aliases of the receiver and parameters annotated with `Self` are accepted. A local variable named
`self` inside a static method is not an instance receiver
([#24140](https://github.com/astral-sh/ruff/issues/24140)).

```py
from typing import Annotated, Self


class Sit:
    def __init__(self, x: int) -> None:
        self._x = x

    def f(self) -> None:
        this = self
        print(this._x)  # fine (assigned from self)

    def g(self, other: Self) -> None:
        print(other._x)  # fine (annotated as Self)

    def h(self, other: Annotated[Self, "meta"]) -> None:
        print(other._x)  # fine (Annotated[Self, ...])

    @staticmethod
    def s() -> None:
        self = object()
        alias = self
        print(alias._x)  # snapshot: private-member-access
```

```snapshot
error[SLF001]: Private member accessed: `_x`
  --> src/mdtest_snippet.py:66:15
   |
66 |         print(alias._x)  # snapshot: private-member-access
   |               ^^^^^^^^
```

Instances produced by the builtin `object.__new__` are recognized. Calling `object` with arguments
or shadowing the builtin does not qualify ([#28989](https://github.com/astral-sh/ruff/issues/28989)).

```py
class Amet:
    def __new__(cls):
        instance = object().__new__(cls)
        instance._value = 1  # fine

    def __new__(cls):
        instance = object.__new__(cls)
        instance._value = 1  # fine

    @classmethod
    def m(cls):
        instance = object.__new__(Amet)
        instance._value = 1  # fine

    def __new__(cls):
        instance = object(1).__new__(cls)
        instance._value = 1  # snapshot: private-member-access

    def __new__(cls):
        object = Lorem
        instance = object.__new__(cls)
        # error: [private-member-access] "Private member accessed: `_value`"
        instance._value = 1
```

```snapshot
error[SLF001]: Private member accessed: `_value`
  --> src/mdtest_snippet.py:83:9
   |
83 |         instance._value = 1  # snapshot: private-member-access
   |         ^^^^^^^^^^^^^^^
```

## Receiver-like names

Receiver parameters can use names other than `self` or `cls`. The conventional names `self`, `cls`,
and `mcs` are also accepted in the other binding contexts shown below.

```py
class C:
    def non_self_named_method_receiver(this):
        this._x = 0  # fine

    @classmethod
    def non_self_named_classmethod_receiver(that):
        return that._x  # fine

    def non_receiver_named_self_parameter(this, self):
        self._x = 1  # fine

    @classmethod
    def classmethod_named_self(self):
        return self._x  # fine

    @staticmethod
    def staticmethod_named_self(self):
        return self._x  # fine


def top_level_self_parameter(self):
    return self._x  # fine


def local_self_binding():
    self = C()
    return self._x  # fine


self = C()


def global_self_binding():
    return self._x  # fine


def top_level_cls_parameter(cls):
    return cls._x  # fine


def local_mcs_binding():
    mcs = C
    return mcs._x  # fine
```

## Custom ignored names

```toml
target-version = "py315"
lint.select = ["SLF001"]
lint.flake8-self.ignore-names = ["_meta"]
```

Custom ignored names replace the defaults: `_meta` is accepted, while `_asdict` and `_bar` are
reported.

```py
def foo(obj):
    obj._meta  # OK
```

```py
def foo(obj):
    obj._asdict  # snapshot: private-member-access
```

```snapshot
error[SLF001]: Private member accessed: `_asdict`
 --> src/mdtest_snippet.py:4:5
  |
4 |     obj._asdict  # snapshot: private-member-access
  |     ^^^^^^^^^^^
```

```py
def foo(obj):
    obj._bar  # error: [private-member-access] "Private member accessed: `_bar`"
```

## Custom method decorators

```toml
target-version = "py315"
lint.select = ["SLF001"]
lint.pep8-naming.classmethod-decorators = ["custom_classmethod"]
lint.pep8-naming.staticmethod-decorators = ["custom_staticmethod"]
```

A configured classmethod decorator makes the first parameter a receiver. A configured staticmethod
decorator does not, so accessing a private member through its parameter is reported.

```py
def custom_classmethod(func):
    return classmethod(func)


def custom_staticmethod(func):
    return staticmethod(func)


class C:
    def ok(this):
        return this._x  # fine

    @custom_classmethod
    def ok_classmethod(this):
        return this._x  # fine

    @custom_staticmethod
    def bad_staticmethod(this):
        return this._x  # snapshot: private-member-access
```

```snapshot
error[SLF001]: Private member accessed: `_x`
  --> src/mdtest_snippet.py:19:16
   |
19 |         return this._x  # snapshot: private-member-access
   |                ^^^^^^^
```

## Private access on other objects

A class can access its own private members through its receiver, class, or `super()`. Access through a different object is generally reported, including when a local binding shadows the current class name. Operator methods such as `__eq__` can also read another object's private members.

```py
class BazMeta(type):
    _private_count = 1

    def __new__(mcs, name, bases, attrs):
        if mcs._private_count <= 5:
            mcs.some_method()

        return super().__new__(mcs, name, bases, attrs)

    def some_method():
        pass


class Bar:
    _private = True

    @classmethod
    def is_private(cls):
        return cls._private


class Foo(metaclass=BazMeta):
    def __init__(self):
        self.public_thing = "foo"
        self._private_thing = "bar"
        self.__really_private_thing = "baz"
        self.bar = Bar()

    def __str__(self):
        return "foo"

    def get_bar():
        # snapshot: private-member-access
        if self.bar._private:  # SLF001
            return None
        # snapshot: private-member-access
        if self.bar()._private:  # SLF001
            return None
        # snapshot: private-member-access
        if Bar._private_thing:  # SLF001
            return None
        if Foo._private_thing:
            return None
        Foo = Bar()
        # snapshot: private-member-access
        if Foo._private_thing:  # SLF001
            return None
        return self.bar

    def public_func(self):
        super().public_func()

    def _private_func(self):
        super()._private_func()

    def __really_private_func(self, arg):
        super().__really_private_func(arg)

    def __eq__(self, other):
        return self._private_thing == other._private_thing


foo = Foo()
```

```snapshot
error[SLF001]: Private member accessed: `_private`
  --> src/mdtest_snippet.py:34:12
   |
34 |         if self.bar._private:  # SLF001
   |            ^^^^^^^^^^^^^^^^^


error[SLF001]: Private member accessed: `_private`
  --> src/mdtest_snippet.py:37:12
   |
37 |         if self.bar()._private:  # SLF001
   |            ^^^^^^^^^^^^^^^^^^^


error[SLF001]: Private member accessed: `_private_thing`
  --> src/mdtest_snippet.py:40:12
   |
40 |         if Bar._private_thing:  # SLF001
   |            ^^^^^^^^^^^^^^^^^^


error[SLF001]: Private member accessed: `_private_thing`
  --> src/mdtest_snippet.py:46:12
   |
46 |         if Foo._private_thing:  # SLF001
   |            ^^^^^^^^^^^^^^^^^^
```

Private attributes and methods are also rejected through an instance, a nested attribute, or a call result.

```py
# snapshot: private-member-access
print(foo._private_thing)  # SLF001
```

```snapshot
error[SLF001]: Private member accessed: `_private_thing`
  --> src/mdtest_snippet.py:65:7
   |
65 | print(foo._private_thing)  # SLF001
   |       ^^^^^^^^^^^^^^^^^^
```

```py
# snapshot: private-member-access
print(foo.__really_private_thing)  # SLF001
```

```snapshot
error[SLF001]: Private member accessed: `__really_private_thing`
  --> src/mdtest_snippet.py:67:7
   |
67 | print(foo.__really_private_thing)  # SLF001
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
# snapshot: private-member-access
print(foo._private_func())  # SLF001
```

```snapshot
error[SLF001]: Private member accessed: `_private_func`
  --> src/mdtest_snippet.py:69:7
   |
69 | print(foo._private_func())  # SLF001
   |       ^^^^^^^^^^^^^^^^^
```

```py
# snapshot: private-member-access
print(foo.__really_private_func(1))  # SLF001
```

```snapshot
error[SLF001]: Private member accessed: `__really_private_func`
  --> src/mdtest_snippet.py:71:7
   |
71 | print(foo.__really_private_func(1))  # SLF001
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
# snapshot: private-member-access
print(foo.bar._private)  # SLF001
```

```snapshot
error[SLF001]: Private member accessed: `_private`
  --> src/mdtest_snippet.py:73:7
   |
73 | print(foo.bar._private)  # SLF001
   |       ^^^^^^^^^^^^^^^^
```

```py
# snapshot: private-member-access
print(foo()._private_thing)  # SLF001
```

```snapshot
error[SLF001]: Private member accessed: `_private_thing`
  --> src/mdtest_snippet.py:75:7
   |
75 | print(foo()._private_thing)  # SLF001
   |       ^^^^^^^^^^^^^^^^^^^^
```

```py
# snapshot: private-member-access
print(foo()._private_thing__)  # SLF001
```

```snapshot
error[SLF001]: Private member accessed: `_private_thing__`
  --> src/mdtest_snippet.py:77:7
   |
77 | print(foo()._private_thing__)  # SLF001
   |       ^^^^^^^^^^^^^^^^^^^^^^
```

Public members, Python special methods, and configured helper names such as `_asdict` are permitted. Selected underscore-prefixed public APIs such as `os._exit` and sunder names such as `Enum._missing_` are also accepted.

```py
print(foo.public_thing)
print(foo.public_func())
print(foo.__dict__)
print(foo.__str__())
print(foo().__class__)
print(foo._asdict())

import os

os._exit()

import os as operating_system

operating_system._exit(1)


from enum import Enum

Enum._missing_(1)  # OK
```
