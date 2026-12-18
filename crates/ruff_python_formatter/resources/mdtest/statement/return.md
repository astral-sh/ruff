# Returning a tuple

We can break the tuple across lines, or break inside one of its elements and keep the tuple
itself unparenthesized.

```py

return len(self.nodeseeeeeeeee), sum(
    len(node.parents) for node in self.node_map.values()
)
```

```snapshot
return len(self.nodeseeeeeeeee), sum(
    len(node.parents) for node in self.node_map.values()
)
```

```py
return len(self.nodeseeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee), sum(
    len(node.parents) for node in self.node_map.values()
)


return (
    len(self.nodeseeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee), sum(
    len(node.parents) for node in self.node_map.values()
    )
)
```

```snapshot
return len(
    self.nodeseeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
), sum(len(node.parents) for node in self.node_map.values())


return (
    len(self.nodeseeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee),
    sum(len(node.parents) for node in self.node_map.values()),
)
```

Regression test for [#8042](https://github.com/astral-sh/ruff/issues/8042).

```py
def f():
    return (
        self.get_filename() + ".csv" +
        "text/csv" +
        output.getvalue().encode("utf-8----------------"),
    )
```

```snapshot
def f():
    return (
        self.get_filename()
        + ".csv"
        + "text/csv"
        + output.getvalue().encode("utf-8----------------"),
    )
```

```py
def f():
    return (
        self.get_filename() + ".csv" + "text/csv",
        output.getvalue().encode("utf-8----------------")
    )
```

```snapshot
def f():
    return (
        self.get_filename() + ".csv" + "text/csv",
        output.getvalue().encode("utf-8----------------"),
    )
```

```py
def f():
    return (
        self.get_filename() + ".csv",
        "text/csv",
        output.getvalue().encode("utf-8----------------")
    )
```

```snapshot
def f():
    return (
        self.get_filename() + ".csv",
        "text/csv",
        output.getvalue().encode("utf-8----------------"),
    )
```

```py
def f():
    return self.get_filename() + ".csv" + "text/csv" + output.getvalue().encode("utf-8----------------"),

def f():
    return self.get_filename() + ".csv" + "text/csv", output.getvalue().encode("utf-8----------------")
```

```snapshot
def f():
    return (
        self.get_filename()
        + ".csv"
        + "text/csv"
        + output.getvalue().encode("utf-8----------------"),
    )


def f():
    return self.get_filename() + ".csv" + "text/csv", output.getvalue().encode(
        "utf-8----------------"
    )
```

```py
def f():
    return self.get_filename() + ".csv", "text/csv", output.getvalue().encode("utf-8----------------")
```

```snapshot
def f():
    return (
        self.get_filename() + ".csv",
        "text/csv",
        output.getvalue().encode("utf-8----------------"),
    )
```
