# `start-process-with-no-shell` (`S606`)

```toml
target-version = "py315"
lint.select = ["S606"]
```

## Processes without a shell

The `os.exec`, `os.spawn`, and `os.startfile` family is reported for review even though it does not
start a shell.

```py
import os

# Check all shell functions.
# snapshot: start-process-with-no-shell
os.execl("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.execle("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.execlp("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.execlpe("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.execv("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.execve("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.execvp("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.execvpe("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.spawnl("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.spawnle("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.spawnlp("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.spawnlpe("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.spawnv("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.spawnve("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.spawnvp("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.spawnvpe("true")
# error: [start-process-with-no-shell] "Starting a process without a shell"
os.startfile("true")
```

```snapshot
error[S606]: Starting a process without a shell
 --> src/mdtest_snippet.py:5:1
  |
5 | os.execl("true")
  | ^^^^^^^^
```
