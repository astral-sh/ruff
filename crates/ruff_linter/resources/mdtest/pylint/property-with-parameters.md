# `property-with-parameters` (`PLR0206`)

```toml
target-version = "py315"
lint.select = ["PLR0206"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Property getter signatures

A property getter ordinarily receives only its instance; Ruff reports additional positional
parameters.

```py
from abc import ABCMeta, abstractmethod


class Cls:
    @property
    # snapshot: property-with-parameters
    def attribute(self, param, param1):
        return param + param1
```

```snapshot
error[PLR0206]: Cannot have defined parameters for properties
 --> src/mdtest_snippet.py:7:9
  |
7 |     def attribute(self, param, param1):
  |         ^^^^^^^^^
```

Additional keyword-only and positional-only parameters are also reported.

```py
class Cls:
    @property
    # error: 9 [property-with-parameters] "Cannot have defined parameters for properties"
    def attribute_keyword_only(self, *, param, param1):
        return param + param1

    @property
    # error: 9 [property-with-parameters] "Cannot have defined parameters for properties"
    def attribute_positional_only(self, param, param1, /):
        return param + param1
```

An abstract getter without extra parameters is accepted, and a setter may take its value parameter.

```py
class MyClassBase(metaclass=ABCMeta):
    """MyClassBase."""

    @property
    @abstractmethod
    def example(self):
        """Getter."""

    @example.setter
    @abstractmethod
    def example(self, value):
        """Setter."""
```

Variadic positional and keyword parameters are reported on getters.

```py
class VariadicParameters:
    @property
    # snapshot: property-with-parameters
    def attribute_var_args(self, *args):
        return sum(args)

    @property
    # snapshot: property-with-parameters
    def attribute_var_kwargs(self, **kwargs):
        return {key: value * 2 for key, value in kwargs.items()}
```

```snapshot
error[PLR0206]: Cannot have defined parameters for properties
  --> src/mdtest_snippet.py:34:9
   |
34 |     def attribute_var_args(self, *args):
   |         ^^^^^^^^^^^^^^^^^^


error[PLR0206]: Cannot have defined parameters for properties
  --> src/mdtest_snippet.py:39:9
   |
39 |     def attribute_var_kwargs(self, **kwargs):
   |         ^^^^^^^^^^^^^^^^^^^^
```

The same signature check applies to `cached_property`.

```py
from functools import cached_property


class Cached:
    @cached_property
    # snapshot: property-with-parameters
    def cached_prop(self, value): ...
```

```snapshot
error[PLR0206]: Cannot have defined parameters for properties
  --> src/mdtest_snippet.py:47:9
   |
47 |     def cached_prop(self, value): ...
   |         ^^^^^^^^^^^
```

Ruff recognizes `abc.abstractproperty`, `types.DynamicClassAttribute`, and `enum.property` as
property-like decorators.

```py
import abc
import enum
import types


class Baz:
    @abc.abstractproperty
    # snapshot: property-with-parameters
    def prop2(self, param) -> None:
        return None

    @types.DynamicClassAttribute
    # error: 9 [property-with-parameters] "Cannot have defined parameters for properties"
    def prop3(self, param) -> None:
        return None

    @enum.property
    # error: 9 [property-with-parameters] "Cannot have defined parameters for properties"
    def prop4(self, param) -> None:
        return None
```

```snapshot
error[PLR0206]: Cannot have defined parameters for properties
  --> src/mdtest_snippet.py:56:9
   |
56 |     def prop2(self, param) -> None:
   |         ^^^^^
```
