# `non-camel-case-class-name` (`N801`)

```toml
target-version = "py315"
lint.select = ["N801"]
```

## Class names

Lowercase class names are reported, including names with leading underscores.

```py
# snapshot: non-camel-case-class-name
class bad:
    pass


# error: [non-camel-case-class-name] "Class name `_bad` should use CapWords convention"
class _bad:
    pass


# error: [non-camel-case-class-name] "Class name `__bad` should use CapWords convention"
class __bad:
    pass
```

```snapshot
error[N801]: Class name `bad` should use CapWords convention
 --> src/mdtest_snippet.py:2:7
  |
2 | class bad:
  |       ^^^
```

Underscores between words are not CapWords, even if the words are uppercase.

```py
# error: [non-camel-case-class-name] "Class name `bad_class` should use CapWords convention"
class bad_class:
    pass


# error: [non-camel-case-class-name] "Class name `Bad_Class` should use CapWords convention"
class Bad_Class:
    pass


# error: [non-camel-case-class-name] "Class name `Bad__Class` should use CapWords convention"
class Bad__Class:
    pass


# error: [non-camel-case-class-name] "Class name `BAD_CLASS` should use CapWords convention"
class BAD_CLASS:
    pass
```

A trailing underscore does not repair an invalid name, and names made entirely of underscores are
invalid.

```py
# error: [non-camel-case-class-name] "Class name `bad_` should use CapWords convention"
class bad_:
    pass


# error: [non-camel-case-class-name] "Class name `Bad_Class_` should use CapWords convention"
class Bad_Class_:
    pass


# error: [non-camel-case-class-name] "Class name `_` should use CapWords convention"
class _:
    pass


# error: [non-camel-case-class-name] "Class name `__` should use CapWords convention"
class __:
    pass
```

CapWords names and all-uppercase single words are accepted, including names with leading
underscores.

```py
class Good:
    pass


class _Good:
    pass


class GoodClass:
    pass


class GOOD:
    pass


class __GoodClass:
    pass
```

Trailing underscores are accepted after a valid name.

```py
class Fine_:
    pass


class Fine__:
    pass


class _Fine_:
    pass


class __Fine__:
    pass
```

## Ignored names

```toml
target-version = "py315"
lint.select = ["N801"]
lint.pep8-naming.ignore-names = ["*allowed*", "*Allowed*", "*ALLOWED*", "BA"]
```

Ignore patterns exempt matching class names; other mixed-case or underscore-separated names are
still reported.

```py
class badAllowed:
    pass


# error: [non-camel-case-class-name] "Class name `stillBad` should use CapWords convention"
class stillBad:
    pass


class BAD_ALLOWED:
    pass


# error: [non-camel-case-class-name] "Class name `STILL_BAD` should use CapWords convention"
class STILL_BAD:
    pass
```
