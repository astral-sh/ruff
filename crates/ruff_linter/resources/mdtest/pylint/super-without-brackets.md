# `super-without-brackets` (`PLW0245`)

```toml
target-version = "py315"
lint.select = ["PLW0245"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Calling super

Ruff reports an attribute accessed on the builtin `super` without calling it and safely adds parentheses.

```py
class Animal:
    @staticmethod
    def speak():
        return f"This animal says something."


class BadDog(Animal):
    @staticmethod
    def speak():
        # snapshot: super-without-brackets
        original_speak = super.speak()  # PLW0245
        return f"{original_speak} But as a dog, it barks!"
```

```snapshot
error[PLW0245]: `super` call is missing parentheses
  --> src/mdtest_snippet.py:11:26
   |
11 |         original_speak = super.speak()  # PLW0245
   |                          ^^^^^
help: Add parentheses to `super` call
   |
10 |         # snapshot: super-without-brackets
   -         original_speak = super.speak()  # PLW0245
11 +         original_speak = super().speak()  # PLW0245
12 |         return f"{original_speak} But as a dog, it barks!"
   |
```

Calling `super()` is accepted. A shadowed name and uses outside a class are not reported.

```py
class GoodDog(Animal):
    @staticmethod
    def speak():
        original_speak = super().speak()  # OK
        return f"{original_speak} But as a dog, it barks!"


class FineDog(Animal):
    @staticmethod
    def speak():
        super = "super"
        original_speak = super.speak()  # OK
        return f"{original_speak} But as a dog, it barks!"


def super_without_class() -> None:
    super.blah()  # OK


super.blah()  # OK
```
