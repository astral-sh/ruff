# `bad-dunder-method-name` (`PLW3201`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLW3201"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Recognized and unknown names

Unknown or mistyped dunder methods are reported. Overrides and documented or configured special method names are accepted.

```py
from typing import override


class Apples:
    # snapshot: bad-dunder-method-name
    def _init_(self):  # [bad-dunder-name]
        pass

    # error: 9 [bad-dunder-method-name] "`__hello__`"
    def __hello__(self):  # [bad-dunder-name]
        print("hello")

    # error: 9 [bad-dunder-method-name] "`__init_`"
    def __init_(self):  # [bad-dunder-name]
        # author likely unintentionally misspelled the correct init dunder.
        pass

    # error: 9 [bad-dunder-method-name] "`_init_`"
    def _init_(self):  # [bad-dunder-name]
        # author likely unintentionally misspelled the correct init dunder.
        pass

    # error: 9 [bad-dunder-method-name] "`___neg__`"
    def ___neg__(self):  # [bad-dunder-name]
        # author likely accidentally added an additional `_`
        pass

    # error: 9 [bad-dunder-method-name] "`__inv__`"
    def __inv__(self):  # [bad-dunder-name]
        # author likely meant to call the invert dunder method
        pass

    @override
    def _ignore__(self):  # [bad-dunder-name]
        # overridden dunder methods should be ignored
        pass

    def hello(self):
        print("hello")

    def __init__(self):
        pass

    def init(self):
        # valid name even though someone could accidentally mean __init__
        pass

    def _protected_method(self):
        print("Protected")

    def __private_method(self):
        print("Private")

    @property
    def __doc__(self):
        return "Docstring"

    # Added in Python 3.12
    def __buffer__(self):
        return memoryview(b"")

    def __release_buffer__(self, buf):
        pass

    # Allow dunder methods recommended by attrs.
    def __attrs_post_init__(self):
        pass

    def __attrs_pre_init__(self):
        pass

    def __attrs_init__(self):
        pass

    # Allow __html__, used by Jinja2 and Django.
    def __html__(self):
        pass

    # Allow Python's __index__
    def __index__(self):
        pass

    # Allow _missing_, used by enum.Enum.
    @classmethod
    def _missing_(cls, value):
        pass

    # Allow anonymous functions.
    def _(self):
        pass

    # Allow custom dunder names (via setting).
    def __special_custom_magic__(self):
        pass

    @classmethod
    def __prepare__():
        pass

    def __mro_entries__(self, bases):
        pass

    # Removed with Python 3
    # snapshot: bad-dunder-method-name
    def __unicode__(self):
        pass
```

```snapshot
error[PLW3201]: Dunder method `_init_` has no special meaning in Python 3
 --> src/mdtest_snippet.py:6:9
  |
6 |     def _init_(self):  # [bad-dunder-name]
  |         ^^^^^^


error[PLW3201]: Dunder method `__unicode__` has no special meaning in Python 3
   --> src/mdtest_snippet.py:105:9
    |
105 |     def __unicode__(self):
    |         ^^^^^^^^^^^
```

A module-level function is not a method.

```py
def __foo_bar__():  # this is not checked by the [bad-dunder-name] rule
    ...
```
