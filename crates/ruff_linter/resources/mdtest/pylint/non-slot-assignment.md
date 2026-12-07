# `non-slot-assignment` (`PLE0237`)

```toml
target-version = "py315"
lint.select = ["PLE0237"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Assignments to slotted instances

Ruff reports an instance attribute assigned by a class whose `__slots__` does not define that
attribute.

```py
class StudentA:
    __slots__ = ("name",)

    def __init__(self, name, surname):
        self.name = name
        # snapshot: non-slot-assignment
        self.surname = surname
        self.setup()

    def setup(self):
        pass
```

```snapshot
error[PLE0237]: Attribute `surname` is not defined in class's `__slots__`
 --> src/mdtest_snippet.py:7:9
  |
7 |         self.surname = surname
  |         ^^^^^^^^^^^^
```

A different missing attribute is reported against the declared slots.

```py
class StudentB:
    __slots__ = ("name", "surname")

    def __init__(self, name, middle_name):
        self.name = name
        # snapshot: non-slot-assignment
        self.middle_name = middle_name
        self.setup()

    def setup(self):
        pass
```

```snapshot
error[PLE0237]: Attribute `middle_name` is not defined in class's `__slots__`
  --> src/mdtest_snippet.py:18:9
   |
18 |         self.middle_name = middle_name
   |         ^^^^^^^^^^^^^^^^
```

Assigning an attribute that is listed in `__slots__` is accepted.

```py
class StudentC:
    __slots__ = ("name", "surname")

    def __init__(self, name, surname):
        self.name = name
        self.surname = surname  # OK
        self.setup()

    def setup(self):
        pass
```

Explicitly inheriting from `object` does not change the check.

```py
class StudentD(object):
    __slots__ = ("name", "surname")

    def __init__(self, name, middle_name):
        self.name = name
        # error: 9 [non-slot-assignment] "Attribute `middle_name` is not defined in class's `__slots__`"
        self.middle_name = middle_name
        self.setup()

    def setup(self):
        pass
```

A subclass without its own `__slots__` can create additional attributes.

```py
class StudentE(StudentD):
    def __init__(self, name, middle_name):
        self.name = name
        self.middle_name = middle_name  # OK
        self.setup()

    def setup(self):
        pass
```

Including `__dict__` in `__slots__` permits additional attributes.

```py
class StudentF(object):
    __slots__ = ("name", "__dict__")

    def __init__(self, name, middle_name):
        self.name = name
        self.middle_name = middle_name
        self.setup()

    def setup(self):
        pass
```

An attribute with a property setter is accepted even when it is not listed directly in `__slots__`
([#11358](https://github.com/astral-sh/ruff/issues/11358)).

```py
class Foo:
    __slots__ = ("bar",)

    def __init__(self):
        self.qux = 2

    @property
    def qux(self):
        return self.bar * 2

    @qux.setter
    def qux(self, value):
        self.bar = value / 2
```

This check leaves assignments unreported when a starred expression makes the slot names unresolved.

```py
class StudentG:
    names = ("surname",)
    __slots__ = (*names, "a")

    def __init__(self, name, surname):
        self.name = name
        self.surname = surname
        self.setup()

    def setup(self):
        pass
```
