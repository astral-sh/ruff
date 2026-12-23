# Returning a tuple

We can break the tuple across lines, or break inside one of its elements and keep the tuple
itself unparenthesized.

```py
return len(self.nodeseeeeeeeee), sum(
    len(node.parents) for node in self.node_map.values()
)
```

Lengthening the first argument makes us break inside `len(...)` and collapse `sum(...)`. When
the input already wraps the tuple, we put the two calls on separate lines instead.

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

```py {data-mdtest="snapshot"}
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

```py {data-mdtest="snapshot"}
def f():
    return (
        self.get_filename()
        + ".csv"
        + "text/csv"
        + output.getvalue().encode("utf-8----------------"),
    )
```

With a comma before the call to `encode`, the tuple has two elements. The sum fits on one line
and we add a comma after the call.

```py
def f():
    return (
        self.get_filename() + ".csv" + "text/csv",
        output.getvalue().encode("utf-8----------------")
    )
```

```py {data-mdtest="snapshot"}
def f():
    return (
        self.get_filename() + ".csv" + "text/csv",
        output.getvalue().encode("utf-8----------------"),
    )
```

A second comma makes `"text/csv"` a separate element. It gets its own line between the filename
and the encoded output.

```py
def f():
    return (
        self.get_filename() + ".csv",
        "text/csv",
        output.getvalue().encode("utf-8----------------")
    )
```

```py {data-mdtest="snapshot"}
def f():
    return (
        self.get_filename() + ".csv",
        "text/csv",
        output.getvalue().encode("utf-8----------------"),
    )
```

Without parentheses in the input, the trailing comma still makes the sum a one-element tuple.
With two elements we can break inside `encode(...)` and leave the tuple unparenthesized.

```py
def f():
    return self.get_filename() + ".csv" + "text/csv" + output.getvalue().encode("utf-8----------------"),

def f():
    return self.get_filename() + ".csv" + "text/csv", output.getvalue().encode("utf-8----------------")
```

```py {data-mdtest="snapshot"}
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

With three elements we add parentheses around the tuple and break after each comma. The call to
`encode` now fits on one line.

```py
def f():
    return self.get_filename() + ".csv", "text/csv", output.getvalue().encode("utf-8----------------")
```

```py {data-mdtest="snapshot"}
def f():
    return (
        self.get_filename() + ".csv",
        "text/csv",
        output.getvalue().encode("utf-8----------------"),
    )
```
