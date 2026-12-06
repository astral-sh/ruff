# Calling abstract methods on class objects

## Abstract classmethod with trivial body on class literal

Calling an abstract `@classmethod` with a trivial body directly on the class is unsound.

```py
from abc import ABC, abstractmethod

class Foo(ABC):
    @classmethod
    @abstractmethod
    def method(cls) -> int: ...

# snapshot: abstract-method-call
Foo.method()
```

```snapshot
error[abstract-method-call]: Cannot call `method` on class object
 --> src/mdtest_snippet.py:9:1
  |
4 | /     @classmethod
5 | |     @abstractmethod
6 | |     def method(cls) -> int: ...
  | |_______________________________- Method `method` defined here
7 |
8 |   # snapshot: abstract-method-call
9 |   Foo.method()
  |   ^^^^^^^^^^^^ `method` is an abstract classmethod with a trivial body
```

## Abstract staticmethod with trivial body on class literal

Calling an abstract `@staticmethod` with a trivial body directly on the class is unsound.

```py
from abc import ABC, abstractmethod

class Foo(ABC):
    @staticmethod
    @abstractmethod
    def method() -> int: ...

# error: [abstract-method-call] "Cannot call `method` on class object"
Foo.method()
```

## Abstract classmethod via `type[X]` is allowed

When accessed via `type[X]`, the runtime type could be a concrete subclass.

```py
from abc import ABC, abstractmethod

class Foo(ABC):
    @classmethod
    @abstractmethod
    def method(cls) -> int: ...

def f(x: type[Foo]):
    x.method()  # fine
```

## Abstract staticmethod via `type[X]` is allowed

```py
from abc import ABC, abstractmethod

class Foo(ABC):
    @staticmethod
    @abstractmethod
    def method() -> int: ...

def f(x: type[Foo]):
    x.method()  # fine
```

## Abstract classmethod with non-trivial body

An abstract method with a non-trivial body has a default implementation that can be called.

```py
from abc import ABC, abstractmethod

class Foo(ABC):
    @classmethod
    @abstractmethod
    def method(cls) -> int:
        return 42

Foo.method()  # fine
```

## Abstract classmethod with `pass` body

```py
from abc import ABC, abstractmethod

class Foo(ABC):
    @classmethod
    @abstractmethod
    def method(cls) -> int:
        pass

# error: [abstract-method-call] "Cannot call `method` on class object"
Foo.method()
```

## Abstract classmethod with `raise NotImplementedError` body

```py
from abc import ABC, abstractmethod

class Foo(ABC):
    @classmethod
    @abstractmethod
    def method(cls) -> int:
        raise NotImplementedError

# error: [abstract-method-call] "Cannot call `method` on class object"
Foo.method()
```

## Raising an expression of type `Never`

Evaluating `fail()` raises an exception before the outer `raise` can run. These methods have an
implementation, even though `Never` is a subtype of `NotImplementedError`.

```toml
[environment]
python-version = "3.12"
```

```py
from abc import ABC, abstractmethod
from typing import Never, Protocol

def fail() -> Never:
    raise RuntimeError

class P(Protocol):
    def method(self) -> int:
        raise fail()

class Concrete(P): ...

Concrete()

# A union of aliases can also be equivalent to `Never`.
type A = Never
type B = Never

def fail_via_aliases() -> A | B:
    raise RuntimeError

class Foo(ABC):
    @classmethod
    @abstractmethod
    def method(cls) -> int:
        raise fail()

    @staticmethod
    @abstractmethod
    def other() -> int:
        raise fail_via_aliases()

Foo.method()
Foo.other()
```

## Concrete subclass calling inherited abstract classmethod

```py
from abc import ABC, abstractmethod

class Base(ABC):
    @classmethod
    @abstractmethod
    def method(cls) -> int: ...

class Derived(Base):
    @classmethod
    def method(cls) -> int:
        return 42

Derived.method()  # fine
```

## Abstract subclass that does not override the abstract classmethod

If a subclass is still abstract (doesn't override the method), calling the inherited abstract
classmethod on it is also unsound.

```py
from abc import ABC, abstractmethod

class Base(ABC):
    @classmethod
    @abstractmethod
    def method(cls) -> int: ...

class StillAbstract(Base):
    pass

# error: [abstract-method-call] "Cannot call `method` on class object"
StillAbstract.method()
```

## Reversed decorator order

The `@abstractmethod` and `@classmethod`/`@staticmethod` decorators can appear in either order.

```py
from abc import ABC, abstractmethod

class Foo(ABC):
    @abstractmethod
    @classmethod
    def method(cls) -> int: ...

# error: [abstract-method-call] "Cannot call `method` on class object"
Foo.method()
```

## Abstract classmethod with docstring-only body

A method whose body is only a docstring is also a trivial body.

```py
from abc import ABC, abstractmethod

class Foo(ABC):
    @classmethod
    @abstractmethod
    def method(cls) -> int:
        """This method should be overridden."""
        ...

# error: [abstract-method-call] "Cannot call `method` on class object"
Foo.method()
```

## Implicitly abstract classmethod on Protocol

A classmethod on a `Protocol` class with a trivial body is implicitly abstract, even without
`@abstractmethod`.

```py
from typing import Protocol

class P(Protocol):
    @classmethod
    def method(cls) -> int: ...

# error: [abstract-method-call] "Cannot call `method` on class object"
P.method()
```

## Implicitly abstract staticmethod on Protocol

```py
from typing import Protocol

class P(Protocol):
    @staticmethod
    def method() -> int: ...

# error: [abstract-method-call] "Cannot call `method` on class object"
P.method()
```

## Abstract classmethod defined in stub file

Methods defined in stub files are never considered to have trivial bodies, since stubs use `...` as
a placeholder regardless of the runtime implementation.

`foo.pyi`:

```pyi
from abc import ABC, abstractmethod

class Foo(ABC):
    @classmethod
    @abstractmethod
    def classmethod(cls) -> int: ...
    @staticmethod
    @abstractmethod
    def staticmethod() -> int: ...
```

```py
from foo import Foo

# These should not trigger `abstract-method-call` since the methods are defined in a stub.
Foo.classmethod()
Foo.staticmethod()
```
