# `raise-literal` (`B016`)

```toml
target-version = "py315"
lint.select = ["B016"]
```

## Raising literals

A boolean, number, or string literal cannot be raised as an exception. Passing those values to an
exception constructor is valid.

```py
# snapshot: raise-literal
raise False
# snapshot: raise-literal
raise 1
# snapshot: raise-literal
raise "string"
```

```snapshot
error[B016]: Cannot raise a literal. Did you intend to return it or raise an Exception?
 --> src/mdtest_snippet.py:2:7
  |
2 | raise False
  |       ^^^^^


error[B016]: Cannot raise a literal. Did you intend to return it or raise an Exception?
 --> src/mdtest_snippet.py:4:7
  |
4 | raise 1
  |       ^


error[B016]: Cannot raise a literal. Did you intend to return it or raise an Exception?
 --> src/mdtest_snippet.py:6:7
  |
6 | raise "string"
  |       ^^^^^^^^
```

```py
raise Exception(False)
raise Exception(1)
raise Exception("string")
```
