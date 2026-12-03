# `too-many-positional-parameters` (`PLR0917`)

```toml
target-version = "py315"
lint.select = ["PLR0917"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Default positional limit

At most five non-dummy positional parameters are accepted by default. Keyword-only parameters do not
count.

```py
# snapshot: too-many-positional-parameters
def f(x, y, z, t, u, v, w, r):  # Too many positional arguments (8 > 5)
    pass


def f(x):  # OK
    pass


def f(x, y, z, _t, _u, _v, _w, r):  # OK (underscore-prefixed names are ignored
    pass


def f(x, y, z, *, u=1, v=1, r=1):  # OK
    pass


def f(x=1, y=1, z=1):  # OK
    pass
```

```snapshot
error[PLR0917]: Too many positional parameters (8 > 5)
 --> src/mdtest_snippet.py:2:5
  |
2 | def f(x, y, z, t, u, v, w, r):  # Too many positional arguments (8 > 5)
  |     ^
```

Positional-only parameters and positional parameters before `*` still count.

```py
# snapshot: too-many-positional-parameters
def f(x, y, z, /, u, v, w):  # Too many positional arguments (6 > 5)
    pass


def f(x, y, z, *, u, v, w):  # OK
    pass


# snapshot: too-many-positional-parameters
def f(x, y, z, a, b, c, *, u, v, w):  # Too many positional arguments (6 > 5)
    pass
```

```snapshot
error[PLR0917]: Too many positional parameters (6 > 5)
  --> src/mdtest_snippet.py:21:5
   |
21 | def f(x, y, z, /, u, v, w):  # Too many positional arguments (6 > 5)
   |     ^


error[PLR0917]: Too many positional parameters (6 > 5)
  --> src/mdtest_snippet.py:30:5
   |
30 | def f(x, y, z, a, b, c, *, u, v, w):  # Too many positional arguments (6 > 5)
   |     ^
```

An instance method excludes its first receiver parameter, regardless of its spelling.

```py
class C:
    def f(self, a, b, c, d, e):  # OK
        pass

    def f(self, /, a, b, c, d, e):  # OK
        pass

    def f(weird_self_name, a, b, c, d, e):  # OK
        pass

    # snapshot: too-many-positional-parameters
    def f(self, a, b, c, d, e, g):  # Too many positional arguments (6 > 5)
        pass
```

```snapshot
error[PLR0917]: Too many positional parameters (6 > 5)
  --> src/mdtest_snippet.py:43:9
   |
43 |     def f(self, a, b, c, d, e, g):  # Too many positional arguments (6 > 5)
   |         ^
help: Consider adding `@typing.override` if changing the function signature would violate the Liskov Substitution Principle
```

A static method does not exclude a receiver. Class methods and definitions without ordinary
positional parameters are accepted here.

```py
class C:
    @staticmethod
    # snapshot: too-many-positional-parameters
    def f(self, a, b, c, d, e):  # Too many positional arguments (6 > 5)
        pass

    @classmethod
    def f(cls, a, b, c, d, e):  # OK
        pass

    def f(*, self, a, b, c, d, e):  # OK
        pass

    def f(self=1, a=1, b=1, c=1, d=1, e=1):  # OK
        pass

    def f():  # OK
        pass
```

```snapshot
error[PLR0917]: Too many positional parameters (6 > 5)
  --> src/mdtest_snippet.py:48:9
   |
48 |     def f(self, a, b, c, d, e):  # Too many positional arguments (6 > 5)
   |         ^
help: Consider adding `@typing.override` if changing the function signature would violate the Liskov Substitution Principle
```

`__new__` excludes the class receiver even though it is implicitly static.

```py
class Foo:
    # `__new__` counts args like a classmethod
    # even though it is an implicit staticmethod
    def __new__(cls, a, b, c, d, e):  # Ok
        ...
```

## Configured positional limit

```toml
target-version = "py315"
lint.select = ["PLR0917"]
lint.pylint.max-positional-args = 4
```

With the positional limit set to four, all seven parameters count, including names beginning with
`skip_`.

```py
# snapshot: too-many-positional-parameters
def f(w, x, y, z, skip_t, skip_u, skip_v):
    pass
```

```snapshot
error[PLR0917]: Too many positional parameters (7 > 4)
 --> src/mdtest_snippet.py:2:5
  |
2 | def f(w, x, y, z, skip_t, skip_u, skip_v):
  |     ^
```

The same count applies when none of the names suggests a dummy argument.

```py
# error: 5 [too-many-positional-parameters] "Too many positional parameters (7 > 4)"
def f(w, x, y, z, t, u, v):
    pass
```
