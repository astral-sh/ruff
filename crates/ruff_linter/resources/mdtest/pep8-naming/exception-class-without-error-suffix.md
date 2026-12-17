# `exception-class-without-error-suffix` (`N818`)

```toml
target-version = "py315"
lint.select = ["N818"]
```

## Exception names

Exception subclasses whose names omit the `Error` suffix are reported, including subclasses of another
exception class. A direct `BaseException` subclass is accepted.

```py
class Error(Exception):
    pass


class AnotherError(Exception):
    pass


# snapshot: exception-class-without-error-suffix
class C(Exception):
    pass


class D(BaseException):
    pass


# snapshot: exception-class-without-error-suffix
class E(AnotherError):
    pass
```

```snapshot
error[N818]: Exception name `C` should be named with an Error suffix
  --> src/mdtest_snippet.py:10:7
   |
10 | class C(Exception):
   |       ^


error[N818]: Exception name `E` should be named with an Error suffix
  --> src/mdtest_snippet.py:19:7
   |
19 | class E(AnotherError):
   |       ^
```

## Ignored names

```toml
target-version = "py315"
lint.select = ["N818"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

Configured ignore patterns exempt matching exception names. Unmatched names are reported with
`Exception` or a base named `AnotherError`.

```py
class BadAllowed(Exception):
    pass


# error: [exception-class-without-error-suffix] "Exception name `StillBad` should be named with an Error suffix"
class StillBad(Exception):
    pass


class BadAllowed(AnotherError):
    pass


# error: [exception-class-without-error-suffix] "Exception name `StillBad` should be named with an Error suffix"
class StillBad(AnotherError):
    pass
```
