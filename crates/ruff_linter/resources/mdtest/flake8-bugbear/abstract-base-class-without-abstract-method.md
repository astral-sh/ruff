# `abstract-base-class-without-abstract-method` (`B024`)

```toml
target-version = "py315"
lint.select = ["B024"]
```

## Abstract base classes

A class inheriting directly from `ABC` is reported if it defines no abstract methods, properties
or unassigned annotated attributes.

```py
import abc
import abc as notabc
from abc import ABC, ABCMeta
from abc import abstractmethod, abstractproperty
from abc import abstractmethod as abstract
from abc import abstractmethod as abstractaoeuaoeuaoeu
from abc import abstractmethod as notabstract
from abc import abstractproperty as notabstract_property

import foo


# snapshot: abstract-base-class-without-abstract-method
class Base_1(ABC):
    def method(self):
        foo()
```

```snapshot
error[B024]: `Base_1` is an abstract base class, but it has no abstract methods or properties
  --> src/mdtest_snippet.py:14:7
   |
14 | class Base_1(ABC):
   |       ^^^^^^
```

Direct, qualified and aliased abstract method decorators count as abstract declarations.

```py
class Base_2(ABC):
    @abstractmethod
    def method(self):
        foo()


class Base_3(ABC):
    @abc.abstractmethod
    def method(self):
        foo()


class Base_4(ABC):
    @notabc.abstractmethod
    def method(self):
        foo()


class Base_5(ABC):
    @abstract
    def method(self):
        foo()


class Base_6(ABC):
    @abstractaoeuaoeuaoeu
    def method(self):
        foo()


class Base_7(ABC):
    @notabstract
    def method(self):
        foo()
```

Abstract property decorators are recognized through both direct and aliased imports.

```py
class Base_8(ABC):
    @notabstract_property
    def method(self):
        foo()


class Base_9(ABC):
    @abstractproperty
    def method(self):
        foo()
```

An `ABCMeta` metaclass is another way to declare an abstract base class; it needs an abstract
declaration too.

```py
# snapshot: abstract-base-class-without-abstract-method
class MetaBase_1(metaclass=ABCMeta):
    def method(self):
        foo()


class MetaBase_2(metaclass=ABCMeta):
    @abstractmethod
    def method(self):
        foo()
```

```snapshot
error[B024]: `MetaBase_1` is an abstract base class, but it has no abstract methods or properties
  --> src/mdtest_snippet.py:62:7
   |
62 | class MetaBase_1(metaclass=ABCMeta):
   |       ^^^^^^^^^^
```

Qualified and aliased forms of `abc.ABC` and `abc.ABCMeta` follow the same check.

```py
# snapshot: abstract-base-class-without-abstract-method
class abc_Base_1(abc.ABC):
    def method(self):
        foo()


# snapshot: abstract-base-class-without-abstract-method
class abc_Base_2(metaclass=abc.ABCMeta):
    def method(self):
        foo()


# error: [abstract-base-class-without-abstract-method] "`notabc_Base_1` is an abstract base class, but it has no abstract methods or properties"
class notabc_Base_1(notabc.ABC):
    def method(self):
        foo()
```

```snapshot
error[B024]: `abc_Base_1` is an abstract base class, but it has no abstract methods or properties
  --> src/mdtest_snippet.py:72:7
   |
72 | class abc_Base_1(abc.ABC):
   |       ^^^^^^^^^^


error[B024]: `abc_Base_2` is an abstract base class, but it has no abstract methods or properties
  --> src/mdtest_snippet.py:78:7
   |
78 | class abc_Base_2(metaclass=abc.ABCMeta):
   |       ^^^^^^^^^^
```

Ruff checks classes with a single base or metaclass argument. Multiple bases and an `ABC` base
combined with an `ABCMeta` metaclass are not checked. Neither `ABCMeta` as a positional base nor
`ABC` as a metaclass is recognized.

```py
class multi_super_1(notabc.ABC, abc.ABCMeta):  # safe
    def method(self):
        foo()


class multi_super_2(notabc.ABC, metaclass=abc.ABCMeta):  # safe
    def method(self):
        foo()


class non_keyword_abcmeta_1(ABCMeta):  # safe
    def method(self):
        foo()


class non_keyword_abcmeta_2(abc.ABCMeta):  # safe
    def method(self):
        foo()


# very invalid code, but that's up to mypy et al to check
class keyword_abc_1(metaclass=ABC):  # incorrect but outside scope of this check
    def method(self):
        foo()


class keyword_abc_2(metaclass=abc.ABC):  # incorrect but outside scope of this check
    def method(self):
        foo()
```

Ruff treats an annotation without a value as an abstract attribute. Assigning a value, with or
without an annotation, or merely evaluating a name does not.

```py
class abc_set_class_variable_1(ABC):  # safe (abstract attribute)
    foo: int


# snapshot: abstract-base-class-without-abstract-method
class abc_set_class_variable_2(ABC):  # error (not an abstract attribute)
    foo = 2


# error: [abstract-base-class-without-abstract-method] "`abc_set_class_variable_3` is an abstract base class, but it has no abstract methods or properties"
class abc_set_class_variable_3(ABC):  # error (not an abstract attribute)
    foo: int = 2


# this doesn't actually declare a class variable, it's just an expression
# error: [abstract-base-class-without-abstract-method] "`abc_set_class_variable_4` is an abstract base class, but it has no abstract methods or properties"
class abc_set_class_variable_4(ABC):
    foo
```

```snapshot
error[B024]: `abc_set_class_variable_2` is an abstract base class, but it has no abstract methods or properties
   --> src/mdtest_snippet.py:121:7
    |
121 | class abc_set_class_variable_2(ABC):  # error (not an abstract attribute)
    |       ^^^^^^^^^^^^^^^^^^^^^^^^
```
