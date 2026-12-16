# `django-non-leading-receiver-decorator` (`DJ013`)

```toml
target-version = "py315"
lint.select = ["DJ013"]
```

## Receiver decorators

The `@receiver` decorator can lead the decorator list.

```py
from django.db.models.signals import pre_save
from django.dispatch import receiver
from myapp.models import MyModel

test_decorator = lambda func: lambda *args, **kwargs: func(*args, **kwargs)

@receiver(pre_save, sender=MyModel)
@test_decorator
def correct_pre_save_handler():  # ok
    pass
```

A receiver beneath another decorator is reported.

```py
@test_decorator
# snapshot: django-non-leading-receiver-decorator
@receiver(pre_save, sender=MyModel)
def incorrect_pre_save_handler():
    pass
```

```snapshot
error[DJ013]: `@receiver` decorator must be on top of all the other decorators
  --> src/mdtest_snippet.py:13:1
   |
13 | @receiver(pre_save, sender=MyModel)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Multiple receiver decorators may appear together at the top, with or without another decorator below them.

```py
@receiver(pre_save, sender=MyModel)
@receiver(pre_save, sender=MyModel)
@test_decorator
def correct_multiple():  # ok
    pass

@receiver(pre_save, sender=MyModel)
@receiver(pre_save, sender=MyModel)
def correct_multiple():  # ok
    pass
```

A receiver that follows an intervening decorator is reported.

```py
@receiver(pre_save, sender=MyModel)
@test_decorator
# error: [django-non-leading-receiver-decorator] "`@receiver` decorator must be on top of all the other decorators"
@receiver(pre_save, sender=MyModel)
def incorrect_multiple():
    pass
```
