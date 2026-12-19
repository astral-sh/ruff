# Comments after functions with ellipsis bodies

Consecutive functions with ellipsis bodies can appear without a blank line between them. A
comment after a function can affect whether we keep the definitions together.

Regression test for [#11569](https://github.com/astral-sh/ruff/issues/11569).

```py
# comment 1
def foo(self) -> None: ...
def bar(self) -> None: ...
# comment 2

# comment 3
def baz(self) -> None:
    return None
# comment 4
```

```snapshot
# comment 1
def foo(self) -> None: ...
def bar(self) -> None: ...


# comment 2


# comment 3
def baz(self) -> None:
    return None


# comment 4
```

```py
def foo(self) -> None: ...
# comment 5

def baz(self) -> None:
    return None
```

```snapshot
def foo(self) -> None: ...


# comment 5


def baz(self) -> None:
    return None
```

```py
def foo(self) -> None:
    ... # comment 5
def baz(self) -> None:
    return None

def foo(self) -> None: ...
# comment 5
```

```snapshot
def foo(self) -> None: ...  # comment 5
def baz(self) -> None:
    return None


def foo(self) -> None: ...


# comment 5
```
