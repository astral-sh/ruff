# `long-sleep-not-forever` (`ASYNC116`)

```toml
target-version = "py315"
lint.select = ["ASYNC116"]
```

## Long sleeps

A Trio sleep longer than 24 hours has an unsafe fix to `sleep_forever`. The boundary, nonliteral
values, and unsupported argument types are accepted.

```py
# type: ignore
# ASYNCIO_NO_ERROR - no asyncio.sleep_forever, so check intentionally doesn't trigger.
import math
from math import inf

async def import_trio():
    import trio

    # These examples are probably not meant to ever wake up:
    await trio.sleep(100000)  # snapshot: long-sleep-not-forever

    # 'inf literal' overflow trick
    await trio.sleep(1e999)  # snapshot: long-sleep-not-forever

    await trio.sleep(86399)
    await trio.sleep(86400)
    await trio.sleep(86400.01)  # snapshot: long-sleep-not-forever
    # error: 11 [long-sleep-not-forever] "`trio.sleep()` with >24 hour interval should usually be `trio.sleep_forever()`"
    await trio.sleep(86401)

    await trio.sleep(-1)  # will raise a runtime error
    await trio.sleep(0)  # handled by different check

    # these ones _definitely_ never wake up (TODO)
    await trio.sleep(float("inf"))
    await trio.sleep(math.inf)
    await trio.sleep(inf)

    # don't require inf to be in math (TODO)
    await trio.sleep(np.inf)

    # don't evaluate expressions (TODO)
    one_day = 86401
    await trio.sleep(86400 + 1)
    await trio.sleep(60 * 60 * 24 + 1)
    await trio.sleep(foo())
    await trio.sleep(one_day)
    await trio.sleep(86400 + foo())
    await trio.sleep(86400 + ...)
    await trio.sleep("hello")
    await trio.sleep(...)
```

```snapshot
error[ASYNC116]: `trio.sleep()` with >24 hour interval should usually be `trio.sleep_forever()`
  --> src/mdtest_snippet.py:10:11
   |
10 |     await trio.sleep(100000)  # snapshot: long-sleep-not-forever
   |           ^^^^^^^^^^^^^^^^^^
help: Replace with `trio.sleep_forever()`
   |
9  |     # These examples are probably not meant to ever wake up:
   -     await trio.sleep(100000)  # snapshot: long-sleep-not-forever
10 +     await trio.sleep_forever()  # snapshot: long-sleep-not-forever
11 |
   |
note: This is an unsafe fix and may change runtime behavior


error[ASYNC116]: `trio.sleep()` with >24 hour interval should usually be `trio.sleep_forever()`
  --> src/mdtest_snippet.py:13:11
   |
13 |     await trio.sleep(1e999)  # snapshot: long-sleep-not-forever
   |           ^^^^^^^^^^^^^^^^^
help: Replace with `trio.sleep_forever()`
   |
12 |     # 'inf literal' overflow trick
   -     await trio.sleep(1e999)  # snapshot: long-sleep-not-forever
13 +     await trio.sleep_forever()  # snapshot: long-sleep-not-forever
14 |
   |
note: This is an unsafe fix and may change runtime behavior


error[ASYNC116]: `trio.sleep()` with >24 hour interval should usually be `trio.sleep_forever()`
  --> src/mdtest_snippet.py:17:11
   |
17 |     await trio.sleep(86400.01)  # snapshot: long-sleep-not-forever
   |           ^^^^^^^^^^^^^^^^^^^^
help: Replace with `trio.sleep_forever()`
   |
16 |     await trio.sleep(86400)
   -     await trio.sleep(86400.01)  # snapshot: long-sleep-not-forever
17 +     await trio.sleep_forever()  # snapshot: long-sleep-not-forever
18 |     # error: 11 [long-sleep-not-forever] "`trio.sleep()` with >24 hour interval should usually be `trio.sleep_forever()`"
   |
note: This is an unsafe fix and may change runtime behavior
```

The check also applies in a synchronous function and within another call.

```py
def not_async_fun():
    import trio

    # does not require the call to be awaited, nor in an async fun
    trio.sleep(86401)  # snapshot: long-sleep-not-forever
    # also checks that we don't break visit_Call
    trio.run(trio.sleep(86401))  # snapshot: long-sleep-not-forever
```

```snapshot
error[ASYNC116]: `trio.sleep()` with >24 hour interval should usually be `trio.sleep_forever()`
  --> src/mdtest_snippet.py:46:5
   |
46 |     trio.sleep(86401)  # snapshot: long-sleep-not-forever
   |     ^^^^^^^^^^^^^^^^^
help: Replace with `trio.sleep_forever()`
   |
45 |     # does not require the call to be awaited, nor in an async fun
   -     trio.sleep(86401)  # snapshot: long-sleep-not-forever
46 +     trio.sleep_forever()  # snapshot: long-sleep-not-forever
47 |     # also checks that we don't break visit_Call
   |
note: This is an unsafe fix and may change runtime behavior


error[ASYNC116]: `trio.sleep()` with >24 hour interval should usually be `trio.sleep_forever()`
  --> src/mdtest_snippet.py:48:14
   |
48 |     trio.run(trio.sleep(86401))  # snapshot: long-sleep-not-forever
   |              ^^^^^^^^^^^^^^^^^
help: Replace with `trio.sleep_forever()`
   |
47 |     # also checks that we don't break visit_Call
   -     trio.run(trio.sleep(86401))  # snapshot: long-sleep-not-forever
48 +     trio.run(trio.sleep_forever())  # snapshot: long-sleep-not-forever
49 | async def import_from_trio():
   |
note: This is an unsafe fix and may change runtime behavior
```

For a directly imported sleep function, the fix imports `sleep_forever` and replaces the reference.

```py
async def import_from_trio():
    from trio import sleep

    # catch from import
    await sleep(86401)  # snapshot: long-sleep-not-forever
```

```snapshot
error[ASYNC116]: `trio.sleep()` with >24 hour interval should usually be `trio.sleep_forever()`
  --> src/mdtest_snippet.py:53:11
   |
53 |     await sleep(86401)  # snapshot: long-sleep-not-forever
   |           ^^^^^^^^^^^^
help: Replace with `trio.sleep_forever()`
   |
4  | from math import inf
5  + from trio import sleep_forever
6  |
--------------------------------------------------------------------------------
53 |     # catch from import
   -     await sleep(86401)  # snapshot: long-sleep-not-forever
54 +     await sleep_forever()  # snapshot: long-sleep-not-forever
55 | async def import_anyio():
   |
note: This is an unsafe fix and may change runtime behavior
```

AnyIO has the corresponding sleep and `sleep_forever` behavior.

```py
async def import_anyio():
    import anyio

    # These examples are probably not meant to ever wake up:
    await anyio.sleep(100000)  # snapshot: long-sleep-not-forever

    # 'inf literal' overflow trick
    # error: 11 [long-sleep-not-forever] "`anyio.sleep()` with >24 hour interval should usually be `anyio.sleep_forever()`"
    await anyio.sleep(1e999)

    await anyio.sleep(86399)
    await anyio.sleep(86400)
    # error: 11 [long-sleep-not-forever] "`anyio.sleep()` with >24 hour interval should usually be `anyio.sleep_forever()`"
    await anyio.sleep(86400.01)
    # error: 11 [long-sleep-not-forever] "`anyio.sleep()` with >24 hour interval should usually be `anyio.sleep_forever()`"
    await anyio.sleep(86401)

    await anyio.sleep(-1)  # will raise a runtime error
    await anyio.sleep(0)  # handled by different check

    # these ones _definitely_ never wake up (TODO)
    await anyio.sleep(float("inf"))
    await anyio.sleep(math.inf)
    await anyio.sleep(inf)

    # don't require inf to be in math (TODO)
    await anyio.sleep(np.inf)

    # don't evaluate expressions (TODO)
    one_day = 86401
    await anyio.sleep(86400 + 1)
    await anyio.sleep(60 * 60 * 24 + 1)
    await anyio.sleep(foo())
    await anyio.sleep(one_day)
    await anyio.sleep(86400 + foo())
    await anyio.sleep(86400 + ...)
    await anyio.sleep("hello")
    await anyio.sleep(...)
```

```snapshot
error[ASYNC116]: `anyio.sleep()` with >24 hour interval should usually be `anyio.sleep_forever()`
  --> src/mdtest_snippet.py:58:11
   |
58 |     await anyio.sleep(100000)  # snapshot: long-sleep-not-forever
   |           ^^^^^^^^^^^^^^^^^^^
help: Replace with `anyio.sleep_forever()`
   |
57 |     # These examples are probably not meant to ever wake up:
   -     await anyio.sleep(100000)  # snapshot: long-sleep-not-forever
58 +     await anyio.sleep_forever()  # snapshot: long-sleep-not-forever
59 |
   |
note: This is an unsafe fix and may change runtime behavior
```

AnyIO calls are checked in synchronous and nested contexts too.

```py
def not_async_fun():
    import anyio

    # does not require the call to be awaited, nor in an async fun
    # error: 5 [long-sleep-not-forever] "`anyio.sleep()` with >24 hour interval should usually be `anyio.sleep_forever()`"
    anyio.sleep(86401)
    # also checks that we don't break visit_Call
    anyio.run(anyio.sleep(86401))  # snapshot: long-sleep-not-forever
```

```snapshot
error[ASYNC116]: `anyio.sleep()` with >24 hour interval should usually be `anyio.sleep_forever()`
  --> src/mdtest_snippet.py:99:15
   |
99 |     anyio.run(anyio.sleep(86401))  # snapshot: long-sleep-not-forever
   |               ^^^^^^^^^^^^^^^^^^
help: Replace with `anyio.sleep_forever()`
    |
98  |     # also checks that we don't break visit_Call
    -     anyio.run(anyio.sleep(86401))  # snapshot: long-sleep-not-forever
99  +     anyio.run(anyio.sleep_forever())  # snapshot: long-sleep-not-forever
100 | async def import_from_anyio():
    |
note: This is an unsafe fix and may change runtime behavior
```

A directly imported AnyIO sleep function receives an import-and-reference fix.

```py
async def import_from_anyio():
    from anyio import sleep

    # catch from import
    await sleep(86401)  # snapshot: long-sleep-not-forever
```

```snapshot
error[ASYNC116]: `anyio.sleep()` with >24 hour interval should usually be `anyio.sleep_forever()`
   --> src/mdtest_snippet.py:104:11
    |
104 |     await sleep(86401)  # snapshot: long-sleep-not-forever
    |           ^^^^^^^^^^^^
help: Replace with `anyio.sleep_forever()`
    |
4   | from math import inf
5   + from anyio import sleep_forever
6   |
--------------------------------------------------------------------------------
104 |     # catch from import
    -     await sleep(86401)  # snapshot: long-sleep-not-forever
105 +     await sleep_forever()  # snapshot: long-sleep-not-forever
106 | async def test_anyio_async116_helpers():
    |
note: This is an unsafe fix and may change runtime behavior
```

AnyIO recognizes the `delay` keyword; Trio recognizes `seconds`.

```py
async def test_anyio_async116_helpers():
    import anyio

    await anyio.sleep(delay=1)  # OK
    await anyio.sleep(seconds=1)  # OK

    await anyio.sleep(delay=86401)  # snapshot: long-sleep-not-forever
    await anyio.sleep(seconds=86401)  # OK

async def test_trio_async116_helpers():
    import trio

    await trio.sleep(seconds=1)  # OK
    await trio.sleep(delay=1)  # OK

    await trio.sleep(seconds=86401)  # snapshot: long-sleep-not-forever
    await trio.sleep(delay=86401)  # OK
```

```snapshot
error[ASYNC116]: `anyio.sleep()` with >24 hour interval should usually be `anyio.sleep_forever()`
   --> src/mdtest_snippet.py:111:11
    |
111 |     await anyio.sleep(delay=86401)  # snapshot: long-sleep-not-forever
    |           ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `anyio.sleep_forever()`
    |
110 |
    -     await anyio.sleep(delay=86401)  # snapshot: long-sleep-not-forever
111 +     await anyio.sleep_forever()  # snapshot: long-sleep-not-forever
112 |     await anyio.sleep(seconds=86401)  # OK
    |
note: This is an unsafe fix and may change runtime behavior


error[ASYNC116]: `trio.sleep()` with >24 hour interval should usually be `trio.sleep_forever()`
   --> src/mdtest_snippet.py:120:11
    |
120 |     await trio.sleep(seconds=86401)  # snapshot: long-sleep-not-forever
    |           ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `trio.sleep_forever()`
    |
119 |
    -     await trio.sleep(seconds=86401)  # snapshot: long-sleep-not-forever
120 +     await trio.sleep_forever()  # snapshot: long-sleep-not-forever
121 |     await trio.sleep(delay=86401)  # OK
    |
note: This is an unsafe fix and may change runtime behavior
```

Integers beyond the usual machine range are still compared against the threshold.

```py
async def _():
    import trio
    from trio import sleep

    # snapshot: long-sleep-not-forever
    await sleep(18446744073709551616)
    # snapshot: long-sleep-not-forever
    await trio.sleep(99999999999999999999)

```

```snapshot
error[ASYNC116]: `trio.sleep()` with >24 hour interval should usually be `trio.sleep_forever()`
   --> src/mdtest_snippet.py:127:11
    |
127 |     await sleep(18446744073709551616)
    |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `trio.sleep_forever()`
    |
126 |     # snapshot: long-sleep-not-forever
    -     await sleep(18446744073709551616)
127 +     await trio.sleep_forever()
128 |     # snapshot: long-sleep-not-forever
    |
note: This is an unsafe fix and may change runtime behavior


error[ASYNC116]: `trio.sleep()` with >24 hour interval should usually be `trio.sleep_forever()`
   --> src/mdtest_snippet.py:129:11
    |
129 |     await trio.sleep(99999999999999999999)
    |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `trio.sleep_forever()`
    |
128 |     # snapshot: long-sleep-not-forever
    -     await trio.sleep(99999999999999999999)
129 +     await trio.sleep_forever()
    |
note: This is an unsafe fix and may change runtime behavior
```
