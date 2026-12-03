# `start-process-with-a-shell` (`S605`)

```toml
target-version = "py315"
lint.select = ["S605"]
```

## Shell processes

Calls that start a shell are reported across `os`, `popen2`, `commands`, and `subprocess`, even for
a literal command.

```py
import os
import subprocess

import commands
import popen2

# Check all shell functions.
# snapshot: start-process-with-a-shell
os.system("true")
# error: [start-process-with-a-shell] "Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`"
os.popen("true")
# error: [start-process-with-a-shell] "Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`"
os.popen2("true")
# error: [start-process-with-a-shell] "Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`"
os.popen3("true")
# error: [start-process-with-a-shell] "Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`"
os.popen4("true")
# snapshot: start-process-with-a-shell
popen2.popen2("true")
# error: [start-process-with-a-shell] "Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`"
popen2.popen3("true")
# error: [start-process-with-a-shell] "Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`"
popen2.popen4("true")
# error: [start-process-with-a-shell] "Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`"
popen2.Popen3("true")
# error: [start-process-with-a-shell] "Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`"
popen2.Popen4("true")
# snapshot: start-process-with-a-shell
commands.getoutput("true")
# error: [start-process-with-a-shell] "Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`"
commands.getstatusoutput("true")
# snapshot: start-process-with-a-shell
subprocess.getoutput("true")
# error: [start-process-with-a-shell] "Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`"
subprocess.getstatusoutput("true")
```

```snapshot
error[S605]: Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`
 --> src/mdtest_snippet.py:9:1
  |
9 | os.system("true")
  | ^^^^^^^^^


error[S605]: Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`
  --> src/mdtest_snippet.py:19:1
   |
19 | popen2.popen2("true")
   | ^^^^^^^^^^^^^


error[S605]: Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`
  --> src/mdtest_snippet.py:29:1
   |
29 | commands.getoutput("true")
   | ^^^^^^^^^^^^^^^^^^


error[S605]: Starting a process with a shell: seems safe, but may be changed in the future; consider rewriting without `shell`
  --> src/mdtest_snippet.py:33:1
   |
33 | subprocess.getoutput("true")
   | ^^^^^^^^^^^^^^^^^^^^
```

A command supplied through a variable or list receives the stronger injection warning.

```py
var_string = "true"
# snapshot: start-process-with-a-shell
os.system(var_string)
# error: [start-process-with-a-shell] "Starting a process with a shell, possible injection detected"
os.system([var_string])
# error: [start-process-with-a-shell] "Starting a process with a shell, possible injection detected"
os.system([var_string, ""])
```

```snapshot
error[S605]: Starting a process with a shell, possible injection detected
  --> src/mdtest_snippet.py:38:1
   |
38 | os.system(var_string)
   | ^^^^^^^^^
```
