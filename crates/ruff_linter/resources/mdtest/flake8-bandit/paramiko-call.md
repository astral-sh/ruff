# `paramiko-call` (`S601`)

```toml
target-version = "py315"
lint.select = ["S601"]
```

## Remote commands

A Paramiko command execution call is reported for review of its shell input.

```py
import paramiko

# snapshot: paramiko-call
paramiko.exec_command("something; really; unsafe")
```

```snapshot
error[S601]: Possible shell injection via Paramiko call; check inputs are properly sanitized
 --> src/mdtest_snippet.py:4:1
  |
4 | paramiko.exec_command("something; really; unsafe")
  | ^^^^^^^^^^^^^^^^^^^^^
```
