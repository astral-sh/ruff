# Unused import fixes with preserved whitespace (`F401`)

```toml
target-version = "py315"
lint.select = ["F401"]
lint.preview = false
```

## Import after a semicolon

Removing an unused import after a semicolon leaves the preceding statement and its trailing space intact.

<!-- fmt:off -->

```py
if True:
    # snapshot: unused-import
    x = 1; import foo5

```

```snapshot
error[F401]: `foo5` imported but unused
 --> src/mdtest_snippet.py:3:19
  |
3 |     x = 1; import foo5
  |                   ^^^^
help: Remove unused import: `foo5`
  |
2 |     # snapshot: unused-import
  -     x = 1; import foo5
3 +     x = 1; 
  |
```

<!-- fmt:on -->
