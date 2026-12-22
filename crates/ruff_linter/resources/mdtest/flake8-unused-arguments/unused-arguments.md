# Unused arguments (`ARG001`–`ARG005`)

```toml
target-version = "py315"
lint.select = ["ARG001", "ARG002", "ARG003", "ARG004", "ARG005"]
```

## Functions

```toml
target-version = "py315"
lint.select = ["ARG001"]
```

A parameter called `self` or `cls` is an ordinary parameter outside a class. We check both
parameters in each function.

```py
# snapshot: unused-function-parameter
# snapshot: unused-function-parameter
def f(self, x):
    print("Hello, world!")


# snapshot: unused-function-parameter
# snapshot: unused-function-parameter
def f(cls, x):
    print("Hello, world!")
```

```snapshot
error[ARG001]: Unused function parameter: `self`
 --> src/mdtest_snippet.py:3:7
  |
3 | def f(self, x):
  |       ^^^^

error[ARG001]: Unused function parameter: `x`
 --> src/mdtest_snippet.py:3:13
  |
3 | def f(self, x):
  |             ^

error[ARG001]: Unused function parameter: `cls`
 --> src/mdtest_snippet.py:9:7
  |
9 | def f(cls, x):
  |       ^^^

error[ARG001]: Unused function parameter: `x`
 --> src/mdtest_snippet.py:9:12
  |
9 | def f(cls, x):
  |            ^
```

An ellipsis can stand in for a function body, so we don't require the stub to use its parameters.

```py
def f(self, x): ...


def f(cls, x): ...
```

## Lambdas

```toml
target-version = "py315"
lint.select = ["ARG005"]
```

We check lambda parameters too. A lambda can also have
[no parameters](https://github.com/astral-sh/ruff/pull/6679).

```py
# snapshot: unused-lambda-parameter
lambda x: print("Hello, world!")

lambda: print("Hello, world!")
```

```snapshot
error[ARG005]: Unused lambda parameter: `x`
 --> src/mdtest_snippet.py:2:8
  |
2 | lambda x: print("Hello, world!")
  |        ^
```

## Methods

We skip the parameter that receives the instance or class, whatever its name and even if it's
positional-only. A static method has no implicit receiver, so we check every parameter.

```py
from abc import abstractmethod
from typing_extensions import override
```

A method that raises `NotImplementedError` can be a stub. To accommodate the fix for
`EM101` (moving the exception message into a variable), we allow the method to
[build the message first](https://github.com/astral-sh/ruff/pull/13714) if it assigns the
message to a name and passes that name to the exception. Assigning to a subscript or raising
with a different argument doesn't qualify.

```py
class C:
    # snapshot: unused-method-parameter
    def f(self, x):
        print("Hello, world!")

    # snapshot: unused-method-parameter
    def f(self, /, x):
        print("Hello, world!")

    # snapshot: unused-method-parameter
    def f(cls, x):
        print("Hello, world!")

    @classmethod
    # snapshot: unused-class-method-parameter
    def f(cls, x):
        print("Hello, world!")

    @staticmethod
    # snapshot: unused-static-method-parameter
    # snapshot: unused-static-method-parameter
    def f(cls, x):
        print("Hello, world!")

    @staticmethod
    # snapshot: unused-static-method-parameter
    def f(x):
        print("Hello, world!")

    # snapshot: unused-method-parameter
    def f(self, x):
        msg[0] = "..."
        raise NotImplementedError(msg)

    # snapshot: unused-method-parameter
    def f(self, x):
        msg = "..."
        raise NotImplementedError(foo)

    # snapshot: unused-method-parameter
    def f(self, x):
        msg = "..."
        raise NotImplementedError("must use msg")

    # A stub can leave all of its parameters unused.
    def f(self, x): ...

    def f(self, /, x): ...

    def f(cls, x): ...

    @classmethod
    def f(cls, x): ...

    @staticmethod
    def f(cls, x): ...

    @staticmethod
    def f(x): ...

    def f(self, x):
        """Docstring."""

    def f(self, x):
        """Docstring."""
        ...

    def f(self, x):
        pass

    def f(self, x):
        raise NotImplementedError

    def f(self, x):
        raise NotImplementedError()

    def f(self, x):
        raise NotImplementedError("...")

    def f(self, x):
        raise NotImplemented

    def f(self, x):
        raise NotImplemented()

    def f(self, x):
        raise NotImplemented("...")

    def f(self, x):
        msg = "..."
        raise NotImplementedError(msg)

    def f(self, x, y):
        """Docstring."""
        msg = f"{x}..."
        raise NotImplementedError(msg)

    # An abstract method can define a signature for subclasses to implement.
    @abstractmethod
    def f(self, x):
        print("Hello, world!")

    @abstractmethod
    def f(self, /, x):
        print("Hello, world!")

    @abstractmethod
    def f(cls, x):
        print("Hello, world!")

    @classmethod
    @abstractmethod
    def f(cls, x):
        print("Hello, world!")

    @staticmethod
    @abstractmethod
    def f(cls, x):
        print("Hello, world!")

    @staticmethod
    @abstractmethod
    def f(x):
        print("Hello, world!")

    # An override can have parameters required by the base class.
    @override
    def f(self, x):
        print("Hello, world!")

    @override
    def f(self, /, x):
        print("Hello, world!")

    @override
    def f(cls, x):
        print("Hello, world!")

    @classmethod
    @override
    def f(cls, x):
        print("Hello, world!")

    @staticmethod
    @override
    def f(cls, x):
        print("Hello, world!")

    @staticmethod
    @override
    def f(x):
        print("Hello, world!")
```

```snapshot
error[ARG002]: Unused method parameter: `x`
 --> src/mdtest_snippet.py:5:17
  |
5 |     def f(self, x):
  |                 ^

error[ARG002]: Unused method parameter: `x`
 --> src/mdtest_snippet.py:9:20
  |
9 |     def f(self, /, x):
  |                    ^

error[ARG002]: Unused method parameter: `x`
  --> src/mdtest_snippet.py:13:16
   |
13 |     def f(cls, x):
   |                ^

error[ARG003]: Unused class method parameter: `x`
  --> src/mdtest_snippet.py:18:16
   |
18 |     def f(cls, x):
   |                ^

error[ARG004]: Unused static method parameter: `cls`
  --> src/mdtest_snippet.py:24:11
   |
24 |     def f(cls, x):
   |           ^^^

error[ARG004]: Unused static method parameter: `x`
  --> src/mdtest_snippet.py:24:16
   |
24 |     def f(cls, x):
   |                ^

error[ARG004]: Unused static method parameter: `x`
  --> src/mdtest_snippet.py:29:11
   |
29 |     def f(x):
   |           ^

error[ARG002]: Unused method parameter: `x`
  --> src/mdtest_snippet.py:33:17
   |
33 |     def f(self, x):
   |                 ^

error[ARG002]: Unused method parameter: `x`
  --> src/mdtest_snippet.py:38:17
   |
38 |     def f(self, x):
   |                 ^

error[ARG002]: Unused method parameter: `x`
  --> src/mdtest_snippet.py:43:17
   |
43 |     def f(self, x):
   |                 ^
```

## Template strings in exception messages

```toml
target-version = "py315"
lint.select = ["ARG002"]
```

An f-string is a common way to build a stub's error message. A template string produces a
template object instead. Here `x` is used in the interpolation and `y` is unused.

```py
class C:
    # snapshot: unused-method-parameter
    def f(self, x, y):
        """Docstring."""
        msg = t"{x}..."
        raise NotImplementedError(msg)
```

```snapshot
error[ARG002]: Unused method parameter: `y`
 --> src/mdtest_snippet.py:3:20
  |
3 |     def f(self, x, y):
  |                    ^
```

## Variadic receivers

Python passes the instance or class as the first positional argument. In `def f(*args, x)`,
`args` receives it, so we only check `x`. A keyword-only parameter can never be the receiver.

```py
class C:
    def f(*args, x):  # error: [unused-method-parameter] "`x`"
        return 42

    @classmethod
    def build(*args, x):  # error: [unused-class-method-parameter] "`x`"
        return 42

    @staticmethod
    def static(*args, x):  # error: [unused-static-method-parameter] "`args`"
        return x

    def keyword_only(*, x):  # error: [unused-method-parameter] "`x`"
        return 42

    def __new__(*args, x):  # error: [unused-static-method-parameter] "`x`"
        return object.__new__(C)
```

## Ignoring variadic names

```toml
lint.select = ["ARG002"]
lint.flake8-unused-arguments.ignore-variadic-names = true
```

Ignoring `*args` must not cause us to skip the next parameter as the receiver.

```py
class C:
    def f(*args, x):  # error: [unused-method-parameter] "`x`"
        return 42
```

## Keyword-only parameters

```toml
target-version = "py315"
lint.select = ["ARG003"]
```

Only the receiver is exempt. A class method's keyword-only parameter can still be unused.

```py
class C:
    @classmethod
    def build(cls, *, value):  # error: [unused-class-method-parameter]
        return cls()
```

## Positional-only parameters

```toml
target-version = "py315"
lint.select = ["ARG004"]
```

The first parameter of a static method gets no exemption, even if it's positional-only.

```py
class C:
    @staticmethod
    def identity(unused, /, value):  # error: [unused-static-method-parameter]
        return value
```

## Overloads

The overloads describe the signatures that callers can use. Only the implementation needs to
use its parameters.

```py
from typing import overload


@overload
def f(a: str, b: str) -> str: ...


@overload
def f(a: int, b: int) -> str: ...


def f(a, b):
    return f"{a}{b}"
```

## Special methods

Python defines the signatures of many special methods. We still check arguments passed to
`__new__` and `__init__`. Although `__new__` is an implicit static method, its first parameter
receives the class.

```py
class C:
    # snapshot: unused-static-method-parameter
    def __new__(cls, x):
        print("Hello, world!")

    # snapshot: unused-method-parameter
    def __init__(self, x) -> None:
        print("Hello, world!")

    def __str__(self) -> str:
        return "Hello, world!"

    def __exit__(self, exc_type, exc_value, traceback) -> None:
        print("Hello, world!")

    def __init_subclass__(cls, x) -> None:
        print("Hello, world!")

    def __class_getitem__(cls, x):
        print("Hello, world!")
```

```snapshot
error[ARG004]: Unused static method parameter: `x`
 --> src/mdtest_snippet.py:3:22
  |
3 |     def __new__(cls, x):
  |                      ^

error[ARG002]: Unused method parameter: `x`
 --> src/mdtest_snippet.py:7:24
  |
7 |     def __init__(self, x) -> None:
  |                        ^
```

## Indirect uses

In a [call to the result of a cast](https://github.com/astral-sh/ruff/pull/2627), the second
`x` in `x=x` refers to the parameter.

```py
from typing import TypeVar, cast


def f(x: None) -> None:
    _ = cast(Any, _identity)(x=x)
```

Calling [`locals()`](https://github.com/astral-sh/ruff/pull/6578) makes the parameters available
by name, even if the body doesn't mention them individually.

```py
def f(bar: str):
    print(locals())


class C:
    def __init__(self, x) -> None:
        print(locals())
```

The [call to `TypeVar`](https://github.com/astral-sh/ruff/pull/22214) uses `kwargs`. Only the
unrelated `default` parameter needs a suppression.

```py
def f(
    default: object = None,  # noqa: ARG001
    **kwargs: object,
) -> None:
    TypeVar(**kwargs)
```
