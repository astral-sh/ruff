# `property-without-return` (`RUF066`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["RUF066"]
```

## Built-in properties

A property should produce a value. A `return` in a nested function does not satisfy the enclosing property. Ordinary methods and stub bodies are accepted.

```py
import abc


import typing


class User:  # Test normal class properties
    @property
    # snapshot: property-without-return
    def name(self):  # ERROR: No return
        f"{self.first_name} {self.last_name}"

    @property
    def age(self):  # OK: Returning something
        return 100

    def method(self):  # OK: Not a property
        x = 1

    @property
    # error: 9 [property-without-return] "`nested` is a property without a `return` statement"
    def nested(self):  # ERROR: Property itself doesn't return
        def inner():
            return 0

    @property
    def stub(self): ...  # OK: A stub; doesn't return anything
```

```snapshot
error[RUF066]: `name` is a property without a `return` statement
  --> src/mdtest_snippet.py:10:9
   |
10 |     def name(self):  # ERROR: No return
   |         ^^^^
```

Abstract properties and protocol properties may omit their bodies. Concrete properties in an abstract class still need a return. Yielding or raising also gives a property a meaningful result.

```py
class UserMeta(metaclass=abc.ABCMeta):  # Test properties inside of an ABC class
    @property
    @abc.abstractmethod
    def abstr_prop1(self): ...  # OK: Abstract methods doesn't need to return anything

    @property
    @abc.abstractmethod
    def abstr_prop2(self):  # OK: Abstract methods doesn't need to return anything
        """
        A cool docstring
        """

    @property
    def prop1(self):  # OK: Returning a value
        return 1

    @property
    # error: 9 [property-without-return] "`prop2` is a property without a `return` statement"
    def prop2(self):  # ERROR: Not returning something (even when we are inside an ABC)
        50

    def method(self):  # OK: Not a property
        x = 1


def func():  # OK: Not a property
    x = 1


class Proto(typing.Protocol):  # Tests for a Protocol class
    @property
    def prop1(self) -> int: ...  # OK: A stub property


class File:  # Extra tests for things like yield/yield from/raise
    @property
    def stream1(self):  # OK: Yields something
        yield

    @property
    def stream2(self):  # OK: Yields from something
        yield from self.stream1

    @property
    def children(self):  # OK: Raises
        raise ValueError("File does not have children")
```

## Nested scopes

A `yield` or `yield from` inside a nested `lambda` or function body belongs to that nested scope and does not turn the enclosing property into a generator. Default argument values, decorators, and class bases are evaluated in the enclosing property's scope, so yielding there makes the property itself a generator.

```py
class NestedScopes:
    @property
    # error: 9 [property-without-return] "`generator_lambda` is a property without a `return` statement"
    def generator_lambda(self):
        lambda: (yield 1)

    @property
    # error: 9 [property-without-return] "`generator_lambda_yield_from` is a property without a `return` statement"
    def generator_lambda_yield_from(self):
        lambda: (yield from [1])

    @property
    def lambda_default_yield(self):  # ok
        lambda x=(yield 1): x

    @property
    def lambda_kwonly_default_yield_from(self):  # ok
        lambda *, x=(yield from [1]): x

    @property
    # error: 9 [property-without-return] "`nested_function_yield` is a property without a `return` statement"
    def nested_function_yield(self):
        def inner():
            yield 1

    @property
    def nested_function_default_yield(self):  # ok
        def inner(x=(yield 1)):
            pass

    @property
    def nested_function_decorator_yield(self):  # ok
        @((yield 1) or (lambda f: f))
        def inner():
            pass

    @property
    # error: 9 [property-without-return] "`nested_class_method_return` is a property without a `return` statement"
    def nested_class_method_return(self):
        class Inner:
            def method(self):
                return 1

    @property
    def nested_class_base_yield(self):  # ok
        class Inner((yield 1)):
            pass

    @property
    def nested_class_body_raise(self):  # ok
        class Inner:
            raise ValueError
```

## Nested classes and protocols

The `Protocol` exemption applies only when the property's directly enclosing class is a `Protocol`. Concrete classes nested inside a `Protocol`, or properties defined inside a method of a `Protocol`, are still checked.

```py
import abc
from typing import Protocol, TypeVar

import typing_extensions

T = TypeVar("T")


class OuterProtocol(Protocol):
    @property
    def protocol_property(self):  # ok
        self.value

    class Concrete:
        @property
        # error: 13 [property-without-return] "`nested_concrete_property` is a property without a `return` statement"
        def nested_concrete_property(self):
            self.value

    class InnerProtocol(Protocol):
        @property
        def inner_protocol_property(self):  # ok
            self.value

    def helper(self):
        @property
        # error: 13 [property-without-return] "`nested_in_method` is a property without a `return` statement"
        def nested_in_method(self):
            self.value


class OuterConcrete:
    class InnerProtocol(Protocol):
        @property
        def inner_protocol_property(self):  # ok
            self.value


class GenericProtocol(Protocol[T]):
    @property
    def generic_protocol_property(self):  # ok
        self.value


class ExtProtocol(typing_extensions.Protocol):
    @property
    def ext_protocol_property(self):  # ok
        self.value


class AbstractWithBody(metaclass=abc.ABCMeta):
    @property
    @abc.abstractmethod
    def abstract_with_body(self):  # ok
        self.value
```

## Custom property decorators

```toml
lint.preview = false
target-version = "py315"
lint.select = ["RUF066"]
lint.pydocstyle.property-decorators = ["my_library.custom_property"]
```

Configured property decorators receive the same check, while the built-in `property` decorator continues to work.

```py
from my_library import custom_property


class Example:
    @custom_property
    # snapshot: property-without-return
    def missing_return(self):  # ERROR: No return
        x = 1

    @custom_property
    def with_return(self):  # OK: Has return
        return 1

    @property
    # error: 9 [property-without-return] "`builtin_property` is a property without a `return` statement"
    def builtin_property(self):  # ERROR: No return (builtin @property still works)
        x = 1
```

```snapshot
error[RUF066]: `missing_return` is a property without a `return` statement
 --> src/mdtest_snippet.py:7:9
  |
7 |     def missing_return(self):  # ERROR: No return
  |         ^^^^^^^^^^^^^^
```
