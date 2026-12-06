# `pass-in-stub-class-body` (`PYI012`)

```toml
target-version = "py315"
lint.select = ["PYI012"]
```

## Nonempty classes

A nonempty stub class does not need `pass`. The safe fix removes the statement and its trailing
comment, whether the statement comes before or after another class member.

```pyi
class OneAttributeClass:
    value: int
    # snapshot: pass-in-stub-class-body
    pass  # PYI012 Class body must not contain `pass`
```

```snapshot
error[PYI012]: Class body must not contain `pass`
 --> src/mdtest_snippet.pyi:4:5
  |
4 |     pass  # PYI012 Class body must not contain `pass`
  |     ^^^^
help: Remove unnecessary `pass`
  |
3 |     # snapshot: pass-in-stub-class-body
  -     pass  # PYI012 Class body must not contain `pass`
4 | class OneAttributeClassRev:
  |
```

```pyi
class OneAttributeClassRev:
    # snapshot: pass-in-stub-class-body
    pass  # PYI012 Class body must not contain `pass`
    value: int
```

```snapshot
error[PYI012]: Class body must not contain `pass`
 --> src/mdtest_snippet.pyi:7:5
  |
7 |     pass  # PYI012 Class body must not contain `pass`
  |     ^^^^
help: Remove unnecessary `pass`
  |
6 |     # snapshot: pass-in-stub-class-body
  -     pass  # PYI012 Class body must not contain `pass`
7 |     value: int
  |
```

```pyi
class DocstringClass:
    """
    My body only contains pass.
    """

    # snapshot: pass-in-stub-class-body
    pass  # PYI012 Class body must not contain `pass`
```

```snapshot
error[PYI012]: Class body must not contain `pass`
  --> src/mdtest_snippet.pyi:15:5
   |
15 |     pass  # PYI012 Class body must not contain `pass`
   |     ^^^^
help: Remove unnecessary `pass`
   |
14 |     # snapshot: pass-in-stub-class-body
   -     pass  # PYI012 Class body must not contain `pass`
15 | class NonEmptyChild(Exception):
   |
```

```pyi
class NonEmptyChild(Exception):
    value: int
    # error: [pass-in-stub-class-body]
    pass  # PYI012 Class body must not contain `pass`
```

```pyi
class NonEmptyChild2(Exception):
    # snapshot: pass-in-stub-class-body
    pass  # PYI012 Class body must not contain `pass`
    value: int
```

```snapshot
error[PYI012]: Class body must not contain `pass`
  --> src/mdtest_snippet.pyi:22:5
   |
22 |     pass  # PYI012 Class body must not contain `pass`
   |     ^^^^
help: Remove unnecessary `pass`
   |
21 |     # snapshot: pass-in-stub-class-body
   -     pass  # PYI012 Class body must not contain `pass`
22 |     value: int
   |
```

```pyi
class NonEmptyWithInit:
    value: int
    # snapshot: pass-in-stub-class-body
    pass  # PYI012 Class body must not contain `pass`

    def __init__():
        pass
```

```snapshot
error[PYI012]: Class body must not contain `pass`
  --> src/mdtest_snippet.pyi:27:5
   |
27 |     pass  # PYI012 Class body must not contain `pass`
   |     ^^^^
help: Remove unnecessary `pass`
   |
26 |     # snapshot: pass-in-stub-class-body
   -     pass  # PYI012 Class body must not contain `pass`
27 |
   |
```

## Accepted bodies

Empty classes, ellipses, methods, and `pass` statements outside class bodies are accepted by this
rule.

```pyi
class EmptyClass:
    pass  # Y009 Empty body should contain `...`, not `pass`

class EmptyOneLine:
    pass  # Y009 Empty body should contain `...`, not `pass`

class Dog:
    eyes: int = 2

class EmptyEllipsis: ...

class NonEmptyEllipsis:
    value: int
    ...  # Y013 Non-empty class body must not contain `...`

class WithInit:
    value: int = 0

    def __init__():
        pass

def function():
    pass

pass
```
