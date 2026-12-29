# `hardcoded-password-argument` (`S106`)

```toml
target-version = "py315"
lint.select = ["S106"]
```

## Password arguments

Positional arguments, variables, and empty password strings are accepted.

```py
def func(pos, password):
    pass


string = "Hello World"

func("s3cr3t")
func(1, password=string)
func(1, password="")
func(pos="s3cr3t", password=string)
```

A nonempty hardcoded password passed as a keyword argument is reported.

```py
# snapshot: hardcoded-password-argument
func(1, password="s3cr3t")
```

```snapshot
error[S106]: Possible hardcoded password assigned to argument: "password"
  --> src/mdtest_snippet.py:12:9
   |
12 | func(1, password="s3cr3t")
   |         ^^^^^^^^^^^^^^^^^
```
