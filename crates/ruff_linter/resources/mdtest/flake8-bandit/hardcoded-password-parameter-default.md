# `hardcoded-password-parameter-default` (`S107`)

```toml
target-version = "py315"
lint.select = ["S107"]
```

## Password defaults

A nonempty string default is reported for a password-like parameter name.

```py
def ok(first, default="default"):
    pass


# snapshot: hardcoded-password-parameter-default
def default(first, password="default"):
    pass
```

```snapshot
error[S107]: Possible hardcoded password assigned to function default: "password"
 --> src/mdtest_snippet.py:6:29
  |
6 | def default(first, password="default"):
  |                             ^^^^^^^^^
```

The same check applies when the function has positional-only parameters.

```py
def ok_posonly(first, /, pos, default="posonly"):
    pass


# error: [hardcoded-password-parameter-default] "password"
def default_posonly(first, /, pos, password="posonly"):
    pass
```

Keyword-only parameters are checked too.

```py
def ok_kwonly(first, *, default="kwonly"):
    pass


# error: [hardcoded-password-parameter-default] "password"
def default_kwonly(first, *, password="kwonly"):
    pass
```

Each password-like default is reported separately.

```py
def ok_all(first, /, pos, default="posonly", *, kwonly="kwonly"):
    pass


# snapshot: hardcoded-password-parameter-default
# snapshot: hardcoded-password-parameter-default
def default_all(first, /, pos, secret="posonly", *, password="kwonly"):
    pass
```

```snapshot
error[S107]: Possible hardcoded password assigned to function default: "secret"
  --> src/mdtest_snippet.py:28:39
   |
28 | def default_all(first, /, pos, secret="posonly", *, password="kwonly"):
   |                                       ^^^^^^^^^


error[S107]: Possible hardcoded password assigned to function default: "password"
  --> src/mdtest_snippet.py:28:62
   |
28 | def default_all(first, /, pos, secret="posonly", *, password="kwonly"):
   |                                                              ^^^^^^^^
```

An empty password default is accepted.

```py
def ok_empty(first, password=""):
    pass
```
