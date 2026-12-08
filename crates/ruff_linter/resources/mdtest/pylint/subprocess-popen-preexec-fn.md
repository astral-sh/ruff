# `subprocess-popen-preexec-fn` (`PLW1509`)

```toml
target-version = "py315"
lint.select = ["PLW1509"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Pre-execution callbacks

Passing a non-`None` `preexec_fn` to `subprocess.Popen` can deadlock when threads are involved. Ruff highlights the keyword and its value.

```py
import subprocess


def foo():
    pass


# snapshot: subprocess-popen-preexec-fn
subprocess.Popen(preexec_fn=foo)
# error: 26 [subprocess-popen-preexec-fn] "`preexec_fn` argument is unsafe when using threads"
subprocess.Popen(["ls"], preexec_fn=foo)
```

```snapshot
error[PLW1509]: `preexec_fn` argument is unsafe when using threads
 --> src/mdtest_snippet.py:9:18
  |
9 | subprocess.Popen(preexec_fn=foo)
  |                  ^^^^^^^^^^^^^^
```

A lambda callback is reported in the same way.

```py
# snapshot: subprocess-popen-preexec-fn
subprocess.Popen(preexec_fn=lambda: print("Hello, world!"))
# error: 26 [subprocess-popen-preexec-fn] "`preexec_fn` argument is unsafe when using threads"
subprocess.Popen(["ls"], preexec_fn=lambda: print("Hello, world!"))
```

```snapshot
error[PLW1509]: `preexec_fn` argument is unsafe when using threads
  --> src/mdtest_snippet.py:13:18
   |
13 | subprocess.Popen(preexec_fn=lambda: print("Hello, world!"))
   |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Omitting `preexec_fn` or supplying its default value `None` is accepted.

```py
subprocess.Popen()
subprocess.Popen(["ls"])
subprocess.Popen(preexec_fn=None)  # None is the default.
subprocess.Popen(["ls"], preexec_fn=None)  # None is the default.
```
