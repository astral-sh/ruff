# Blocking subprocess calls in async functions (`ASYNC220`–`ASYNC222`)

```toml
target-version = "py315"
lint.select = ["ASYNC220", "ASYNC221", "ASYNC222"]
```

## Running a process

```toml
target-version = "py315"
lint.select = ["ASYNC221"]
```

Both `subprocess.run` and `subprocess.call` wait for the process to finish. We check the
specific function being called, so an unrelated attribute on `subprocess` is fine.

```py
import subprocess


async def func():
    subprocess.run("foo")  # snapshot: run-process-in-async-function


async def func():
    subprocess.call("foo")  # snapshot: run-process-in-async-function


async def func():
    subprocess.foo(0)  # OK
```

```snapshot
error[ASYNC221]: Async functions should not run processes with blocking methods
 --> src/mdtest_snippet.py:5:5
  |
5 |     subprocess.run("foo")  # snapshot: run-process-in-async-function
  |     ^^^^^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
 --> src/mdtest_snippet.py:9:5
  |
9 |     subprocess.call("foo")  # snapshot: run-process-in-async-function
  |     ^^^^^^^^^^^^^^^
```

## Waiting for a process

```toml
target-version = "py315"
lint.select = ["ASYNC222"]
```

Waiting for an existing process can also block the event loop.

```py
import os


async def func():
    os.wait4(10)  # snapshot: wait-for-process-in-async-function


async def func():
    os.wait(12)  # snapshot: wait-for-process-in-async-function
```

```snapshot
error[ASYNC222]: Async functions should not wait on processes with blocking methods
 --> src/mdtest_snippet.py:5:5
  |
5 |     os.wait4(10)  # snapshot: wait-for-process-in-async-function
  |     ^^^^^^^^

error[ASYNC222]: Async functions should not wait on processes with blocking methods
 --> src/mdtest_snippet.py:9:5
  |
9 |     os.wait(12)  # snapshot: wait-for-process-in-async-function
  |     ^^^^^^^
```

## Creating a process

```toml
target-version = "py315"
lint.select = ["ASYNC220"]
```

Even opening a pipe to a new process can block before we read from it.

```py
import os


async def read_output():
    return os.popen("ls")  # error: [create-subprocess-in-async-function]
```

## Creating, running and waiting for processes

The argument to `async_fun` is evaluated before we can await the result. Wrapping a blocking
call in an `await` expression doesn't make the call asynchronous.

For the `os.spawn*` calls below, we distinguish starting a process from running it to completion
by looking for `os.P_WAIT`. We check the mode whether it's passed by position or by keyword.

```py
import os
import subprocess


async def foo():
    await async_fun(
        subprocess.getoutput()  # snapshot: run-process-in-async-function
    )
    subprocess.Popen()  # snapshot: create-subprocess-in-async-function
    os.system()  # snapshot: run-process-in-async-function

    system()
    os.system.anything()
    os.anything()

    subprocess.run()  # snapshot: run-process-in-async-function
    subprocess.call()  # snapshot: run-process-in-async-function
    subprocess.check_call()  # snapshot: run-process-in-async-function
    subprocess.check_output()  # snapshot: run-process-in-async-function
    subprocess.getoutput()  # snapshot: run-process-in-async-function
    subprocess.getstatusoutput()  # snapshot: run-process-in-async-function

    await async_fun(
        subprocess.getoutput()  # snapshot: run-process-in-async-function
    )

    subprocess.anything()
    subprocess.foo()
    subprocess.bar.foo()
    subprocess()

    os.posix_spawn()  # snapshot: run-process-in-async-function
    os.posix_spawnp()  # snapshot: run-process-in-async-function

    os.spawn()
    os.spawn
    os.spawnllll()

    # With no mode argument, we treat these calls like calls with os.P_WAIT.
    os.spawnl()  # snapshot: run-process-in-async-function
    os.spawnle()  # snapshot: run-process-in-async-function
    os.spawnlp()  # snapshot: run-process-in-async-function
    os.spawnlpe()  # snapshot: run-process-in-async-function
    os.spawnv()  # snapshot: run-process-in-async-function
    os.spawnve()  # snapshot: run-process-in-async-function
    os.spawnvp()  # snapshot: run-process-in-async-function
    os.spawnvpe()  # snapshot: run-process-in-async-function

    P_NOWAIT = os.P_NOWAIT

    # Creating a process without waiting for it is still a blocking operation.
    os.spawnl(os.P_NOWAIT)  # snapshot: create-subprocess-in-async-function
    os.spawnl(P_NOWAIT)  # snapshot: create-subprocess-in-async-function
    os.spawnl(mode=os.P_NOWAIT)  # snapshot: create-subprocess-in-async-function
    os.spawnl(mode=P_NOWAIT)  # snapshot: create-subprocess-in-async-function

    P_WAIT = os.P_WAIT

    # We recognize P_WAIT both as an attribute and through a local alias.
    os.spawnl(P_WAIT)  # snapshot: run-process-in-async-function
    os.spawnl(mode=os.P_WAIT)  # snapshot: run-process-in-async-function
    os.spawnl(mode=P_WAIT)  # snapshot: run-process-in-async-function

    # We do not evaluate arbitrary mode arguments, even integer literals.
    os.spawnl(0)  # snapshot: create-subprocess-in-async-function
    os.spawnl(1)  # snapshot: create-subprocess-in-async-function
    os.spawnl(foo())  # snapshot: create-subprocess-in-async-function

    # These calls wait for a process that already exists.
    os.wait()  # snapshot: wait-for-process-in-async-function
    os.wait3()  # snapshot: wait-for-process-in-async-function
    os.wait4()  # snapshot: wait-for-process-in-async-function
    os.waitid()  # snapshot: wait-for-process-in-async-function
    os.waitpid()  # snapshot: wait-for-process-in-async-function

    os.waitpi()
    os.waiti()
```

```snapshot
error[ASYNC221]: Async functions should not run processes with blocking methods
 --> src/mdtest_snippet.py:7:9
  |
7 |         subprocess.getoutput()  # snapshot: run-process-in-async-function
  |         ^^^^^^^^^^^^^^^^^^^^

error[ASYNC220]: Async functions should not create subprocesses with blocking methods
 --> src/mdtest_snippet.py:9:5
  |
9 |     subprocess.Popen()  # snapshot: create-subprocess-in-async-function
  |     ^^^^^^^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:10:5
   |
10 |     os.system()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:16:5
   |
16 |     subprocess.run()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:17:5
   |
17 |     subprocess.call()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:18:5
   |
18 |     subprocess.check_call()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^^^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:19:5
   |
19 |     subprocess.check_output()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^^^^^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:20:5
   |
20 |     subprocess.getoutput()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:21:5
   |
21 |     subprocess.getstatusoutput()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:24:9
   |
24 |         subprocess.getoutput()  # snapshot: run-process-in-async-function
   |         ^^^^^^^^^^^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:32:5
   |
32 |     os.posix_spawn()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:33:5
   |
33 |     os.posix_spawnp()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:40:5
   |
40 |     os.spawnl()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:41:5
   |
41 |     os.spawnle()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:42:5
   |
42 |     os.spawnlp()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:43:5
   |
43 |     os.spawnlpe()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:44:5
   |
44 |     os.spawnv()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:45:5
   |
45 |     os.spawnve()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:46:5
   |
46 |     os.spawnvp()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:47:5
   |
47 |     os.spawnvpe()  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^^^

error[ASYNC220]: Async functions should not create subprocesses with blocking methods
  --> src/mdtest_snippet.py:52:5
   |
52 |     os.spawnl(os.P_NOWAIT)  # snapshot: create-subprocess-in-async-function
   |     ^^^^^^^^^

error[ASYNC220]: Async functions should not create subprocesses with blocking methods
  --> src/mdtest_snippet.py:53:5
   |
53 |     os.spawnl(P_NOWAIT)  # snapshot: create-subprocess-in-async-function
   |     ^^^^^^^^^

error[ASYNC220]: Async functions should not create subprocesses with blocking methods
  --> src/mdtest_snippet.py:54:5
   |
54 |     os.spawnl(mode=os.P_NOWAIT)  # snapshot: create-subprocess-in-async-function
   |     ^^^^^^^^^

error[ASYNC220]: Async functions should not create subprocesses with blocking methods
  --> src/mdtest_snippet.py:55:5
   |
55 |     os.spawnl(mode=P_NOWAIT)  # snapshot: create-subprocess-in-async-function
   |     ^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:60:5
   |
60 |     os.spawnl(P_WAIT)  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:61:5
   |
61 |     os.spawnl(mode=os.P_WAIT)  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^

error[ASYNC221]: Async functions should not run processes with blocking methods
  --> src/mdtest_snippet.py:62:5
   |
62 |     os.spawnl(mode=P_WAIT)  # snapshot: run-process-in-async-function
   |     ^^^^^^^^^

error[ASYNC220]: Async functions should not create subprocesses with blocking methods
  --> src/mdtest_snippet.py:65:5
   |
65 |     os.spawnl(0)  # snapshot: create-subprocess-in-async-function
   |     ^^^^^^^^^

error[ASYNC220]: Async functions should not create subprocesses with blocking methods
  --> src/mdtest_snippet.py:66:5
   |
66 |     os.spawnl(1)  # snapshot: create-subprocess-in-async-function
   |     ^^^^^^^^^

error[ASYNC220]: Async functions should not create subprocesses with blocking methods
  --> src/mdtest_snippet.py:67:5
   |
67 |     os.spawnl(foo())  # snapshot: create-subprocess-in-async-function
   |     ^^^^^^^^^

error[ASYNC222]: Async functions should not wait on processes with blocking methods
  --> src/mdtest_snippet.py:70:5
   |
70 |     os.wait()  # snapshot: wait-for-process-in-async-function
   |     ^^^^^^^

error[ASYNC222]: Async functions should not wait on processes with blocking methods
  --> src/mdtest_snippet.py:71:5
   |
71 |     os.wait3()  # snapshot: wait-for-process-in-async-function
   |     ^^^^^^^^

error[ASYNC222]: Async functions should not wait on processes with blocking methods
  --> src/mdtest_snippet.py:72:5
   |
72 |     os.wait4()  # snapshot: wait-for-process-in-async-function
   |     ^^^^^^^^

error[ASYNC222]: Async functions should not wait on processes with blocking methods
  --> src/mdtest_snippet.py:73:5
   |
73 |     os.waitid()  # snapshot: wait-for-process-in-async-function
   |     ^^^^^^^^^

error[ASYNC222]: Async functions should not wait on processes with blocking methods
  --> src/mdtest_snippet.py:74:5
   |
74 |     os.waitpid()  # snapshot: wait-for-process-in-async-function
   |     ^^^^^^^^^^
```
