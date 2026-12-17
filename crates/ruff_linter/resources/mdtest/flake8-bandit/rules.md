# `flake8-bandit`

Subprocess checks recognize positional and keyword command arguments. The regressions for
<https://github.com/astral-sh/ruff/issues/27631> also treat `*args` as untrusted.

## `subprocess-popen-with-shell-equals-true` (`S602`)

```toml
[lint]
select = ["S602"]
```

```py
from subprocess import Popen, call, check_call, check_output, run

Popen(args="true", shell=True)  # error: [subprocess-popen-with-shell-equals-true]
call(args="true", shell=True)  # error: [subprocess-popen-with-shell-equals-true]
check_call(args="true", shell=True)  # error: [subprocess-popen-with-shell-equals-true]
# error: [subprocess-popen-with-shell-equals-true]
check_output(args="true", shell=True)
run(args="true", shell=True)  # error: [subprocess-popen-with-shell-equals-true]

var_string = "true"
Popen(args=var_string, shell=True)  # error: [subprocess-popen-with-shell-equals-true]

cmd = input()
Popen(*cmd, shell=True)  # error: [subprocess-popen-with-shell-equals-true]
```

## `subprocess-without-shell-equals-true` (`S603`)

```toml
[lint]
select = ["S603"]
```

```py
from subprocess import Popen, call, check_call, check_output, run

a = input()

Popen(args=a, shell=False)  # error: [subprocess-without-shell-equals-true]
call(args=a, shell=False)  # error: [subprocess-without-shell-equals-true]
check_call(args=a, shell=False)  # error: [subprocess-without-shell-equals-true]
check_output(args=a, shell=False)  # error: [subprocess-without-shell-equals-true]
run(args=a, shell=False)  # error: [subprocess-without-shell-equals-true]
check_output(args=[a], shell=False)  # error: [subprocess-without-shell-equals-true]
run(*a)  # error: [subprocess-without-shell-equals-true]
run(args=["true"])
```

## `start-process-with-partial-path` (`S607`)

```toml
[lint]
select = ["S607"]
```

```py
import os
import subprocess

os.spawnv(mode=os.P_WAIT, file="/bin/ls", args=["ls"])
subprocess.run(args="git status")  # error: [start-process-with-partial-path]
```

## `unix-command-wildcard-injection` (`S609`)

```toml
[lint]
select = ["S609"]
```

```py
import subprocess

# error: [unix-command-wildcard-injection]
subprocess.Popen(args="chmod -R 777 *", shell=True)
```

## Shell-enabled subprocess calls

```toml
target-version = "py315"
lint.select = ["S602"]
```

Calls to the supported subprocess wrappers with `shell=True` are reported even for literal commands.

```py
from subprocess import Popen, call, check_call, check_output, run

# Check different Popen wrappers are checked.
# snapshot: subprocess-popen-with-shell-equals-true
Popen("true", shell=True)
# error: [subprocess-popen-with-shell-equals-true] "`subprocess` call with `shell=True` seems safe, but may be changed in the future; consider rewriting without `shell`"
call("true", shell=True)
# error: [subprocess-popen-with-shell-equals-true] "`subprocess` call with `shell=True` seems safe, but may be changed in the future; consider rewriting without `shell`"
check_call("true", shell=True)
# error: [subprocess-popen-with-shell-equals-true] "`subprocess` call with `shell=True` seems safe, but may be changed in the future; consider rewriting without `shell`"
check_output("true", shell=True)
# error: [subprocess-popen-with-shell-equals-true] "`subprocess` call with `shell=True` seems safe, but may be changed in the future; consider rewriting without `shell`"
run("true", shell=True)
```

```snapshot
error[S602]: `subprocess` call with `shell=True` seems safe, but may be changed in the future; consider rewriting without `shell`
 --> src/mdtest_snippet.py:5:1
  |
5 | Popen("true", shell=True)
  | ^^^^^
```

Other known-truthy shell values receive a separate message.

```py
# snapshot: subprocess-popen-with-shell-equals-true
Popen("true", shell=1)
# error: [subprocess-popen-with-shell-equals-true] "`subprocess` call with truthy `shell` seems safe, but may be changed in the future; consider rewriting without `shell`"
Popen("true", shell=[1])
# error: [subprocess-popen-with-shell-equals-true] "`subprocess` call with truthy `shell` seems safe, but may be changed in the future; consider rewriting without `shell`"
Popen("true", shell={1: 1})
# error: [subprocess-popen-with-shell-equals-true] "`subprocess` call with truthy `shell` seems safe, but may be changed in the future; consider rewriting without `shell`"
Popen("true", shell=(1,))
```

```snapshot
error[S602]: `subprocess` call with truthy `shell` seems safe, but may be changed in the future; consider rewriting without `shell`
  --> src/mdtest_snippet.py:15:1
   |
15 | Popen("true", shell=1)
   | ^^^^^
```

Commands supplied through variables or lists receive the stronger security warning.

```py
var_string = "true"
# snapshot: subprocess-popen-with-shell-equals-true
Popen(var_string, shell=True)
# error: [subprocess-popen-with-shell-equals-true] "`subprocess` call with `shell=True` identified, security issue"
Popen([var_string], shell=True)
# error: [subprocess-popen-with-shell-equals-true] "`subprocess` call with `shell=True` identified, security issue"
Popen([var_string, ""], shell=True)
```

```snapshot
error[S602]: `subprocess` call with `shell=True` identified, security issue
  --> src/mdtest_snippet.py:24:1
   |
24 | Popen(var_string, shell=True)
   | ^^^^^
```

Empty or dynamically merged dictionary displays are not known to be truthy.

```py
Popen("true", shell={**{}})
Popen("true", shell={**{**{}}})


# Check pattern with merged defaults/configs
class ShellConfig:
    def __init__(self):
        self.shell_defaults = {}

    def fetch_shell_config(self, username):
        return {}

    def run(self, username):
        Popen(
            "true", shell={**self.shell_defaults, **self.fetch_shell_config(username)}
        )
```

Generators, lambdas, and nonempty f-strings are known to be truthy.

```py
# error: [subprocess-popen-with-shell-equals-true] "`subprocess` call with truthy `shell` seems safe, but may be changed in the future; consider rewriting without `shell`"
Popen("true", shell=(i for i in ()))
# error: [subprocess-popen-with-shell-equals-true] "`subprocess` call with truthy `shell` seems safe, but may be changed in the future; consider rewriting without `shell`"
Popen("true", shell=lambda: 0)
# error: [subprocess-popen-with-shell-equals-true] "`subprocess` call with truthy `shell` seems safe, but may be changed in the future; consider rewriting without `shell`"
Popen("true", shell=f"{b''}")
x = 1
# error: [subprocess-popen-with-shell-equals-true] "`subprocess` call with truthy `shell` seems safe, but may be changed in the future; consider rewriting without `shell`"
Popen("true", shell=f"{x=}")
```

## Untrusted subprocess commands

```toml
target-version = "py315"
lint.select = ["S603"]
```

An untrusted command is reported when the subprocess call’s `shell` value is not known to be truthy.

```py
from subprocess import Popen, call, check_call, check_output, run

# Different Popen wrappers are checked.
a = input()
# snapshot: subprocess-without-shell-equals-true
Popen(a, shell=False)
# error: [subprocess-without-shell-equals-true] "`subprocess` call: check for execution of untrusted input"
call(a, shell=False)
# error: [subprocess-without-shell-equals-true] "`subprocess` call: check for execution of untrusted input"
check_call(a, shell=False)
# error: [subprocess-without-shell-equals-true] "`subprocess` call: check for execution of untrusted input"
check_output(a, shell=False)
# error: [subprocess-without-shell-equals-true] "`subprocess` call: check for execution of untrusted input"
run(a, shell=False)
```

```snapshot
error[S603]: `subprocess` call: check for execution of untrusted input
 --> src/mdtest_snippet.py:6:1
  |
6 | Popen(a, shell=False)
  | ^^^^^
```

Falsey, omitted, and unknown `shell` values follow the same check.

```py
# error: [subprocess-without-shell-equals-true] "`subprocess` call: check for execution of untrusted input"
Popen(a, shell=0)
# error: [subprocess-without-shell-equals-true] "`subprocess` call: check for execution of untrusted input"
Popen(a, shell=[])
# error: [subprocess-without-shell-equals-true] "`subprocess` call: check for execution of untrusted input"
Popen(a, shell={})
# error: [subprocess-without-shell-equals-true] "`subprocess` call: check for execution of untrusted input"
Popen(a, shell=None)

# error: [subprocess-without-shell-equals-true] "`subprocess` call: check for execution of untrusted input"
Popen(a, shell=True if True else False)

# No value is also caught.
# error: [subprocess-without-shell-equals-true] "`subprocess` call: check for execution of untrusted input"
Popen(a)
```

Literal command arguments are treated as trusted.

```py
run("true")
Popen(["true"])
Popen("true", shell=False)
call("true", shell=False)
check_call("true", shell=False)
check_output("true", shell=False)
run("true", shell=False)
```

A command stored in a variable is not trusted, while an immediately used named expression with a
literal value is accepted.

```py
cmd = ["true"]
# error: [subprocess-without-shell-equals-true] "`subprocess` call: check for execution of untrusted input"
run(cmd)

# Instant named expressions are fine.
run(c := "true")

# But non-instant are not.
(e := "echo")
# error: [subprocess-without-shell-equals-true] "`subprocess` call: check for execution of untrusted input"
run(e)
```

Tuple literals and commands based on `sys.executable` are trusted.

```py
check_output(("literal", "cmd", "using", "tuple"), text=True)
Popen(("literal", "cmd", "using", "tuple"))

# https://github.com/astral-sh/ruff/issues/24084
# sys.executable is trusted
import sys

run([sys.executable, "-m", "pip", "install", "ruff"], check=True)
Popen([sys.executable, "-m", "pip"])
run(sys.executable)
check_output((sys.executable, "-m", "pip"))
```

## Partial executable paths

```toml
target-version = "py315"
lint.select = ["S607"]
```

Only resolved process-launch functions are checked; these `subprocess` names have not been imported
yet.

```py
import os

# Check all functions.
subprocess.Popen("true")
subprocess.call("true")
subprocess.check_call("true")
subprocess.check_output("true")
subprocess.run("true")
```

A bare executable name passed to `os` shell-launch functions is reported. Unresolved `popen2`
and `commands` references are accepted.

```py
# snapshot: start-process-with-partial-path
os.system("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.popen("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.popen2("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.popen3("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.popen4("true")
popen2.popen2("true")
popen2.popen3("true")
popen2.popen4("true")
popen2.Popen3("true")
popen2.Popen4("true")
commands.getoutput("true")
commands.getstatusoutput("true")
```

```snapshot
error[S607]: Starting a process with a partial executable path
  --> src/mdtest_snippet.py:10:11
   |
10 | os.system("true")
   |           ^^^^^^
```

The same check applies to `os.exec` functions.

```py
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.execl("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.execle("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.execlp("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.execlpe("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.execv("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.execve("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.execvp("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.execvpe("true")
```

It also applies to `os.spawn` and `os.startfile`.

```py
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.spawnl("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.spawnle("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.spawnlp("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.spawnlpe("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.spawnv("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.spawnve("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.spawnvp("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.spawnvpe("true")
# error: [start-process-with-partial-path] "Starting a process with a partial executable path"
os.startfile("true")
```

Absolute and explicitly relative paths are accepted, including a Windows path.

```py
os.system("/bin/ls")
os.system("./bin/ls")
os.system(["/bin/ls"])
os.system(["/bin/ls", "/tmp"])
os.system(r"C:\\bin\ls")
```

The executable in a tuple command is checked once `subprocess` is imported.

```py
import subprocess

# snapshot: start-process-with-partial-path
subprocess.run(("echo", "foo"))
```

```snapshot
error[S607]: Starting a process with a partial executable path
  --> src/mdtest_snippet.py:68:16
   |
68 | subprocess.run(("echo", "foo"))
   |                ^^^^^^^^^^^^^^^
```

## Wildcard command arguments

```toml
target-version = "py315"
lint.select = ["S609"]
```

A wildcard in an argument to a recognized shell command is reported for string and list command
forms.

```py
import os
import subprocess

# snapshot: unix-command-wildcard-injection
os.popen("chmod +w foo*")
# error: [unix-command-wildcard-injection] "Possible wildcard injection in call due to `*` usage"
subprocess.Popen("/bin/chown root: *", shell=True)
# snapshot: unix-command-wildcard-injection
subprocess.Popen(["/usr/local/bin/rsync", "*", "some_where:"], shell=True)
subprocess.Popen("/usr/local/bin/rsync * no_injection_here:")
# error: [unix-command-wildcard-injection] "Possible wildcard injection in call due to `*` usage"
os.system("tar cf foo.tar bar/*")
```

```snapshot
error[S609]: Possible wildcard injection in call due to `*` usage
 --> src/mdtest_snippet.py:5:10
  |
5 | os.popen("chmod +w foo*")
  |          ^^^^^^^^^^^^^^^


error[S609]: Possible wildcard injection in call due to `*` usage
 --> src/mdtest_snippet.py:9:18
  |
9 | subprocess.Popen(["/usr/local/bin/rsync", "*", "some_where:"], shell=True)
  |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Other known-truthy shell values are checked; empty dictionary displays are accepted.

```py
subprocess.Popen(["chmod", "+w", "*.py"], shell={**{}})
subprocess.Popen(["chmod", "+w", "*.py"], shell={**{**{}}})

# Additional truthiness cases for generator, lambda, and f-strings
# error: [unix-command-wildcard-injection] "Possible wildcard injection in call due to `*` usage"
subprocess.Popen("chmod +w foo*", shell=(i for i in ()))
# error: [unix-command-wildcard-injection] "Possible wildcard injection in call due to `*` usage"
subprocess.Popen("chmod +w foo*", shell=lambda: 0)
# error: [unix-command-wildcard-injection] "Possible wildcard injection in call due to `*` usage"
subprocess.Popen("chmod +w foo*", shell=f"{b''}")
x = 1
# error: [unix-command-wildcard-injection] "Possible wildcard injection in call due to `*` usage"
subprocess.Popen("chmod +w foo*", shell=f"{x=}")
```
