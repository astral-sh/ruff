# `instance-method-receiver-not-named-self` (`N805`)

```toml
target-version = "py315"
lint.select = ["N805"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

## Ignored-name configuration

An ordinary method receiver is renamed to `self`, regardless of whether its method name matches an
ignore pattern.

```py
import abc

import pydantic


class Class:
    # snapshot: instance-method-receiver-not-named-self
    def badAllowed(this):
        pass

    # error: [instance-method-receiver-not-named-self] "First argument of a method should be named `self`"
    def stillBad(this):
        pass
```

```snapshot
error[N805]: First argument of a method should be named `self`
 --> src/mdtest_snippet.py:8:20
  |
8 |     def badAllowed(this):
  |                    ^^^^
help: Rename `this` to `self`
  |
7 |     # snapshot: instance-method-receiver-not-named-self
  -     def badAllowed(this):
8 +     def badAllowed(self):
9 |         pass
  |
note: This is an unsafe fix and may change runtime behavior
```

Methods nested in a conditional class body are checked too.

```py
class Class:
    if False:
        # snapshot: instance-method-receiver-not-named-self
        def badAllowed(this):
            pass

        # error: [instance-method-receiver-not-named-self] "First argument of a method should be named `self`"
        def stillBad(this):
            pass
```

```snapshot
error[N805]: First argument of a method should be named `self`
  --> src/mdtest_snippet.py:17:24
   |
17 |         def badAllowed(this):
   |                        ^^^^
help: Rename `this` to `self`
   |
16 |         # snapshot: instance-method-receiver-not-named-self
   -         def badAllowed(this):
17 +         def badAllowed(self):
18 |             pass
   |
note: This is an unsafe fix and may change runtime behavior
```

With the default decorator configuration, bare and called `pydantic.validator` decorators do not
exempt the receiver.

```py
class Class:
    @pydantic.validator
    # snapshot: instance-method-receiver-not-named-self
    def badAllowed(cls, my_field: str) -> str:
        pass

    @pydantic.validator
    # error: [instance-method-receiver-not-named-self] "First argument of a method should be named `self`"
    def stillBad(cls, my_field: str) -> str:
        pass

    @pydantic.validator("my_field")
    # snapshot: instance-method-receiver-not-named-self
    def badAllowed(cls, my_field: str) -> str:
        pass

    @pydantic.validator("my_field")
    # error: [instance-method-receiver-not-named-self] "First argument of a method should be named `self`"
    def stillBad(cls, my_field: str) -> str:
        pass
```

```snapshot
error[N805]: First argument of a method should be named `self`
  --> src/mdtest_snippet.py:26:20
   |
26 |     def badAllowed(cls, my_field: str) -> str:
   |                    ^^^
help: Rename `cls` to `self`
   |
25 |     # snapshot: instance-method-receiver-not-named-self
   -     def badAllowed(cls, my_field: str) -> str:
26 +     def badAllowed(self, my_field: str) -> str:
27 |         pass
   |
note: This is an unsafe fix and may change runtime behavior


error[N805]: First argument of a method should be named `self`
  --> src/mdtest_snippet.py:36:20
   |
36 |     def badAllowed(cls, my_field: str) -> str:
   |                    ^^^
help: Rename `cls` to `self`
   |
35 |     # snapshot: instance-method-receiver-not-named-self
   -     def badAllowed(cls, my_field: str) -> str:
36 +     def badAllowed(self, my_field: str) -> str:
37 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

Recognized `classmethod` and `abstractclassmethod` decorators accept `cls`.

```py
class Class:
    @classmethod
    def badAllowed(cls):
        pass

    @classmethod
    def stillBad(cls):
        pass

    @abc.abstractclassmethod
    def badAllowed(cls):
        pass

    @abc.abstractclassmethod
    def stillBad(cls):
        pass
```

If `self` is already another parameter, Ruff reports the receiver but cannot offer the rename fix.

```py
class PosOnlyClass:
    # snapshot: instance-method-receiver-not-named-self
    def badAllowed(this, blah, /, self, something: str):
        pass

    # error: [instance-method-receiver-not-named-self] "First argument of a method should be named `self`"
    def stillBad(this, blah, /, self, something: str):
        pass
```

```snapshot
error[N805]: First argument of a method should be named `self`
  --> src/mdtest_snippet.py:61:20
   |
61 |     def badAllowed(this, blah, /, self, something: str):
   |                    ^^^^
help: Rename `this` to `self`
```
