# Dictionary keys and operators

## Formatting a string with a dictionary

When the dictionary expands, the string and the `%` operator stay together if
they fit on the same line as the opening brace.

```py
log(
    "%(name)s" % {
        "name": user.name,
    },
    "%(name)s" % {
        "name": user.name,
    } % extra,
)
```

```py {data-mdtest="snapshot"}
# --- stable
log(
    "%(name)s"
    % {
        "name": user.name,
    },
    "%(name)s"
    % {
        "name": user.name,
    }
    % extra,
)

# --- preview
log(
    "%(name)s" % {
        "name": user.name,
    },
    "%(name)s"
    % {
        "name": user.name,
    }
    % extra,
)
```
