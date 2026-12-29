# Django REST framework

```toml
[environment]
python-version = "3.13"
python-platform = "linux"

[project]
dependencies = ["django-stubs==6.1.3", "djangorestframework-stubs==3.18.2"]
```

## Model serializers

Like a Django model form, a `ModelSerializer` subclass can replace its parent's `Meta` configuration
without inheriting from it.

```py
from django.db import models
from rest_framework import serializers

class Book(models.Model):
    title = models.CharField(max_length=200)

class BookSerializer(serializers.ModelSerializer[Book]):
    class Meta:  # ok
        model = Book
        fields = ("id", "title")

    class Other: ...
```

This also applies when the parent is a user-defined serializer.

```py
class SummarySerializer(BookSerializer):
    class Meta:  # ok
        model = Book
        fields = ("title",)

    class Other: ...  # error: [incompatible-attribute-override]
```

An unrelated class named `ModelSerializer` has no special treatment.

```py
class ModelSerializer:
    class Meta: ...

class Unrelated(ModelSerializer):
    class Meta: ...  # error: [incompatible-attribute-override]
```
