# `bad-staticmethod-parameter` (`PLW0211`)

```toml
target-version = "py315"
lint.select = ["PLW0211"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Static method parameters

A static method has no implicit instance argument, so Ruff reports a first parameter named `self`.

```py
class Wolf:
    @staticmethod
    # snapshot: bad-staticmethod-parameter
    def eat(self):
        pass
```

```snapshot
error[PLW0211]: First parameter of a static method should not be named `self`
 --> src/mdtest_snippet.py:4:13
  |
4 |     def eat(self):
  |             ^^^^
```

Another first parameter name is accepted.

```py
class Wolf:
    @staticmethod
    def eat(sheep):
        pass
```

`cls` is also reported for a static method. Ordinary instance and class methods can use their
conventional receiver names.

```py
class Sheep:
    @staticmethod
    # snapshot: bad-staticmethod-parameter
    def eat(cls, x, y, z):
        pass

    @staticmethod
    # error: 15 [bad-staticmethod-parameter] "First parameter of a static method should not be named `self`"
    def sleep(self, x, y, z):
        pass

    def grow(self, x, y, z):
        pass

    @classmethod
    def graze(cls, x, y, z):
        pass
```

```snapshot
error[PLW0211]: First parameter of a static method should not be named `cls`
  --> src/mdtest_snippet.py:13:13
   |
13 |     def eat(cls, x, y, z):
   |             ^^^
```

A later parameter named `self` or `cls` is accepted; only the first parameter is checked.

```py
class Foo:
    @staticmethod
    def eat(x, self, z):
        pass

    @staticmethod
    def sleep(x, cls, z):
        pass

    def grow(self, x, y, z):
        pass

    @classmethod
    def graze(cls, x, y, z):
        pass
```

`__new__` is an implicit static method whose conventional first parameter is `cls`.

```py
class Foo:
    @staticmethod
    def __new__(
        cls, x, y, z
    ):  # OK, see https://docs.python.org/3/reference/datamodel.html#basic-customization
        pass
```

Naming that first parameter `self` is reported even without an explicit `@staticmethod` decorator.

```py
class Foo:
    # snapshot: bad-staticmethod-parameter
    def __new__(self, x, y, z):
        pass
```

```snapshot
error[PLW0211]: First parameter of a static method should not be named `self`
  --> src/mdtest_snippet.py:50:17
   |
50 |     def __new__(self, x, y, z):
   |                 ^^^^
```
