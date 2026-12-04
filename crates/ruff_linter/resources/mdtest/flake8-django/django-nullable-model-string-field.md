# `django-nullable-model-string-field` (`DJ001`)

```toml
target-version = "py315"
lint.select = ["DJ001"]
```

## String fields

`null=True` is reported for each supported kind of string-based field.

```py
from django.db.models import Model as DjangoModel
from django.db import models
from django.db.models import CharField as SmthCharField

class IncorrectModel(models.Model):
    # snapshot: django-nullable-model-string-field
    charfield = models.CharField(max_length=255, null=True)
    # snapshot: django-nullable-model-string-field
    textfield = models.TextField(max_length=255, null=True)
    # snapshot: django-nullable-model-string-field
    slugfield = models.SlugField(max_length=255, null=True)
    # snapshot: django-nullable-model-string-field
    emailfield = models.EmailField(max_length=255, null=True)
    # snapshot: django-nullable-model-string-field
    filepathfield = models.FilePathField(max_length=255, null=True)
    # snapshot: django-nullable-model-string-field
    urlfield = models.URLField(max_length=255, null=True)
```

```snapshot
error[DJ001]: Avoid using `null=True` on string-based fields such as `CharField`
 --> src/mdtest_snippet.py:7:17
  |
7 |     charfield = models.CharField(max_length=255, null=True)
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[DJ001]: Avoid using `null=True` on string-based fields such as `TextField`
 --> src/mdtest_snippet.py:9:17
  |
9 |     textfield = models.TextField(max_length=255, null=True)
  |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[DJ001]: Avoid using `null=True` on string-based fields such as `SlugField`
  --> src/mdtest_snippet.py:11:17
   |
11 |     slugfield = models.SlugField(max_length=255, null=True)
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[DJ001]: Avoid using `null=True` on string-based fields such as `EmailField`
  --> src/mdtest_snippet.py:13:18
   |
13 |     emailfield = models.EmailField(max_length=255, null=True)
   |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[DJ001]: Avoid using `null=True` on string-based fields such as `FilePathField`
  --> src/mdtest_snippet.py:15:21
   |
15 |     filepathfield = models.FilePathField(max_length=255, null=True)
   |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[DJ001]: Avoid using `null=True` on string-based fields such as `URLField`
  --> src/mdtest_snippet.py:17:16
   |
17 |     urlfield = models.URLField(max_length=255, null=True)
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Field constructor aliases are recognized, including fields accessed through an aliased import.

```py
class IncorrectModelWithAlias(DjangoModel):
    # snapshot: django-nullable-model-string-field
    charfield = DjangoModel.CharField(max_length=255, null=True)
    # snapshot: django-nullable-model-string-field
    textfield = SmthCharField(max_length=255, null=True)
    # error: [django-nullable-model-string-field] "SlugField"
    slugfield = models.SlugField(max_length=255, null=True)
    # error: [django-nullable-model-string-field] "EmailField"
    emailfield = models.EmailField(max_length=255, null=True)
    # error: [django-nullable-model-string-field] "FilePathField"
    filepathfield = models.FilePathField(max_length=255, null=True)
    # error: [django-nullable-model-string-field] "URLField"
    urlfield = models.URLField(max_length=255, null=True)
```

```snapshot
error[DJ001]: Avoid using `null=True` on string-based fields such as `CharField`
  --> src/mdtest_snippet.py:20:17
   |
20 |     charfield = DjangoModel.CharField(max_length=255, null=True)
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[DJ001]: Avoid using `null=True` on string-based fields such as `CharField`
  --> src/mdtest_snippet.py:22:17
   |
22 |     textfield = SmthCharField(max_length=255, null=True)
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The check applies to field constructors even when the containing class has no model superclass.

```py
class IncorrectModelWithoutSuperclass:
    # error: [django-nullable-model-string-field] "CharField"
    charfield = DjangoModel.CharField(max_length=255, null=True)
    # error: [django-nullable-model-string-field] "CharField"
    textfield = SmthCharField(max_length=255, null=True)
    # error: [django-nullable-model-string-field] "SlugField"
    slugfield = models.SlugField(max_length=255, null=True)
    # error: [django-nullable-model-string-field] "EmailField"
    emailfield = models.EmailField(max_length=255, null=True)
    # error: [django-nullable-model-string-field] "FilePathField"
    filepathfield = models.FilePathField(max_length=255, null=True)
    # error: [django-nullable-model-string-field] "URLField"
    urlfield = models.URLField(max_length=255, null=True)
```

`null=False` is accepted. A nullable field is also accepted when both `blank=True` and `unique=True` are set.

```py
class CorrectModel(models.Model):  # ok
    charfield = models.CharField(max_length=255, null=False, blank=True)
    textfield = models.TextField(max_length=255, null=False, blank=True)
    slugfield = models.SlugField(max_length=255, null=False, blank=True)
    emailfield = models.EmailField(max_length=255, null=False, blank=True)
    filepathfield = models.FilePathField(max_length=255, null=False, blank=True)
    urlfield = models.URLField(max_length=255, null=False, blank=True)

    charfieldu = models.CharField(max_length=255, null=True, blank=True, unique=True)
    textfieldu = models.TextField(max_length=255, null=True, blank=True, unique=True)
    slugfieldu = models.SlugField(max_length=255, null=True, blank=True, unique=True)
    emailfieldu = models.EmailField(max_length=255, null=True, blank=True, unique=True)
    filepathfieldu = models.FilePathField(
        max_length=255, null=True, blank=True, unique=True
    )
    urlfieldu = models.URLField(max_length=255, null=True, blank=True, unique=True)
```

Annotated assignments are checked in the same way.

```py
class IncorrectModelWithSimpleAnnotations(models.Model):
    # snapshot: django-nullable-model-string-field
    charfield: models.CharField = models.CharField(max_length=255, null=True)
    # error: [django-nullable-model-string-field] "TextField"
    textfield: models.TextField = models.TextField(max_length=255, null=True)
    # error: [django-nullable-model-string-field] "SlugField"
    slugfield: models.SlugField = models.SlugField(max_length=255, null=True)
```

```snapshot
error[DJ001]: Avoid using `null=True` on string-based fields such as `CharField`
  --> src/mdtest_snippet.py:62:35
   |
62 |     charfield: models.CharField = models.CharField(max_length=255, null=True)
   |                                   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
