# `too-many-parameters` (`PLR0913`)

```toml
target-version = "py315"
lint.select = ["PLR0913"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Default parameter limit

The default limit is five parameters. Names matching the dummy-variable pattern are excluded;
default values do not exempt parameters.

```py
# snapshot: too-many-parameters
def f(x, y, z, t, u, v, w, r):  # Too many arguments (8/5)
    pass


def f(x, y, z, t, u):  # OK
    pass


def f(x):  # OK
    pass


def f(x, y, z, _t, _u, _v, _w, r):  # OK (underscore-prefixed names are ignored
    pass


# snapshot: too-many-parameters
def f(x, y, z, u=1, v=1, r=1):  # Too many arguments (6/5)
    pass
```

```snapshot
error[PLR0913]: Too many parameters in function definition (8 > 5)
 --> src/mdtest_snippet.py:2:5
  |
2 | def f(x, y, z, t, u, v, w, r):  # Too many arguments (8/5)
  |     ^


error[PLR0913]: Too many parameters in function definition (6 > 5)
  --> src/mdtest_snippet.py:19:5
   |
19 | def f(x, y, z, u=1, v=1, r=1):  # Too many arguments (6/5)
   |     ^
```

Positional-only and keyword-only parameters count toward the same limit.

```py
def f(x=1, y=1, z=1):  # OK
    pass


# error: 5 [too-many-parameters] "Too many parameters in function definition (6 > 5)"
def f(x, y, z, /, u, v, w):  # Too many arguments (6/5)
    pass


# error: 5 [too-many-parameters] "Too many parameters in function definition (6 > 5)"
def f(x, y, z, *, u, v, w):  # Too many arguments (6/5)
    pass


# snapshot: too-many-parameters
def f(x, y, z, a, b, c, *, u, v, w):  # Too many arguments (9/5)
    pass
```

```snapshot
error[PLR0913]: Too many parameters in function definition (9 > 5)
  --> src/mdtest_snippet.py:36:5
   |
36 | def f(x, y, z, a, b, c, *, u, v, w):  # Too many arguments (9/5)
   |     ^
```

Overloaded and overridden definitions are exempt.

```py
from typing import override, overload


@override
def f(x, y, z, a, b, c, *, u, v, w):  # OK
    pass


@overload
def f(x, y, z, a, b, c, *, u, v, w):  # OK
    pass
```

For instance and class methods, the receiver is excluded.

```py
class C:
    # snapshot: too-many-parameters
    def f(self, y, z, a, b, c, *, u, v, w):  # Too many arguments (8/5)
        pass

    def f(self, y, z, a, b, c):  # OK
        pass

    @classmethod
    # error: 9 [too-many-parameters] "Too many parameters in function definition (8 > 5)"
    def f(cls, y, z, a, b, c, *, u, v, w):  # Too many arguments (8/5)
        pass

    @classmethod
    def f(cls, y, z, a, b, c):  # OK
        pass
```

```snapshot
error[PLR0913]: Too many parameters in function definition (8 > 5)
  --> src/mdtest_snippet.py:51:9
   |
51 |     def f(self, y, z, a, b, c, *, u, v, w):  # Too many arguments (8/5)
   |         ^
help: Consider adding `@typing.override` if changing the function signature would violate the Liskov Substitution Principle
```

Static methods do not receive an implicit receiver, so all their parameters count.

```py
class C:
    @staticmethod
    # error: 9 [too-many-parameters] "Too many parameters in function definition (8 > 5)"
    def f(y, z, a, b, c, *, u, v, w):  # Too many arguments (8/5)
        pass

    @staticmethod
    # snapshot: too-many-parameters
    def f(y, z, a, b, c, d):
        pass

    @staticmethod
    def f(y, z, a, b, c):  # OK
        pass
```

```snapshot
error[PLR0913]: Too many parameters in function definition (6 > 5)
  --> src/mdtest_snippet.py:73:9
   |
73 |     def f(y, z, a, b, c, d):
   |         ^
help: Consider adding `@typing.override` if changing the function signature would violate the Liskov Substitution Principle
```

`__new__` excludes its class receiver even though it is implicitly a static method.

```py
class Foo:
    # `__new__` counts args like a classmethod
    # even though it is an implicit staticmethod
    def __new__(cls, a, b, c, d, e):  # Ok
        ...
```
