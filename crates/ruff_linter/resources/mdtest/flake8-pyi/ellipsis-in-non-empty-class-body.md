# `ellipsis-in-non-empty-class-body` (`PYI013`)

```toml
target-version = "py315"
lint.select = ["PYI013"]
```

## Ellipsis before an attribute

A class body with an annotated attribute does not need an ellipsis as a placeholder. Ruff safely
removes the ellipsis.

```pyi
class MyClass:
    # snapshot: ellipsis-in-non-empty-class-body
    ...
    value: int
```

```snapshot
error[PYI013]: Non-empty class body must not contain `...`
 --> src/mdtest_snippet.pyi:3:5
  |
3 |     ...
  |     ^^^
help: Remove unnecessary `...`
  |
2 |     # snapshot: ellipsis-in-non-empty-class-body
  -     ...
3 |     value: int
  |
```

## Other nonempty class bodies

Ruff also removes redundant ellipses after an attribute, next to another ellipsis, after a docstring,
or in a class with another method. A trailing comment is preserved.

```pyi
class OneAttributeClass:
    value: int
    # snapshot: ellipsis-in-non-empty-class-body
    ...  # Error
```

```snapshot
error[PYI013]: Non-empty class body must not contain `...`
 --> src/mdtest_snippet.pyi:4:5
  |
4 |     ...  # Error
  |     ^^^
help: Remove unnecessary `...`
  |
3 |     # snapshot: ellipsis-in-non-empty-class-body
  -     ...  # Error
4 +     # Error
5 | class OneAttributeClass2:
  |
```

```pyi
class OneAttributeClass2:
    # snapshot: ellipsis-in-non-empty-class-body
    ...  # Error
    value: int
```

```snapshot
error[PYI013]: Non-empty class body must not contain `...`
 --> src/mdtest_snippet.pyi:7:5
  |
7 |     ...  # Error
  |     ^^^
help: Remove unnecessary `...`
  |
6 |     # snapshot: ellipsis-in-non-empty-class-body
  -     ...  # Error
7 +     # Error
8 |     value: int
  |
```

```pyi
class TwoEllipsesClass:
    # snapshot: ellipsis-in-non-empty-class-body
    ...
    ...  # snapshot: ellipsis-in-non-empty-class-body # Error
```

```snapshot
error[PYI013]: Non-empty class body must not contain `...`
  --> src/mdtest_snippet.pyi:11:5
   |
11 |     ...
   |     ^^^
help: Remove unnecessary `...`
   |
10 |     # snapshot: ellipsis-in-non-empty-class-body
   -     ...
11 |     ...  # snapshot: ellipsis-in-non-empty-class-body # Error
   |


error[PYI013]: Non-empty class body must not contain `...`
  --> src/mdtest_snippet.pyi:12:5
   |
12 |     ...  # snapshot: ellipsis-in-non-empty-class-body # Error
   |     ^^^
help: Remove unnecessary `...`
   |
11 |     ...
   -     ...  # snapshot: ellipsis-in-non-empty-class-body # Error
12 +     # snapshot: ellipsis-in-non-empty-class-body # Error
13 | class DocstringClass:
   |
```

```pyi
class DocstringClass:
    """
    My body only contains an ellipsis.
    """

    # snapshot: ellipsis-in-non-empty-class-body
    ...  # Error
```

```snapshot
error[PYI013]: Non-empty class body must not contain `...`
  --> src/mdtest_snippet.pyi:19:5
   |
19 |     ...  # Error
   |     ^^^
help: Remove unnecessary `...`
   |
18 |     # snapshot: ellipsis-in-non-empty-class-body
   -     ...  # Error
19 +     # Error
20 | class NonEmptyChild(Exception):
   |
```

```pyi
class NonEmptyChild(Exception):
    value: int
    # error: [ellipsis-in-non-empty-class-body]
    ...  # Error
```

```pyi
class NonEmptyChild2(Exception):
    # error: [ellipsis-in-non-empty-class-body]
    ...  # Error
    value: int
```

```pyi
class NonEmptyWithInit:
    value: int
    # snapshot: ellipsis-in-non-empty-class-body
    ...  # Error

    def __init__():
        pass
```

```snapshot
error[PYI013]: Non-empty class body must not contain `...`
  --> src/mdtest_snippet.pyi:31:5
   |
31 |     ...  # Error
   |     ^^^
help: Remove unnecessary `...`
   |
30 |     # snapshot: ellipsis-in-non-empty-class-body
   -     ...  # Error
31 +     # Error
32 |
   |
```

<!-- fmt:off -->

```pyi
class NonEmptyChildWithInlineComment:
    value: int
    # snapshot: ellipsis-in-non-empty-class-body
    ... # preserve me
```

```snapshot
error[PYI013]: Non-empty class body must not contain `...`
  --> src/mdtest_snippet.pyi:38:5
   |
38 |     ... # preserve me
   |     ^^^
help: Remove unnecessary `...`
   |
37 |     # snapshot: ellipsis-in-non-empty-class-body
   -     ... # preserve me
38 +     # preserve me
   |
```

<!-- fmt:on -->

## Accepted bodies

An empty class may use `...`. Classes without ellipses, ellipses in function bodies, and module-level
ellipsis expressions are also accepted.

```pyi
class EmptyClass: ...
class EmptyEllipsis: ...

class Dog:
    eyes: int = 2

class WithInit:
    value: int = 0

    def __init__(): ...

def function(): ...

...
```
