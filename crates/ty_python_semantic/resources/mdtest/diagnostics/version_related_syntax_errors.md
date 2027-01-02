# Version-related syntax error diagnostics

## `match` statement

The `match` statement was introduced in Python 3.10.

### Before 3.10

We should emit a syntax error before 3.10.

```toml
[environment]
python-version = "3.9"
```

```py
match 2:  # snapshot: invalid-syntax
    case 1:  # error: [unreachable-case]
        print("it's one")
```

```snapshot
error[invalid-syntax]: Cannot use `match` statement on Python 3.9 (syntax was added in Python 3.10)
 --> src/mdtest_snippet.py:1:1
  |
1 | match 2:  # snapshot: invalid-syntax
  | ^^^^^
info: Python 3.9 was assumed when parsing syntax because it was specified on the command line
```

### After 3.10

On or after 3.10, no error should be reported.

```toml
[environment]
python-version = "3.10"
```

```py
match 2:
    case 1:  # error: [unreachable-case]
        print("it's one")
```
