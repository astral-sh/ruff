# Augmented assignments

The string alone exceeds the line length. We wrap the right-hand side, break before `%` and put
`len(name)` back on one line.

```py
tree_depth += 1

greeting += "This is very long, formal greeting for whomever is name here. Dear %s, it will break the line" % len(
    name
)
```

```py {data-mdtest="snapshot"}
tree_depth += 1

greeting += (
    "This is very long, formal greeting for whomever is name here. Dear %s, it will break the line"
    % len(name)
)
```
