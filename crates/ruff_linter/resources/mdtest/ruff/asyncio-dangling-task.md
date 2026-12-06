# `asyncio-dangling-task` (`RUF006`)

```toml
target-version = "py315"
lint.select = ["RUF006"]
```

## Keeping task references

Discarding a task created by `asyncio.create_task` or `asyncio.ensure_future` is reported.

```py
import asyncio


def f():
    # snapshot: asyncio-dangling-task
    asyncio.create_task(coordinator.ws_connect())  # Error


def f():
    # snapshot: asyncio-dangling-task
    asyncio.ensure_future(coordinator.ws_connect())  # Error
```

```snapshot
error[RUF006]: Store a reference to the return value of `asyncio.create_task`
 --> src/mdtest_snippet.py:6:5
  |
6 |     asyncio.create_task(coordinator.ws_connect())  # Error
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[RUF006]: Store a reference to the return value of `asyncio.ensure_future`
  --> src/mdtest_snippet.py:11:5
   |
11 |     asyncio.ensure_future(coordinator.ws_connect())  # Error
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Keeping tasks in a set creates strong references; a callback can remove completed tasks.

```py
def f():
    background_tasks = set()

    for i in range(10):
        task = asyncio.create_task(some_coro(param=i))

        # Add task to the set. This creates a strong reference.
        background_tasks.add(task)

        # To prevent keeping references to finished tasks forever,
        # make each task remove its own reference from the set after
        # completion:
        task.add_done_callback(background_tasks.discard)


def f():
    background_tasks = set()

    for i in range(10):
        task = asyncio.ensure_future(some_coro(param=i))

        # Add task to the set. This creates a strong reference.
        background_tasks.add(task)

        # To prevent keeping references to finished tasks forever,
        # make each task remove its own reference from the set after
        # completion:
        task.add_done_callback(background_tasks.discard)
```

Storing tasks in an attribute, container, or comprehension is accepted.

```py
def f():
    ctx.task = asyncio.create_task(make_request())


def f():
    tasks.append(asyncio.create_task(self._populate_collection(coll, coll_info)))


def f():
    asyncio.wait([asyncio.create_task(client.close()) for client in clients.values()])


def f():
    tasks = [asyncio.create_task(task) for task in tasks]
```

A local or annotated task binding is reported when it is never referenced.

```py
def f():
    # snapshot: asyncio-dangling-task
    task = asyncio.create_task(coordinator.ws_connect())


def f():
    loop = asyncio.get_running_loop()
    # snapshot: asyncio-dangling-task
    task: asyncio.Task = loop.create_task(coordinator.ws_connect())
```

```snapshot
error[RUF006]: Store a reference to the return value of `asyncio.create_task`
  --> src/mdtest_snippet.py:56:12
   |
56 |     task = asyncio.create_task(coordinator.ws_connect())
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[RUF006]: Store a reference to the return value of `loop.create_task`
  --> src/mdtest_snippet.py:62:26
   |
62 |     task: asyncio.Task = loop.create_task(coordinator.ws_connect())
   |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Referencing, awaiting, or passing the task is accepted, even if the callee does not retain it.

```py
def f():
    task = asyncio.create_task(coordinator.ws_connect())
    background_tasks.add(task)


async def f():
    task = asyncio.create_task(coordinator.ws_connect())
    await task


def f():
    do_nothing_with_the_task(asyncio.create_task(coordinator.ws_connect()))
```

An unused task from a resolved event loop is reported. An unresolved receiver is not.

```py
def f():
    loop = asyncio.get_running_loop()
    # snapshot: asyncio-dangling-task
    loop.create_task(coordinator.ws_connect())  # Error


def f():
    loop.create_task(coordinator.ws_connect())
```

```snapshot
error[RUF006]: Store a reference to the return value of `loop.create_task`
  --> src/mdtest_snippet.py:78:5
   |
78 |     loop.create_task(coordinator.ws_connect())  # Error
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Unrelated loop methods and an awaited chained assignment are accepted.

```py
def f():
    loop = asyncio.get_running_loop()
    loop.do_thing(coordinator.ws_connect())


async def f():
    task = unused = asyncio.create_task(coordinator.ws_connect())
    await task
```

An unreferenced chained assignment and a subscript assignment are not reported.

```py
async def f():
    task = unused = asyncio.create_task(coordinator.ws_connect())


async def f():
    task[i] = asyncio.create_task(coordinator.ws_connect())
```

Tasks awaited after branching or from a `finally` suite are accepted.

```py
async def f(x: int):
    if x > 0:
        task = asyncio.create_task(make_request())
    else:
        task = asyncio.create_task(make_request())
    await task


async def f(x: bool):
    if x:
        t = asyncio.create_task(asyncio.sleep(1))
    else:
        t = None
    try:
        await asyncio.sleep(1)
    finally:
        if t:
            await t
```

A branch-local task that is never referenced is reported.

```py
async def f(x: bool):
    if x:
        # error: 13 [asyncio-dangling-task] "Store a reference to the return value of `asyncio.create_task`"
        t = asyncio.create_task(asyncio.sleep(1))
    else:
        t = None
```

Assigning the task to a global is accepted.

```py
async def f(x: bool):
    global T

    if x:
        T = asyncio.create_task(asyncio.sleep(1))
    else:
        T = None
```

Tasks created by either `new_event_loop` or `get_event_loop` are recognized.

```py
def f():
    loop = asyncio.new_event_loop()
    # snapshot: asyncio-dangling-task
    loop.create_task(main())  # Error


def f():
    loop = asyncio.get_event_loop()
    # error: 5 [asyncio-dangling-task] "Store a reference to the return value of `loop.create_task`"
    loop.create_task(main())  # Error
```

```snapshot
error[RUF006]: Store a reference to the return value of `loop.create_task`
   --> src/mdtest_snippet.py:131:5
    |
131 |     loop.create_task(main())  # Error
    |     ^^^^^^^^^^^^^^^^^^^^^^^^
```

Task assignments to global names are accepted with either event-loop constructor.

```py
def f():
    global task
    loop = asyncio.new_event_loop()
    task = loop.create_task(main())  # ok


def f():
    global task
    loop = asyncio.get_event_loop()
    task = loop.create_task(main())  # ok
```

A lambda may return a task directly, through a nested lambda, or in a comprehension.

```py
f = lambda *args: asyncio.create_task(foo())
f = lambda *args: lambda *args: asyncio.create_task(foo())
f = lambda *args: [asyncio.create_task(foo()) for x in args]
```
