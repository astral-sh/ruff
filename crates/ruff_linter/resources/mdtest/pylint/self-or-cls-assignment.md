# `self-or-cls-assignment` (`PLW0642`)

```toml
target-version = "py315"
lint.select = ["PLW0642"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Receiver reassignment

Ruff reports reassignment of the class-method receiver, including annotated, starred, and
destructuring targets. Augmented assignment is ignored.

```py
class Fruit:
    @classmethod
    def list_fruits(cls) -> None:
        # snapshot: self-or-cls-assignment
        cls = "apple"
        # error: 9 [self-or-cls-assignment] "Reassigned `cls` variable in class method"
        cls: Fruit = "apple"
        cls += "orange"  # OK, augmented assignments are ignored
        # snapshot: self-or-cls-assignment
        *cls = "banana"
        # error: 9 [self-or-cls-assignment] "Reassigned `cls` variable in class method"
        cls, blah = "apple", "orange"
        # snapshot: self-or-cls-assignment
        blah, (cls, blah2) = "apple", ("orange", "banana")
        # error: 16 [self-or-cls-assignment] "Reassigned `cls` variable in class method"
        blah, [cls, blah2] = "apple", ("orange", "banana")
```

```snapshot
error[PLW0642]: Reassigned `cls` variable in class method
 --> src/mdtest_snippet.py:5:9
  |
5 |         cls = "apple"
  |         ^^^
help: Consider using a different variable name


error[PLW0642]: Reassigned `cls` variable in class method
  --> src/mdtest_snippet.py:10:10
   |
10 |         *cls = "banana"
   |          ^^^
help: Consider using a different variable name


error[PLW0642]: Reassigned `cls` variable in class method
  --> src/mdtest_snippet.py:14:16
   |
14 |         blah, (cls, blah2) = "apple", ("orange", "banana")
   |                ^^^
help: Consider using a different variable name
```

A positional-only receiver is checked as well.

```py
class Fruit:
    @classmethod
    def add_fruits(cls, fruits, /) -> None:
        # error: 9 [self-or-cls-assignment] "Reassigned `cls` variable in class method"
        cls = fruits
```

The same applies to the instance-method receiver.

```py
class Fruit:
    def print_color(self) -> None:
        # snapshot: self-or-cls-assignment
        self = "red"
        # error: 9 [self-or-cls-assignment] "Reassigned `self` variable in instance method"
        self: Self = "red"
        self += "blue"  # OK, augmented assignments are ignored
        # error: 10 [self-or-cls-assignment] "Reassigned `self` variable in instance method"
        *self = "blue"
        # error: 9 [self-or-cls-assignment] "Reassigned `self` variable in instance method"
        self, blah = "red", "blue"
        # error: 16 [self-or-cls-assignment] "Reassigned `self` variable in instance method"
        blah, (self, blah2) = "apple", ("orange", "banana")
        # error: 16 [self-or-cls-assignment] "Reassigned `self` variable in instance method"
        blah, [self, blah2] = "apple", ("orange", "banana")
```

```snapshot
error[PLW0642]: Reassigned `self` variable in instance method
  --> src/mdtest_snippet.py:25:9
   |
25 |         self = "red"
   |         ^^^^
help: Consider using a different variable name
```

Positional-only instance receivers are checked, but an unrelated local with the spelling `self` or
`cls` is accepted.

```py
class Fruit:
    def print_color(self, color, /) -> None:
        # error: 9 [self-or-cls-assignment] "Reassigned `self` variable in instance method"
        self = color

    def ok(self) -> None:
        cls = None  # OK because the rule looks for the name in the signature

    @classmethod
    def ok(cls) -> None:
        self = None
```

Static methods and module-level functions do not have an implicit receiver for this check.

```py
class Fruit:
    @staticmethod
    def list_fruits_static(self, cls) -> None:
        self = "apple"  # Ok
        cls = "banana"  # Ok


def list_fruits(self, cls) -> None:
    self = "apple"  # Ok
    cls = "banana"  # Ok
```

For this rule, Ruff treats the first parameter of `__new__` as a class-method receiver.

```py
class Foo:
    def __new__(cls):
        # snapshot: self-or-cls-assignment
        cls = "apple"
```

```snapshot
error[PLW0642]: Reassigned `cls` variable in `__new__` method
  --> src/mdtest_snippet.py:61:9
   |
61 |         cls = "apple"
   |         ^^^
help: Consider using a different variable name
```
