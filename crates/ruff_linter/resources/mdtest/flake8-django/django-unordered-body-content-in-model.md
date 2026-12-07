# `django-unordered-body-content-in-model` (`DJ012`)

```toml
target-version = "py315"
lint.select = ["DJ012"]
```

## Model member order

An ordinary attribute can follow `__str__`; it is not treated as a model field.

```py
from django.db import models
from django.db.models import Model

class StrBeforeRandomField(models.Model):  # ok
    """Model with `__str__` before a random property."""

    class Meta:
        verbose_name = "test"
        verbose_name_plural = "tests"

    def __str__(self):
        return ""

    random_property = "foo"
```

A model field belongs before `Meta`.

```py
class StrBeforeFieldModel(models.Model):
    """Model with `__str__` before fields."""

    class Meta:
        verbose_name = "test"
        verbose_name_plural = "tests"

    def __str__(self):
        return "foobar"

    # snapshot: django-unordered-body-content-in-model
    first_name = models.CharField(max_length=32)
```

```snapshot
error[DJ012]: Order of model's inner classes, methods, and fields does not follow the Django Style Guide: field declaration should come before `Meta` class
  --> src/mdtest_snippet.py:26:5
   |
26 |     first_name = models.CharField(max_length=32)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

A model field also belongs before the manager declaration.

```py
class ManagerBeforeField(models.Model):
    """Model with manager before fields."""

    objects = "manager"

    class Meta:
        verbose_name = "test"
        verbose_name_plural = "tests"

    def __str__(self):
        return "foobar"

    # snapshot: django-unordered-body-content-in-model
    first_name = models.CharField(max_length=32)
```

```snapshot
error[DJ012]: Order of model's inner classes, methods, and fields does not follow the Django Style Guide: field declaration should come before manager declaration
  --> src/mdtest_snippet.py:40:5
   |
40 |     first_name = models.CharField(max_length=32)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The `__str__` magic method belongs before custom methods.

```py
class CustomMethodBeforeStr(models.Model):
    """Model with a custom method before `__str__`."""

    class Meta:
        verbose_name = "test"
        verbose_name_plural = "tests"

    def my_method(self):
        pass

    # snapshot: django-unordered-body-content-in-model
    def __str__(self):
        return "foobar"
```

```snapshot
error[DJ012]: Order of model's inner classes, methods, and fields does not follow the Django Style Guide: Magic method should come before custom method
  --> src/mdtest_snippet.py:52:5
   |
52 | /     def __str__(self):
53 | |         return "foobar"
   | |_______________________^
```

`save` belongs before `get_absolute_url`.

```py
class GetAbsoluteUrlBeforeSave(Model):
    """Model with `get_absolute_url` method before `save` method.

    Subclass this directly using the `Model` class.
    """

    def get_absolute_url(self):
        pass

    # snapshot: django-unordered-body-content-in-model
    def save(self):
        pass
```

```snapshot
error[DJ012]: Order of model's inner classes, methods, and fields does not follow the Django Style Guide: `save` method should come before `get_absolute_url` method
  --> src/mdtest_snippet.py:64:5
   |
64 | /     def save(self):
65 | |         pass
   | |____________^
```

A class constant after `__str__` is not treated as a model field.

```py
class ConstantsAreNotFields(models.Model):  # ok
    """Model with an assignment to a constant after `__str__`."""

    first_name = models.CharField(max_length=32)

    class Meta:
        verbose_name = "test"
        verbose_name_plural = "tests"

    def __str__(self):
        pass

    MY_CONSTANT = id(1)
```

A model with fields, manager, `Meta`, magic methods, and custom methods in order is accepted.

```py
class PerfectlyFine(models.Model):  # ok
    """Model which has everything in perfect order."""

    first_name = models.CharField(max_length=32)
    last_name = models.CharField(max_length=32)
    objects = "manager"

    class Meta:
        verbose_name = "test"
        verbose_name_plural = "tests"

    def __str__(self):
        return "Perfectly fine!"

    def save(self, **kwargs):
        super(PerfectlyFine, self).save(**kwargs)

    def get_absolute_url(self):
        return "http://%s" % self

    def my_method(self):
        pass

    @property
    def random_property(self):
        return "%s" % self
```

Consecutive misplaced fields produce one diagnostic for the first field in a run. A later field after a method is reported separately.

```py
class MultipleConsecutiveFields(models.Model):
    """Model that contains multiple out-of-order field definitions in a row."""


    class Meta:
        verbose_name = "test"

    # error: [django-unordered-body-content-in-model] "field declaration should come before `Meta` class"
    first_name = models.CharField(max_length=32)
    last_name = models.CharField(max_length=32)

    def get_absolute_url(self):
        pass

    # error: [django-unordered-body-content-in-model] "field declaration should come before `Meta` class"
    middle_name = models.CharField(max_length=32)
```

The same ordering rules apply to a subclass of a model.

```py
class BaseModel(models.Model):
    pass

class StrBeforeFieldInheritedModel(BaseModel):
    """Model with `__str__` before fields."""

    class Meta:
        verbose_name = "test"
        verbose_name_plural = "tests"

    def __str__(self):
        return "foobar"

    # error: [django-unordered-body-content-in-model] "field declaration should come before `Meta` class"
    first_name = models.CharField(max_length=32)
```

Other magic methods, such as `__init__`, can precede `save` ([#13892](https://github.com/astral-sh/ruff/issues/13892)).

```py
class DunderMethodOtherThanStrBeforeSave(models.Model):  # ok
    name = models.CharField()

    def __init__(self, *args, **kwargs): ...

    def save(*args, **kwargs): ...
```
