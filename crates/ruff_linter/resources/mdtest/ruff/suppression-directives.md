# Suppression directives

## Inline code separators

```toml
target-version = "py315"
lint.select = ["E741", "F841"]
```

A `noqa` directive accepts comma-separated or whitespace-separated rule codes, including spaces
around a comma.

```py
def f():
    # These should both be ignored by the `noqa`.
    I = 1  # noqa: E741, F841


def f():
    # These should both be ignored by the `noqa`.
    I = 1  # noqa: E741,F841


def f():
    # These should both be ignored by the `noqa`.
    I = 1  # noqa: E741 F841


def f():
    # These should both be ignored by the `noqa`.
    I = 1  # noqa: E741 , F841
```

A period does not separate two rule codes, so neither diagnostic is suppressed.

```py
def f():
    # Neither of these are ignored and warning is
    # logged to user
    # snapshot: ambiguous-variable-name
    # snapshot: unused-variable
    I = 1  # noqa: E741.F841
```

```snapshot
error[E741]: Ambiguous variable name: `I`
  --> src/mdtest_snippet.py:24:5
   |
24 |     I = 1  # noqa: E741.F841
   |     ^


error[F841]: Local variable `I` is assigned to but never used
  --> src/mdtest_snippet.py:24:5
   |
24 |     I = 1  # noqa: E741.F841
   |     ^
help: Remove assignment to unused variable `I`
   |
23 |     # snapshot: unused-variable
   -     I = 1  # noqa: E741.F841
24 +     pass  # noqa: E741.F841
   |
note: This is an unsafe fix and may change runtime behavior
```
