# Augmented assignments

When the right-hand side breaks across lines, the operator stays with the target.

```py
tree_depth += 1

greeting += "This is very long, formal greeting for whomever is name here. Dear %s, it will break the line" % len(
    name
)
```

```snapshot
tree_depth += 1

greeting += (
    "This is very long, formal greeting for whomever is name here. Dear %s, it will break the line"
    % len(name)
)
```
