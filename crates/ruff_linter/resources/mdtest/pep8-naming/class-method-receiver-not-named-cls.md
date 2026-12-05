# `class-method-receiver-not-named-cls` (`N804`)

```toml
target-version = "py315"
lint.select = ["N804"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

## Ignored-name configuration

First parameters of `__init_subclass__` and decorated class methods are renamed to `cls`. Ignoring the
method name does not suppress this receiver check.

```py
from abc import ABCMeta
```

<!-- fmt:off -->

```py
class Class:
    # snapshot: class-method-receiver-not-named-cls
    def __init_subclass__(self, default_name, **kwargs):
        ...

    @classmethod
    # snapshot: class-method-receiver-not-named-cls
    def badAllowed(self, x, /, other):
        ...

    @classmethod
    # error: [class-method-receiver-not-named-cls] "First argument of a class method should be named `cls`"
    def stillBad(self, x, /, other):
        ...
```

<!-- fmt:on -->

```snapshot
error[N804]: First argument of a class method should be named `cls`
 --> src/mdtest_snippet.py:4:27
  |
4 |     def __init_subclass__(self, default_name, **kwargs):
  |                           ^^^^
help: Rename `self` to `cls`
  |
3 |     # snapshot: class-method-receiver-not-named-cls
  -     def __init_subclass__(self, default_name, **kwargs):
4 +     def __init_subclass__(cls, default_name, **kwargs):
5 |         ...
  |
note: This is an unsafe fix and may change runtime behavior


error[N804]: First argument of a class method should be named `cls`
 --> src/mdtest_snippet.py:9:20
  |
9 |     def badAllowed(self, x, /, other):
  |                    ^^^^
help: Rename `self` to `cls`
   |
8  |     # snapshot: class-method-receiver-not-named-cls
   -     def badAllowed(self, x, /, other):
9  +     def badAllowed(cls, x, /, other):
10 |         ...
   |
note: This is an unsafe fix and may change runtime behavior
```

Methods on an `ABCMeta` subclass are treated as class methods as well.

```py
class MetaClass(ABCMeta):
    # snapshot: class-method-receiver-not-named-cls
    def badAllowed(self):
        pass

    # error: [class-method-receiver-not-named-cls] "First argument of a class method should be named `cls`"
    def stillBad(self):
        pass
```

```snapshot
error[N804]: First argument of a class method should be named `cls`
  --> src/mdtest_snippet.py:18:20
   |
18 |     def badAllowed(self):
   |                    ^^^^
help: Rename `self` to `cls`
   |
17 |     # snapshot: class-method-receiver-not-named-cls
   -     def badAllowed(self):
18 +     def badAllowed(cls):
19 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```
