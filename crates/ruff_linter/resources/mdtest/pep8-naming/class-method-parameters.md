# Class method parameters (`N803`, `N804`)

```toml
target-version = "py315"
lint.select = ["N803", "N804"]
```

## The first parameter

We check two things independently. A parameter name can be lowercase and still be the wrong
name for a class method's receiver.

An instance method doesn't need a parameter called `cls`. A class method does, even when the
first parameter is positional-only. Python also treats `__init_subclass__` as a class method
without an explicit decorator.

```py
class Class:
    def bad_method(this):
        pass

    if False:

        def extra_bad_method(this):
            pass

    def good_method(self):
        pass

    @classmethod
    def class_method(cls):
        pass

    @staticmethod
    def static_method(x):
        return x

    def __init__(self): ...

    def __new__(cls, *args, **kwargs): ...

    # snapshot: class-method-receiver-not-named-cls
    def __init_subclass__(self, default_name, **kwargs): ...

    @classmethod
    def class_method_with_positional_only_argument(cls, x, /, other): ...

    @classmethod
    # snapshot: class-method-receiver-not-named-cls
    def bad_class_method_with_positional_only_argument(self, x, /, other): ...
```

```snapshot
error[N804]: First argument of a class method should be named `cls`
  --> src/mdtest_snippet.py:26:27
   |
26 |     def __init_subclass__(self, default_name, **kwargs): ...
   |                           ^^^^
help: Rename `self` to `cls`
   |
25 |     # snapshot: class-method-receiver-not-named-cls
   -     def __init_subclass__(self, default_name, **kwargs): ...
26 +     def __init_subclass__(cls, default_name, **kwargs): ...
27 |
   |
note: This is an unsafe fix and may change runtime behavior

error[N804]: First argument of a class method should be named `cls`
  --> src/mdtest_snippet.py:33:56
   |
33 |     def bad_class_method_with_positional_only_argument(self, x, /, other): ...
   |                                                        ^^^^
help: Rename `self` to `cls`
   |
32 |     # snapshot: class-method-receiver-not-named-cls
   -     def bad_class_method_with_positional_only_argument(self, x, /, other): ...
33 +     def bad_class_method_with_positional_only_argument(cls, x, /, other): ...
   |
note: This is an unsafe fix and may change runtime behavior
```

## Metaclasses

In a metaclass, the first parameter of an ordinary method receives a class. A static method
still has no implicit receiver.

```py
from abc import ABCMeta


class MetaClass(ABCMeta):
    # snapshot: class-method-receiver-not-named-cls
    def bad_method(self):
        pass

    def good_method(cls):
        pass

    @staticmethod
    def static_method(not_cls) -> bool:
        return False
```

```snapshot
error[N804]: First argument of a class method should be named `cls`
 --> src/mdtest_snippet.py:6:20
  |
6 |     def bad_method(self):
  |                    ^^^^
help: Rename `self` to `cls`
  |
5 |     # snapshot: class-method-receiver-not-named-cls
  -     def bad_method(self):
6 +     def bad_method(cls):
7 |         pass
  |
note: This is an unsafe fix and may change runtime behavior
```

Renaming the receiver would introduce a duplicate parameter if another parameter is already
named `cls`. This applies to every kind of parameter, including `*cls` and `**cls`.

```py
class ClsInArgsClass(ABCMeta):
    # snapshot: class-method-receiver-not-named-cls
    def cls_as_argument(this, cls):
        pass

    # snapshot: class-method-receiver-not-named-cls
    def cls_as_pos_only_argument(this, cls, /):
        pass

    # snapshot: class-method-receiver-not-named-cls
    def cls_as_kw_only_argument(this, *, cls):
        pass

    # snapshot: class-method-receiver-not-named-cls
    def cls_as_varargs(this, *cls):
        pass

    # snapshot: class-method-receiver-not-named-cls
    def cls_as_kwargs(this, **cls):
        pass
```

```snapshot
error[N804]: First argument of a class method should be named `cls`
  --> src/mdtest_snippet.py:17:25
   |
17 |     def cls_as_argument(this, cls):
   |                         ^^^^
help: Rename `this` to `cls`

error[N804]: First argument of a class method should be named `cls`
  --> src/mdtest_snippet.py:21:34
   |
21 |     def cls_as_pos_only_argument(this, cls, /):
   |                                  ^^^^
help: Rename `this` to `cls`

error[N804]: First argument of a class method should be named `cls`
  --> src/mdtest_snippet.py:25:33
   |
25 |     def cls_as_kw_only_argument(this, *, cls):
   |                                 ^^^^
help: Rename `this` to `cls`

error[N804]: First argument of a class method should be named `cls`
  --> src/mdtest_snippet.py:29:24
   |
29 |     def cls_as_varargs(this, *cls):
   |                        ^^^^
help: Rename `this` to `cls`

error[N804]: First argument of a class method should be named `cls`
  --> src/mdtest_snippet.py:33:23
   |
33 |     def cls_as_kwargs(this, **cls):
   |                       ^^^^
help: Rename `this` to `cls`
```

We rename uses of the receiver in the body too, including assignments to it.

```py
class RenamingInMethodBodyClass(ABCMeta):
    # snapshot: class-method-receiver-not-named-cls
    def bad_method(this):
        this = this
        this

    # snapshot: class-method-receiver-not-named-cls
    def bad_method(this):
        self = this
```

```snapshot
error[N804]: First argument of a class method should be named `cls`
  --> src/mdtest_snippet.py:37:20
   |
37 |     def bad_method(this):
   |                    ^^^^
help: Rename `this` to `cls`
   |
36 |     # snapshot: class-method-receiver-not-named-cls
   -     def bad_method(this):
   -         this = this
   -         this
37 +     def bad_method(cls):
38 +         cls = cls
39 +         cls
40 |
   |
note: This is an unsafe fix and may change runtime behavior

error[N804]: First argument of a class method should be named `cls`
  --> src/mdtest_snippet.py:42:20
   |
42 |     def bad_method(this):
   |                    ^^^^
help: Rename `this` to `cls`
   |
41 |     # snapshot: class-method-receiver-not-named-cls
   -     def bad_method(this):
   -         self = this
42 +     def bad_method(cls):
43 +         self = cls
   |
note: This is an unsafe fix and may change runtime behavior
```

## Ordinary functions and computed bases

A module-level function has no receiver. When we see a call like `type(foo)` in the list of
bases, we can't tell whether `Bar` is a metaclass, so we leave `self` alone.

```py
def func(x):
    return x


foo = {}


class Bar(type(foo)):
    def foo_method(self):
        pass
```

## A local named `cls`

The receiver should be named `cls`, but we can't offer a rename when the method
[already binds that name](https://github.com/astral-sh/ruff/issues/18459).

```py
class Example:
    @classmethod
    # snapshot: class-method-receiver-not-named-cls
    def function(this):
        cls = 1234
```

```snapshot
error[N804]: First argument of a class method should be named `cls`
 --> src/mdtest_snippet.py:4:18
  |
4 |     def function(this):
  |                  ^^^^
help: Rename `this` to `cls`
```
