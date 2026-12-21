# Trailing newline

Ruff adds a newline after the last statement, even when the rest of the file is already formatted.

```py {data-mdtest-trailing-newline="false"}
x = 1
```

```snapshot
x = 1
```
