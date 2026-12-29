# `unreachable-code` (`PLW0101`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLW0101"]
```

## Terminal statements

Empty functions and ordinary control flow remain reachable.

```py
def empty_statement_reachable(): ...


def pass_statement_reachable():
    pass


def no_control_flow_reachable():
    x = 1
    x = 2

    class C:
        a = 2

    c = C()
    del c

    def foo():
        return
```

Statements after an unconditional return are unreachable.

```py
def after_return():
    return 1
    # snapshot: unreachable-code
    print("unreachable")
    print("and this")
```

```snapshot
error[PLW0101]: Unreachable code in `after_return`
  --> src/mdtest_snippet.py:23:5
   |
23 | /     print("unreachable")
24 | |     print("and this")
   | |_____________________^
```

The same applies after a raise.

```py
def after_raise():
    raise ValueError
    # error: 5 [unreachable-code] "`after_raise`"
    print("unreachable")
    print("and this")
```

The highlighted range covers all subsequent unreachable statements, including another return.

```py
def multiple_returns():
    return 1
    # snapshot: unreachable-code
    print("unreachable")
    return 2
    print("unreachable range should include above return")
```

```snapshot
error[PLW0101]: Unreachable code in `multiple_returns`
  --> src/mdtest_snippet.py:33:5
   |
33 | /     print("unreachable")
34 | |     return 2
35 | |     print("unreachable range should include above return")
   | |__________________________________________________________^
```
