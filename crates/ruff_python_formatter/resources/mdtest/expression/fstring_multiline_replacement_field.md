# Line breaks in replacement fields

```toml
[[case]]
name = "py311"
target-version = "3.11"

[[case]]
name = "py312"
target-version = "3.12"
```

The second replacement field already spans several lines. When targeting Python 3.11, we remove
the trailing comma in the first field to avoid introducing another multiline field. On Python
3.12 the comma forces the list to expand.

```py
if f"aaaaaaaaaaa {[ttttteeeeeeeeest,]} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass
```

```py {data-mdtest="snapshot"}
# --- py311
if f"aaaaaaaaaaa {[ttttteeeeeeeeest]} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass

# --- py312
if f"aaaaaaaaaaa {
    [
        ttttteeeeeeeeest,
    ]
} more {
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
}":
    pass
```
