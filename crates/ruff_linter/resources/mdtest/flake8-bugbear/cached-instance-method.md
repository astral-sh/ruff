# `cached-instance-method` (`B019`)

```toml
target-version = "py315"
lint.select = ["B019"]
```

## Cached methods

Caching a normal function, class method, static method, or cached property is accepted. Caching an instance method can retain instances and is reported.

```py
import functools
from functools import cache, cached_property, lru_cache


def some_other_cache(): ...
```

A decorated module function does not retain an instance.

```py
@functools.cache
def compute_func(self, y): ...
```

A user-defined decorator is unrelated, and class methods, static methods, and cached properties are permitted.

```py
class Foo:
    def __init__(self, x):
        self.x = x

    def compute_method(self, y): ...

    @some_other_cache
    def user_cached_instance_method(self, y): ...

    @classmethod
    @functools.cache
    def cached_classmethod(cls, y): ...

    @classmethod
    @cache
    def other_cached_classmethod(cls, y): ...

    @classmethod
    @functools.lru_cache
    def lru_cached_classmethod(cls, y): ...

    @classmethod
    @lru_cache
    def other_lru_cached_classmethod(cls, y): ...

    @staticmethod
    @functools.cache
    def cached_staticmethod(y): ...

    @staticmethod
    @cache
    def other_cached_staticmethod(y): ...

    @staticmethod
    @functools.lru_cache
    def lru_cached_staticmethod(y): ...

    @staticmethod
    @lru_cache
    def other_lru_cached_staticmethod(y): ...

    @functools.cached_property
    def some_cached_property(self): ...

    @cached_property
    def some_other_cached_property(self): ...
```

Both bare and called forms of `cache` and `lru_cache` are reported on instance methods, whether imported directly or accessed through `functools`.

```py
class Foo:
    # Remaining methods should emit B019
    @functools.cache  # snapshot: cached-instance-method
    def cached_instance_method(self, y): ...

    @cache  # error: 5 [cached-instance-method] "Use of `functools.lru_cache` or `functools.cache` on methods can lead to memory leaks"
    def another_cached_instance_method(self, y): ...

    @functools.cache()  # error: 5 [cached-instance-method] "Use of `functools.lru_cache` or `functools.cache` on methods can lead to memory leaks"
    def called_cached_instance_method(self, y): ...

    @cache()  # snapshot: cached-instance-method
    def another_called_cached_instance_method(self, y): ...
```

```snapshot
error[B019]: Use of `functools.lru_cache` or `functools.cache` on methods can lead to memory leaks
  --> src/mdtest_snippet.py:56:5
   |
56 |     @functools.cache  # snapshot: cached-instance-method
   |     ^^^^^^^^^^^^^^^^


error[B019]: Use of `functools.lru_cache` or `functools.cache` on methods can lead to memory leaks
  --> src/mdtest_snippet.py:65:5
   |
65 |     @cache()  # snapshot: cached-instance-method
   |     ^^^^^^^^
```

```py
class Foo:
    @functools.lru_cache  # error: 5 [cached-instance-method] "Use of `functools.lru_cache` or `functools.cache` on methods can lead to memory leaks"
    def lru_cached_instance_method(self, y): ...

    @lru_cache  # snapshot: cached-instance-method
    def another_lru_cached_instance_method(self, y): ...

    @functools.lru_cache()  # snapshot: cached-instance-method
    def called_lru_cached_instance_method(self, y): ...

    @lru_cache()  # error: 5 [cached-instance-method] "Use of `functools.lru_cache` or `functools.cache` on methods can lead to memory leaks"
    def another_called_lru_cached_instance_method(self, y): ...
```

```snapshot
error[B019]: Use of `functools.lru_cache` or `functools.cache` on methods can lead to memory leaks
  --> src/mdtest_snippet.py:71:5
   |
71 |     @lru_cache  # snapshot: cached-instance-method
   |     ^^^^^^^^^^


error[B019]: Use of `functools.lru_cache` or `functools.cache` on methods can lead to memory leaks
  --> src/mdtest_snippet.py:74:5
   |
74 |     @functools.lru_cache()  # snapshot: cached-instance-method
   |     ^^^^^^^^^^^^^^^^^^^^^^
```

Enum instance methods are exempt, while an instance method on a metaclass is still checked.

```py
import enum


class Foo(enum.Enum):
    ONE = enum.auto()
    TWO = enum.auto()

    @functools.cache
    def bar(self, arg: str) -> str:
        return f"{self} - {arg}"


class Metaclass(type):
    @functools.lru_cache  # error: 5 [cached-instance-method] "Use of `functools.lru_cache` or `functools.cache` on methods can lead to memory leaks"
    def lru_cached_instance_method_on_metaclass(cls, x: int): ...
```
