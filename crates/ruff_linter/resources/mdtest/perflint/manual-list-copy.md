# `manual-list-copy` (`PERF402`)

```toml
target-version = "py310"
lint.select = ["PERF402"]
```

## Appending each item

Appending every item directly to a list builds a manual copy; `list` or `list.copy` expresses that
operation directly.

```py
def f():
    items = [1, 2, 3, 4]
    result = []
    for i in items:
        result.append(i)  # snapshot: manual-list-copy

```

```snapshot
error[PERF402]: Use `list` or `list.copy` to create a copy of a list
 --> src/mdtest_snippet.py:5:9
  |
5 |         result.append(i)  # snapshot: manual-list-copy
  |         ^^^^^^^^^^^^^^^^
```

## Inserting with an index

An `insert` call with both an index and an item is not treated as a direct copy.

```py
def f():
    items = [1, 2, 3, 4]
    result = []
    for i in items:
        result.insert(0, i)

```

## Transforming items

Appending a transformed value is not a direct copy.

```py
def f():
    items = [1, 2, 3, 4]
    result = []
    for i in items:
        result.append(i * i)  # OK

```

## Indexed receiver

Appending through an indexed receiver does not copy the input into one list.

```py
def f():
    items = [1, 2, 3, 4]
    result = {}
    for i in items:
        result[i].append(i * i)  # OK

```

## Custom receiver

An object with an `append` method is not necessarily a list.

```py
class Foo:
    def append(self, x):
        pass


def f():
    items = [1, 2, 3, 4]
    result = Foo()
    for i in items:
        result.append(i)  # OK

```

## Attribute receiver

Appending to `sys.path` is not reported by this check.

```py
def f():
    import sys

    for path in ("foo", "bar"):
        sys.path.append(path)  # OK

```

## Asynchronous iteration

An asynchronous loop is excluded.

```py
def f():
    items = [1, 2, 3, 4]
    result = []
    async for i in items:
        result.append(i)

```
