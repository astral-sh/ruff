# factory_boy

## Factory subclasses

```toml
[environment]
python-version = "3.13"
python-platform = "linux"

[project]
dependencies = ["factory-boy==3.3.3"]
```

### Nested configuration classes

factory_boy's metaclass removes `Meta` and `Params` from the class namespace. Each factory can
define its own configuration without inheriting from its parent's configuration classes. Other
nested classes still follow the usual override rules.

```py
import factory

class Base(factory.Factory[dict[str, int]]):
    class Meta:
        abstract = True

    class Params:
        size = 1

    class Inner: ...

class Child(Base):
    class Meta:
        model = dict

    class Params:
        size = 2

    class Inner: ...  # error: [incompatible-attribute-override]

Base.Meta  # error: [missing-attribute]
Child.Params  # error: [missing-attribute]
```

### Subclasses of `FactoryMetaClass`

A custom metaclass that inherits `FactoryMetaClass.__new__` also removes the configuration classes.

```py
import factory
from factory.base import FactoryMetaClass

class CustomMeta(FactoryMetaClass): ...

class Base(factory.Factory[dict[str, int]], metaclass=CustomMeta):
    class Meta:
        abstract = True

class Child(Base):
    class Meta:
        model = dict

Child.Meta  # error: [missing-attribute]
```

## Generic metaclass in `types-factory-boy`

The stubs declare `FactoryMetaClass` as generic. The configuration class is still visible inside the
factory body, and a method can later assign an instance attribute with the same name.

```toml
[environment]
extra-paths = ["/packages"]
```

`/packages/factory/base.pyi`:

```pyi
from typing import Generic, TypeVar

T = TypeVar("T")

class FactoryMetaClass(Generic[T], type): ...

class Factory(metaclass=FactoryMetaClass):
    class Meta: ...
```

```py
from factory.base import Factory

class Example(Factory):
    class Meta:  # ok
        model = dict

    model = Meta.model

    def __init__(self):
        self.Meta: int = 1

Factory.Meta  # error: [missing-attribute]

def f(factory: Example):
    reveal_type(factory.Meta)  # revealed: int
```

## Unrelated metaclass with the same name

```py
class FactoryMetaClass(type): ...

class Parent(metaclass=FactoryMetaClass):
    class Meta: ...

class Child(Parent):
    class Meta: ...  # error: [incompatible-attribute-override]
```
