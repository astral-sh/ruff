# `missing-newline-at-end-of-file` (`W292`)

```toml
target-version = "py315"
lint.select = ["W292"]
lint.preview = false
```

<!-- fmt:off -->

## Missing final newline

Ruff reports a nonempty file whose final line has no newline and offers to add one.

```py {data-mdtest-trailing-newline="false"}
def fn() -> None:
    # snapshot: missing-newline-at-end-of-file
    pass
```

```snapshot
error[W292]: No newline at end of file
 --> src/mdtest_snippet.py:3:9
  |
3 |     pass
  |         ^
help: Add trailing newline
  |
2 |     # snapshot: missing-newline-at-end-of-file
  -     pass
3 +     pass
  |
```

## Suppressed final line

A `noqa` directive on the final line suppresses the diagnostic even without a final newline.

```py {data-mdtest-trailing-newline="false"}
def fn() -> None:
    pass  # noqa: W292
```

## Present final newline

A file ending in a newline is accepted.

```py
def fn() -> None:
    print("Newline present (no W292)")
```

## Empty file

An empty file does not require a newline.

```py
```

<!-- fmt:on -->
