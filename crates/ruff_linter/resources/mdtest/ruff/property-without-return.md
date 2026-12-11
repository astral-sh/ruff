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

## Nested scopes

A `yield` or `yield from` inside a nested `lambda` or `def` body belongs to that inner function, not the enclosing property. However, decorators on a nested `def` and parameter defaults on either a nested `def` or `lambda` are evaluated in the enclosing property scope, so yielding there makes the property itself a generator.

```py
class NestedScopes:
    @property
    # error: 9 [property-without-return] "`generator_lambda` is a property without a `return` statement"
    def generator_lambda(self):
        lambda: (yield 1)

    @property
    # error: 9 [property-without-return] "`generator_lambda_yield_from` is a property without a `return` statement"
    def generator_lambda_yield_from(self):
        x = ()
        lambda: (yield from x)

    @property
    # error: 9 [property-without-return] "`generator_nested_def` is a property without a `return` statement"
    def generator_nested_def(self):
        def inner():
            yield 1

    @property
    def yield_in_lambda_default(self):
        lambda x=(yield 1): None

    @property
    def yield_in_nested_def_default(self):
        def inner(x=(yield 1)):
            pass

    @property
    def yield_in_nested_def_decorator(self):
        @(yield 1)
        def inner():
            pass

    @property
    # error: 9 [property-without-return] "`nested_lambda_in_default` is a property without a `return` statement"
    def nested_lambda_in_default(self):
        lambda x=(lambda: (yield 1)): None
```

## Protocols and abstract methods

Only properties owned directly by a `Protocol` class or decorated with an abstract-method decorator are exempt. Properties on concrete classes nested inside a `Protocol` or inside an abstract method, as well as concrete subclasses of a `Protocol`, are still checked.

```py
import abc
from typing import Protocol, TypeVar

T = TypeVar("T")


class OuterProtocol(Protocol):
    @property
    def non_stub_protocol_property(self):
        x = 1

    class Concrete:
        @property
        # error: 13 [property-without-return] "`nested_concrete_property` is a property without a `return` statement"
        def nested_concrete_property(self):
            x = 1


class GenericProtocol(Protocol[T]):
    @property
    def non_stub_generic_protocol_property(self):
        x = 1


class ConcreteImpl(OuterProtocol):
    @property
    # error: 9 [property-without-return] "`concrete_impl_property` is a property without a `return` statement"
    def concrete_impl_property(self):
        x = 1


class ConcreteOuter:
    class InnerProtocol(Protocol):
        @property
        def inner_protocol_property(self):
            x = 1


class AbstractExample(metaclass=abc.ABCMeta):
    @property
    @abc.abstractmethod
    def abstract_non_stub(self):
        x = 1

    @abc.abstractmethod
    def abstract_method(self):
        class NestedConcrete:
            @property
            # error: 17 [property-without-return] "`nested_in_abstract_method` is a property without a `return` statement"
            def nested_in_abstract_method(self):
                x = 1
```
