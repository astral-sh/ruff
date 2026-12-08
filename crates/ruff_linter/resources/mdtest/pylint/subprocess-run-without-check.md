# `subprocess-run-without-check` (`PLW1510`)

```toml
target-version = "py315"
lint.select = ["PLW1510"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Explicit exit-status checks

Ruff reports `subprocess.run` calls without an explicit `check` argument. Its display-only suggestion inserts `check=False` and requires manual review.

```py
import subprocess

# snapshot: subprocess-run-without-check
subprocess.run("ls")
```

```snapshot
error[PLW1510]: `subprocess.run` without explicit `check` argument
 --> src/mdtest_snippet.py:4:1
  |
4 | subprocess.run("ls")
  | ^^^^^^^^^^^^^^
help: Add explicit `check=False`
  |
3 | # snapshot: subprocess-run-without-check
  - subprocess.run("ls")
4 + subprocess.run("ls", check=False)
5 | # snapshot: subprocess-run-without-check
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

The argument is inserted before existing keyword arguments.

```py
# snapshot: subprocess-run-without-check
subprocess.run("ls", shell=True)
```

```snapshot
error[PLW1510]: `subprocess.run` without explicit `check` argument
 --> src/mdtest_snippet.py:6:1
  |
6 | subprocess.run("ls", shell=True)
  | ^^^^^^^^^^^^^^
help: Add explicit `check=False`
  |
5 | # snapshot: subprocess-run-without-check
  - subprocess.run("ls", shell=True)
6 + subprocess.run("ls", check=False, shell=True)
7 | # snapshot: subprocess-run-without-check
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

A multiline call receives the same suggestion.

```py
# snapshot: subprocess-run-without-check
subprocess.run(
    ["ls"],
    shell=False,
)
```

```snapshot
error[PLW1510]: `subprocess.run` without explicit `check` argument
 --> src/mdtest_snippet.py:8:1
  |
8 | subprocess.run(
  | ^^^^^^^^^^^^^^
help: Add explicit `check=False`
   |
9  |     ["ls"],
   -     shell=False,
10 +     check=False, shell=False,
11 | )
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

The suggestion also precedes unpacked keyword arguments.

```py
# snapshot: subprocess-run-without-check
subprocess.run(["ls"], **kwargs)
```

```snapshot
error[PLW1510]: `subprocess.run` without explicit `check` argument
  --> src/mdtest_snippet.py:13:1
   |
13 | subprocess.run(["ls"], **kwargs)
   | ^^^^^^^^^^^^^^
help: Add explicit `check=False`
   |
12 | # snapshot: subprocess-run-without-check
   - subprocess.run(["ls"], **kwargs)
13 + subprocess.run(["ls"], check=False, **kwargs)
14 | subprocess.run("ls", check=True)
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

Explicit `check=True` or `check=False` is accepted; unrelated receivers and attributes are ignored.

```py
subprocess.run("ls", check=True)
subprocess.run("ls", check=False)
subprocess.run("ls", shell=True, check=True)
subprocess.run("ls", shell=True, check=False)
foo.run("ls")  # Not a subprocess.run call.
subprocess.bar("ls")  # Not a subprocess.run call.
```
