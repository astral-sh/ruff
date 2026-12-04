# `call-with-shell-equals-true` (`S604`)

```toml
target-version = "py315"
lint.select = ["S604"]
```

## Truthy shell options

A custom function call with `shell=True` is reported. Empty dictionary displays are accepted.

```py
def foo(shell):
    pass


# snapshot: call-with-shell-equals-true
foo(shell=True)

foo(shell={**{}})
foo(shell={**{**{}}})
```

```snapshot
error[S604]: Function call with `shell=True` parameter identified, security issue
 --> src/mdtest_snippet.py:6:1
  |
6 | foo(shell=True)
  | ^^^
```

Other expressions known to be truthy, including generators, lambdas, and nonempty f-strings, are
reported.

```py
# snapshot: call-with-shell-equals-true
foo(shell=(i for i in ()))
# error: [call-with-shell-equals-true] "Function call with truthy `shell` parameter identified, security issue"
foo(shell=lambda: 0)

# f-strings guaranteed non-empty
# error: [call-with-shell-equals-true] "Function call with truthy `shell` parameter identified, security issue"
foo(shell=f"{b''}")
x = 1
# error: [call-with-shell-equals-true] "Function call with truthy `shell` parameter identified, security issue"
foo(shell=f"{x=}")
```

```snapshot
error[S604]: Function call with truthy `shell` parameter identified, security issue
  --> src/mdtest_snippet.py:11:1
   |
11 | foo(shell=(i for i in ()))
   | ^^^
```
