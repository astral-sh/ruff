# `unexpected-special-method-signature` (`PLE0302`)

```toml
target-version = "py315"
lint.select = ["PLE0302"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Special method parameter counts

Ruff reports a required extra argument on `__bool__`, while an optional extra argument is accepted.
A missing receiver is outside this check.

```py
class TestClass:
    def __bool__(self): ...

    # snapshot: unexpected-special-method-signature
    def __bool__(self, x):  # too many mandatory args
        ...

    def __bool__(self, x=1):  # additional optional args OK
        ...

    def __bool__():  # ignored; should be caught by E0211/N805
        ...
```

```snapshot
error[PLE0302]: The special method `__bool__` expects 1 parameter, 2 were given
 --> src/mdtest_snippet.py:5:9
  |
5 |     def __bool__(self, x):  # too many mandatory args
  |         ^^^^^^^^
```

For a static `__bool__`, the expected count excludes the implicit receiver.

```py
class TestClass:
    @staticmethod
    def __bool__(): ...

    @staticmethod
    # snapshot: unexpected-special-method-signature
    def __bool__(x):  # too many mandatory args
        ...

    @staticmethod
    def __bool__(x=1):  # additional optional args OK
        ...
```

```snapshot
error[PLE0302]: The special method `__bool__` expects 0 parameters, 1 was given
  --> src/mdtest_snippet.py:19:9
   |
19 |     def __bool__(x):  # too many mandatory args
   |         ^^^^^^^^
```

`__eq__` expects an instance and one other positional parameter; missing or extra mandatory
parameters are reported.

```py
class TestClass:
    def __eq__(self, other):  # multiple args
        ...

    def __eq__(self, other=1):  # expected arg is optional
        ...

    # snapshot: unexpected-special-method-signature
    def __eq__(self):  # too few mandatory args
        ...

    # snapshot: unexpected-special-method-signature
    def __eq__(self, other, other_other):  # too many mandatory args
        ...
```

```snapshot
error[PLE0302]: The special method `__eq__` expects 2 parameters, 1 was given
  --> src/mdtest_snippet.py:33:9
   |
33 |     def __eq__(self):  # too few mandatory args
   |         ^^^^^^


error[PLE0302]: The special method `__eq__` expects 2 parameters, 3 were given
  --> src/mdtest_snippet.py:37:9
   |
37 |     def __eq__(self, other, other_other):  # too many mandatory args
   |         ^^^^^^
```

`__round__` permits one or two positional parameters including the receiver; an extra optional
argument can still exceed that range.

```py
class TestClass:
    def __round__(self):  # allow zero additional args
        ...

    def __round__(self, x):  # allow one additional args
        ...

    # snapshot: unexpected-special-method-signature
    def __round__(self, x, y):  # disallow 2 args
        ...

    # snapshot: unexpected-special-method-signature
    def __round__(self, x, y, z=2):  # disallow 3 args even when one is optional
        ...
```

```snapshot
error[PLE0302]: The special method `__round__` expects between 1 and 2 parameters, 3 were given
  --> src/mdtest_snippet.py:47:9
   |
47 |     def __round__(self, x, y):  # disallow 2 args
   |         ^^^^^^^^^


error[PLE0302]: The special method `__round__` expects between 1 and 2 parameters, 4 were given
  --> src/mdtest_snippet.py:51:9
   |
51 |     def __round__(self, x, y, z=2):  # disallow 3 args even when one is optional
   |         ^^^^^^^^^
```

Variadic arguments are accepted when the explicitly declared parameters fit the expected signature,
but they do not excuse extra explicit parameters.

```py
class TestClass:
    def __eq__(self, *args):  # ignore *args
        ...

    def __eq__(self, x, *args):  # extra *args is ok
        ...

    # error: 9 [unexpected-special-method-signature] "The special method `__eq__` expects 2 parameters, 3 were given"
    def __eq__(self, x, y, *args):  # too many args with *args
        ...

    def __round__(self, *args):  # allow zero additional args
        ...

    def __round__(self, x, *args):  # allow one additional args
        ...

    # error: 9 [unexpected-special-method-signature] "The special method `__round__` expects between 1 and 2 parameters, 3 were given"
    def __round__(self, x, y, *args):  # disallow 2 args
        ...
```

Keyword variadics, positional-only arguments, and optional keyword-only arguments are accepted in
these signatures.

```py
class TestClass:
    def __eq__(self, **kwargs):  # ignore **kwargs
        ...

    def __eq__(self, /, other=42):  # support positional-only args
        ...

    def __eq__(self, *, other=42):  # ignore keyword-only args
        ...
```

Python 2-only method names are not treated as special methods here
([#16217](https://github.com/astral-sh/ruff/issues/16217)).

```py
class TestClass:
    def __cmp__(
        self,
    ):  # #16217 assert non-special method is skipped, expects 2 parameters
        ...

    def __div__(
        self,
    ):  # #16217 assert non-special method is skipped, expects 2 parameters
        ...

    def __nonzero__(
        self, x
    ):  # #16217 assert non-special method is skipped, expects 1 parameter
        ...

    def __unicode__(
        self, x
    ):  # #16217 assert non-special method is skipped, expects 1 parameter
        ...
```

Current special methods are checked against their expected counts.

```py
class TestClass:
    # snapshot: unexpected-special-method-signature
    def __next__(
        self, x
    ):  # #16217 assert special method is linted, expects 1 parameter
        ...

    # snapshot: unexpected-special-method-signature
    def __buffer__(
        self,
    ):  # #16217 assert special method is linted, expects 2 parameters
        ...

    # error: 9 [unexpected-special-method-signature] "The special method `__class_getitem__` expects 2 parameters, 1 was given"
    def __class_getitem__(
        self,
    ):  # #16217 assert special method is linted, expects 2 parameters
        ...

    # error: 9 [unexpected-special-method-signature] "The special method `__mro_entries__` expects 2 parameters, 1 was given"
    def __mro_entries__(
        self,
    ):  # #16217 assert special method is linted, expects 2 parameters
        ...

    # error: 9 [unexpected-special-method-signature] "The special method `__release_buffer__` expects 2 parameters, 1 was given"
    def __release_buffer__(
        self,
    ):  # #16217 assert special method is linted, expects 2 parameters
        ...

    # error: 9 [unexpected-special-method-signature] "The special method `__subclasshook__` expects 2 parameters, 1 was given"
    def __subclasshook__(
        self,
    ):  # #16217 assert special method is linted, expects 2 parameters
        ...
```

```snapshot
error[PLE0302]: The special method `__next__` expects 1 parameter, 2 were given
   --> src/mdtest_snippet.py:104:9
    |
104 |     def __next__(
    |         ^^^^^^^^


error[PLE0302]: The special method `__buffer__` expects 2 parameters, 1 was given
   --> src/mdtest_snippet.py:110:9
    |
110 |     def __buffer__(
    |         ^^^^^^^^^^
```

Positional-only parameters also contribute to the count for item and attribute assignment methods.

```py
class TestClass:
    # snapshot: unexpected-special-method-signature
    def __setattr__(
        self, /, name
    ):  # #16217 assert positional-only special method is linted, expects 3 parameters
        ...

    # snapshot: unexpected-special-method-signature
    def __setitem__(
        self, key, /, value, extra_value
    ):  # #16217 assert positional-only special method is linted, expects 3 parameters
        ...
```

```snapshot
error[PLE0302]: The special method `__setattr__` expects 3 parameters, 2 were given
   --> src/mdtest_snippet.py:140:9
    |
140 |     def __setattr__(
    |         ^^^^^^^^^^^


error[PLE0302]: The special method `__setitem__` expects 3 parameters, 4 were given
   --> src/mdtest_snippet.py:146:9
    |
146 |     def __setitem__(
    |         ^^^^^^^^^^^
```
