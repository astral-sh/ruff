# `django-model-without-dunder-str` (`DJ008`)

```toml
target-version = "py315"
lint.select = ["DJ008"]
```

## Model string representations

A concrete model without `__str__` is reported.

```py
from django.db import models
from django.db.models import Model

# snapshot: django-model-without-dunder-str
class TestModel1(models.Model):
    new_field = models.CharField(max_length=10)

    class Meta:
        verbose_name = "test model"
        verbose_name_plural = "test models"

    @property
    def my_brand_new_property(self):
        return 1

    def my_beautiful_method(self):
        return 2
```

```snapshot
error[DJ008]: Model does not define `__str__` method
 --> src/mdtest_snippet.py:5:7
  |
5 | class TestModel1(models.Model):
  |       ^^^^^^^^^^
```

The same check applies to an imported `Model` base.

```py
# error: [django-model-without-dunder-str] "Model does not define `__str__` method"
class TestModel2(Model):
    new_field = models.CharField(max_length=10)

    class Meta:
        verbose_name = "test model"
        verbose_name_plural = "test models"

    @property
    def my_brand_new_property(self):
        return 1

    def my_beautiful_method(self):
        return 2
```

Setting `Meta.abstract = False` keeps a model concrete.

```py
# error: [django-model-without-dunder-str] "Model does not define `__str__` method"
class TestModel3(Model):
    new_field = models.CharField(max_length=10)

    class Meta:
        abstract = False

    @property
    def my_brand_new_property(self):
        return 1

    def my_beautiful_method(self):
        return 2
```

A model that defines `__str__` is accepted.

```py
class TestModel4(Model):  # ok
    new_field = models.CharField(max_length=10)

    class Meta:
        verbose_name = "test model"
        verbose_name_plural = "test models"

    def __str__(self):
        return self.new_field

    @property
    def my_brand_new_property(self):
        return 1

    def my_beautiful_method(self):
        return 2
```

A subclass can inherit `__str__` from its model base.

```py
class SubclassTestModel2(TestModel4):  # ok
    pass

```

A model with a qualified base is also accepted when it defines `__str__`.

```py
class TestModel5(models.Model):  # ok
    new_field = models.CharField(max_length=10)

    class Meta:
        verbose_name = "test model"
        verbose_name_plural = "test models"

    def __str__(self):
        return self.new_field

    @property
    def my_brand_new_property(self):
        return 1

    def my_beautiful_method(self):
        return 2
```

Abstract models do not need `__str__`, whether their base is qualified or imported.

```py
class AbstractTestModel1(models.Model):  # ok
    new_field = models.CharField(max_length=10)

    class Meta:
        abstract = True

    @property
    def my_brand_new_property(self):
        return 1

    def my_beautiful_method(self):
        return 2

class AbstractTestModel2(Model):  # ok
    new_field = models.CharField(max_length=10)

    class Meta:
        abstract = True

    @property
    def my_brand_new_property(self):
        return 1

    def my_beautiful_method(self):
        return 2
```

Abstract models may still define `__str__`.

```py
class AbstractTestModel3(Model):  # ok
    new_field = models.CharField(max_length=10)

    class Meta:
        abstract = True

    def __str__(self):
        return self.new_field

    @property
    def my_brand_new_property(self):
        return 1

    def my_beautiful_method(self):
        return 2

class AbstractTestModel4(models.Model):  # ok
    new_field = models.CharField(max_length=10)

    class Meta:
        abstract = True

    def __str__(self):
        return self.new_field

    @property
    def my_brand_new_property(self):
        return 1

    def my_beautiful_method(self):
        return 2
```

A model with `abstract = False` and its own `__str__` is accepted too.

```py
class AbstractTestModel5(models.Model):  # ok
    new_field = models.CharField(max_length=10)

    class Meta:
        abstract = False

    def __str__(self):
        return self.new_field

    @property
    def my_brand_new_property(self):
        return 1

    def my_beautiful_method(self):
        return 2
```

A subclass can define its own `__str__` method.

```py
class SubclassTestModel1(TestModel1):  # ok
    def __str__(self):
        return self.new_field
```

A subclass is reported when neither it nor its model base defines `__str__`.

```py
# error: [django-model-without-dunder-str] "Model does not define `__str__` method"
class SubclassTestModel3(TestModel1):
    pass
```

Annotated abstract flags are recognized, including when `Meta` subclasses `TypedModelMeta`.

```py
from typing import ClassVar
from django_stubs_ext.db.models import TypedModelMeta

class TypeAnnotatedAbstractModel1(models.Model):  # ok
    """Model with type-annotated abstract = True - should not trigger DJ008"""
    new_field = models.CharField(max_length=10)

    class Meta(TypedModelMeta):
        abstract: ClassVar[bool] = True
```

Both `ClassVar[bool]` and plain `bool` annotations are accepted on an abstract flag.

```py
class TypeAnnotatedAbstractModel2(models.Model):  # ok
    """Model with type-annotated abstract = True using regular Meta - should not trigger DJ008"""
    new_field = models.CharField(max_length=10)

    class Meta:
        abstract: ClassVar[bool] = True

class TypeAnnotatedAbstractModel3(models.Model):  # ok
    """Model with type-annotated abstract = True but without ClassVar - should not trigger DJ008"""
    new_field = models.CharField(max_length=10)

    class Meta:
        abstract: bool = True
```

An annotated `abstract = False` flag still describes a concrete model.

```py
# snapshot: django-model-without-dunder-str
class TypeAnnotatedNonAbstractModel(models.Model):
    """Model with type-annotated abstract = False - should trigger DJ008"""
    new_field = models.CharField(max_length=10)

    class Meta:
        abstract: ClassVar[bool] = False
```

```snapshot
error[DJ008]: Model does not define `__str__` method
   --> src/mdtest_snippet.py:180:7
    |
180 | class TypeAnnotatedNonAbstractModel(models.Model):
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

An annotated abstract model may define `__str__` as well.

```py
class TypeAnnotatedAbstractModelWithStr(models.Model):  # ok
    """Model with type-annotated abstract = True and __str__ method - should not trigger DJ008"""
    new_field = models.CharField(max_length=10)

    class Meta(TypedModelMeta):
        abstract: ClassVar[bool] = True

    def __str__(self):
        return self.new_field
```
