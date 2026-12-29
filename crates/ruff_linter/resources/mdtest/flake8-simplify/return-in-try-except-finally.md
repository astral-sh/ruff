# `return-in-try-except-finally` (`SIM107`)

```toml
target-version = "py315"
lint.select = ["SIM107"]
```

## Finally overrides earlier returns

A `return` in `finally` overrides earlier returns from `try` or `except`; this function always
returns the string `"3"`.

```py
def foo():
    try:
        1 / 0
        return "1"
    except:
        return "2"
    finally:
        # snapshot: return-in-try-except-finally
        return "3"
```

```snapshot
error[SIM107]: Don't use `return` in `try`-`except` and `finally`
 --> src/mdtest_snippet.py:9:9
  |
9 |         return "3"
  |         ^^^^^^^^^^
```

## Return after finally

Assigning the result in the blocks and returning it after `finally` avoids an overriding return.

```py
def foo():
    return_value = None
    try:
        1 / 0
        return_value = "1"
    except:
        return_value = "2"
    finally:
        return_value = "3"  # you might also want to check if "except" happened
    return return_value
```
