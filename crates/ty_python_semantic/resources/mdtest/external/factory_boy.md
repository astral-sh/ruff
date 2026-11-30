# factory_boy

```toml
[environment]
python-version = "3.13"
python-platform = "linux"

[project]
dependencies = ["factory-boy==3.3.3"]
```

## Nested configuration classes

factory_boy's metaclass removes `Meta` and `Params` from the class namespace. Each factory can
define its own configuration without inheriting from its parent's configuration classes.

```py
import factory

class Base(factory.Factory[dict[str, int]]):
    class Meta:
        abstract = True

    class Params:
        size = 1

class Child(Base):
    class Meta:
        model = dict

    class Params:
        size = 2

Base.Meta  # error: [missing-attribute]
Child.Params  # error: [missing-attribute]
```

## Subclasses of `FactoryMetaClass`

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
