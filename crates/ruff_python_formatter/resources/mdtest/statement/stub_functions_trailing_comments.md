# Comments after functions with ellipsis bodies

The two stubs `foo` and `bar` stay together. We leave two blank lines on either side of
`# comment 2`, while `# comment 3` stays directly above `baz`.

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

```py {data-mdtest="snapshot"}
# comment 1
def foo(self) -> None: ...
def bar(self) -> None: ...


# comment 2


# comment 3
def baz(self) -> None:
    return None


# comment 4
```

A blank line between `# comment 5` and `baz` leaves the comment on its own. We give it two blank
lines on each side.

```py
def foo(self) -> None: ...
# comment 5

def baz(self) -> None:
    return None
```

```py {data-mdtest="snapshot"}
def foo(self) -> None: ...


# comment 5


def baz(self) -> None:
    return None
```

A comment on the ellipsis moves up with it, so `baz` can follow immediately. A comment on its
own line at the end of the file stays two blank lines below the last stub.

```py
def foo(self) -> None:
    ... # comment 5
def baz(self) -> None:
    return None

def foo(self) -> None: ...
# comment 5
```

```py {data-mdtest="snapshot"}
def foo(self) -> None: ...  # comment 5
def baz(self) -> None:
    return None


def foo(self) -> None: ...


# comment 5
```
