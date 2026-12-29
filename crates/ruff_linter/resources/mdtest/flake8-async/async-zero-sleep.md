# `async-zero-sleep` (`ASYNC115`)

```toml
target-version = "py315"
lint.select = ["ASYNC115"]
```

## Zero-duration sleeps

A literal zero-duration Trio or AnyIO sleep is replaced with the library's low-level checkpoint. Other arguments, values passed through names, and unrelated sleep functions are left alone.

```py
async def func():
    import trio
    from trio import sleep

    # snapshot: async-zero-sleep
    await trio.sleep(0)  # ASYNC115
```

```snapshot
error[ASYNC115]: Use `trio.lowlevel.checkpoint()` instead of `trio.sleep(0)`
 --> src/mdtest_snippet.py:6:11
  |
6 |     await trio.sleep(0)  # ASYNC115
  |           ^^^^^^^^^^^^^
help: Replace with `trio.lowlevel.checkpoint()`
  |
1 + import trio.lowlevel
2 | async def func():
--------------------------------------------------------------------------------
6 |     # snapshot: async-zero-sleep
  -     await trio.sleep(0)  # ASYNC115
7 +     await trio.lowlevel.checkpoint()  # ASYNC115
8 | async def func():
  |
```

```py
async def func():
    import trio
    from trio import sleep

    await trio.sleep(1)  # OK
    await trio.sleep(0, 1)  # OK
    await trio.sleep(...)  # OK
    await trio.sleep()  # OK

    # snapshot: async-zero-sleep
    trio.sleep(0)  # ASYNC115
```

```snapshot
error[ASYNC115]: Use `trio.lowlevel.checkpoint()` instead of `trio.sleep(0)`
  --> src/mdtest_snippet.py:17:5
   |
17 |     trio.sleep(0)  # ASYNC115
   |     ^^^^^^^^^^^^^
help: Replace with `trio.lowlevel.checkpoint()`
   |
1  + import trio.lowlevel
2  | async def func():
--------------------------------------------------------------------------------
17 |     # snapshot: async-zero-sleep
   -     trio.sleep(0)  # ASYNC115
18 +     trio.lowlevel.checkpoint()  # ASYNC115
19 | async def func():
   |
```

```py
async def func():
    import trio
    from trio import sleep

    foo = 0
    trio.sleep(foo)  # OK
    trio.sleep(1)  # OK
    time.sleep(0)  # OK

    # snapshot: async-zero-sleep
    sleep(0)  # ASYNC115
```

```snapshot
error[ASYNC115]: Use `trio.lowlevel.checkpoint()` instead of `trio.sleep(0)`
  --> src/mdtest_snippet.py:28:5
   |
28 |     sleep(0)  # ASYNC115
   |     ^^^^^^^^
help: Replace with `trio.lowlevel.checkpoint()`
   |
1  + import trio.lowlevel
2  | async def func():
--------------------------------------------------------------------------------
28 |     # snapshot: async-zero-sleep
   -     sleep(0)  # ASYNC115
29 +     trio.lowlevel.checkpoint()  # ASYNC115
30 | async def func():
   |
```

```py
async def func():
    import trio
    from trio import sleep

    bar = "bar"
    trio.sleep(bar)

    x, y = 0, 2000
    trio.sleep(x)  # OK
    trio.sleep(y)  # OK

    (a, b, [c, (d, e)]) = (1, 2, (0, [4, 0]))
    trio.sleep(c)  # OK
    trio.sleep(d)  # OK
    trio.sleep(e)  # OK

    m_x, m_y = 0
    trio.sleep(m_y)  # OK
    trio.sleep(m_x)  # OK

    m_a = m_b = 0
    trio.sleep(m_a)  # OK
    trio.sleep(m_b)  # OK

    m_c = (m_d, m_e) = (0, 0)
    trio.sleep(m_c)  # OK
    trio.sleep(m_d)  # OK
    trio.sleep(m_e)  # OK
```

The check also handles nested calls and directly imported aliases.

```py
def func():
    import trio

    # snapshot: async-zero-sleep
    trio.run(trio.sleep(0))  # ASYNC115
```

```snapshot
error[ASYNC115]: Use `trio.lowlevel.checkpoint()` instead of `trio.sleep(0)`
  --> src/mdtest_snippet.py:61:14
   |
61 |     trio.run(trio.sleep(0))  # ASYNC115
   |              ^^^^^^^^^^^^^
help: Replace with `trio.lowlevel.checkpoint()`
   |
1  + import trio.lowlevel
2  | async def func():
--------------------------------------------------------------------------------
61 |     # snapshot: async-zero-sleep
   -     trio.run(trio.sleep(0))  # ASYNC115
62 +     trio.run(trio.lowlevel.checkpoint())  # ASYNC115
63 | from trio import Event, sleep
   |
```

```py
from trio import Event, sleep


def func():
    # snapshot: async-zero-sleep
    sleep(0)  # ASYNC115
```

```snapshot
error[ASYNC115]: Use `trio.lowlevel.checkpoint()` instead of `trio.sleep(0)`
  --> src/mdtest_snippet.py:67:5
   |
67 |     sleep(0)  # ASYNC115
   |     ^^^^^^^^
help: Replace with `trio.lowlevel.checkpoint()`
   |
62 | from trio import Event, sleep
63 + import trio.lowlevel
64 |
65 |
66 | def func():
67 |     # snapshot: async-zero-sleep
   -     sleep(0)  # ASYNC115
68 +     trio.lowlevel.checkpoint()  # ASYNC115
69 | async def func():
   |
```

```py
async def func():
    # snapshot: async-zero-sleep
    await sleep(seconds=0)  # ASYNC115
```

```snapshot
error[ASYNC115]: Use `trio.lowlevel.checkpoint()` instead of `trio.sleep(0)`
  --> src/mdtest_snippet.py:70:11
   |
70 |     await sleep(seconds=0)  # ASYNC115
   |           ^^^^^^^^^^^^^^^^
help: Replace with `trio.lowlevel.checkpoint()`
   |
62 | from trio import Event, sleep
63 + import trio.lowlevel
64 |
--------------------------------------------------------------------------------
70 |     # snapshot: async-zero-sleep
   -     await sleep(seconds=0)  # ASYNC115
71 +     await trio.lowlevel.checkpoint()  # ASYNC115
72 | def func():
   |
```

```py
def func():
    import trio

    if (walrus := 0) == 0:
        trio.sleep(walrus)  # OK


def func():
    import trio

    async def main() -> None:
        sleep = 0
        for _ in range(2):
            await trio.sleep(sleep)  # OK
            sleep = 10

    trio.run(main)
```

AnyIO uses its own `lowlevel.checkpoint` replacement.

```py
async def func():
    import anyio
    from anyio import sleep

    # snapshot: async-zero-sleep
    await anyio.sleep(0)  # ASYNC115
```

```snapshot
error[ASYNC115]: Use `anyio.lowlevel.checkpoint()` instead of `anyio.sleep(0)`
  --> src/mdtest_snippet.py:93:11
   |
93 |     await anyio.sleep(0)  # ASYNC115
   |           ^^^^^^^^^^^^^^
help: Replace with `anyio.lowlevel.checkpoint()`
   |
62 | from trio import Event, sleep
63 + import anyio.lowlevel
64 |
--------------------------------------------------------------------------------
93 |     # snapshot: async-zero-sleep
   -     await anyio.sleep(0)  # ASYNC115
94 +     await anyio.lowlevel.checkpoint()  # ASYNC115
95 | async def func():
   |
```

```py
async def func():
    import anyio
    from anyio import sleep

    await anyio.sleep(1)  # OK
    await anyio.sleep(0, 1)  # OK
    await anyio.sleep(...)  # OK
    await anyio.sleep()  # OK

    # snapshot: async-zero-sleep
    anyio.sleep(0)  # ASYNC115
```

```snapshot
error[ASYNC115]: Use `anyio.lowlevel.checkpoint()` instead of `anyio.sleep(0)`
   --> src/mdtest_snippet.py:104:5
    |
104 |     anyio.sleep(0)  # ASYNC115
    |     ^^^^^^^^^^^^^^
help: Replace with `anyio.lowlevel.checkpoint()`
    |
62  | from trio import Event, sleep
63  + import anyio.lowlevel
64  |
--------------------------------------------------------------------------------
104 |     # snapshot: async-zero-sleep
    -     anyio.sleep(0)  # ASYNC115
105 +     anyio.lowlevel.checkpoint()  # ASYNC115
106 | async def func():
    |
```

```py
async def func():
    import anyio
    from anyio import sleep

    foo = 0
    anyio.sleep(foo)  # OK
    anyio.sleep(1)  # OK
    time.sleep(0)  # OK

    # snapshot: async-zero-sleep
    sleep(0)  # ASYNC115
```

```snapshot
error[ASYNC115]: Use `anyio.lowlevel.checkpoint()` instead of `anyio.sleep(0)`
   --> src/mdtest_snippet.py:115:5
    |
115 |     sleep(0)  # ASYNC115
    |     ^^^^^^^^
help: Replace with `anyio.lowlevel.checkpoint()`
    |
62  | from trio import Event, sleep
63  + import anyio.lowlevel
64  |
--------------------------------------------------------------------------------
115 |     # snapshot: async-zero-sleep
    -     sleep(0)  # ASYNC115
116 +     anyio.lowlevel.checkpoint()  # ASYNC115
117 | async def func():
    |
```

```py
async def func():
    import anyio
    from anyio import sleep

    bar = "bar"
    anyio.sleep(bar)

    x, y = 0, 2000
    anyio.sleep(x)  # OK
    anyio.sleep(y)  # OK

    (a, b, [c, (d, e)]) = (1, 2, (0, [4, 0]))
    anyio.sleep(c)  # OK
    anyio.sleep(d)  # OK
    anyio.sleep(e)  # OK

    m_x, m_y = 0
    anyio.sleep(m_y)  # OK
    anyio.sleep(m_x)  # OK

    m_a = m_b = 0
    anyio.sleep(m_a)  # OK
    anyio.sleep(m_b)  # OK

    m_c = (m_d, m_e) = (0, 0)
    anyio.sleep(m_c)  # OK
    anyio.sleep(m_d)  # OK
    anyio.sleep(m_e)  # OK


def func():
    import anyio

    # snapshot: async-zero-sleep
    anyio.run(anyio.sleep(0))  # ASYNC115
```

```snapshot
error[ASYNC115]: Use `anyio.lowlevel.checkpoint()` instead of `anyio.sleep(0)`
   --> src/mdtest_snippet.py:150:15
    |
150 |     anyio.run(anyio.sleep(0))  # ASYNC115
    |               ^^^^^^^^^^^^^^
help: Replace with `anyio.lowlevel.checkpoint()`
    |
62  | from trio import Event, sleep
63  + import anyio.lowlevel
64  |
--------------------------------------------------------------------------------
150 |     # snapshot: async-zero-sleep
    -     anyio.run(anyio.sleep(0))  # ASYNC115
151 +     anyio.run(anyio.lowlevel.checkpoint())  # ASYNC115
152 | def func():
    |
```

```py
def func():
    import anyio

    if (walrus := 0) == 0:
        anyio.sleep(walrus)  # OK


def func():
    import anyio

    async def main() -> None:
        sleep = 0
        for _ in range(2):
            await anyio.sleep(sleep)  # OK
            sleep = 10

    anyio.run(main)
```

The recognized keyword is `delay` for AnyIO and `seconds` for Trio.

```py
async def test_anyio_async115_helpers():
    import anyio

    await anyio.sleep(delay=1)  # OK
    await anyio.sleep(seconds=1)  # OK

    # snapshot: async-zero-sleep
    await anyio.sleep(delay=0)  # ASYNC115
```

```snapshot
error[ASYNC115]: Use `anyio.lowlevel.checkpoint()` instead of `anyio.sleep(0)`
   --> src/mdtest_snippet.py:175:11
    |
175 |     await anyio.sleep(delay=0)  # ASYNC115
    |           ^^^^^^^^^^^^^^^^^^^^
help: Replace with `anyio.lowlevel.checkpoint()`
    |
62  | from trio import Event, sleep
63  + import anyio.lowlevel
64  |
--------------------------------------------------------------------------------
175 |     # snapshot: async-zero-sleep
    -     await anyio.sleep(delay=0)  # ASYNC115
176 +     await anyio.lowlevel.checkpoint()  # ASYNC115
177 | async def test_anyio_async115_helpers():
    |
```

```py
async def test_anyio_async115_helpers():
    import anyio

    await anyio.sleep(seconds=0)  # OK


async def test_trio_async115_helpers():
    import trio

    await trio.sleep(seconds=1)  # OK
    await trio.sleep(delay=1)  # OK

    # snapshot: async-zero-sleep
    await trio.sleep(seconds=0)  # ASYNC115
```

```snapshot
error[ASYNC115]: Use `trio.lowlevel.checkpoint()` instead of `trio.sleep(0)`
   --> src/mdtest_snippet.py:189:11
    |
189 |     await trio.sleep(seconds=0)  # ASYNC115
    |           ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `trio.lowlevel.checkpoint()`
    |
62  | from trio import Event, sleep
63  + import trio.lowlevel
64  |
--------------------------------------------------------------------------------
189 |     # snapshot: async-zero-sleep
    -     await trio.sleep(seconds=0)  # ASYNC115
190 +     await trio.lowlevel.checkpoint()  # ASYNC115
191 | async def test_trio_async115_helpers():
    |
```

```py
async def test_trio_async115_helpers():
    import trio

    await trio.sleep(delay=0)  # OK
```

Removing comments from the call makes the fix unsafe ([#18740](https://github.com/astral-sh/ruff/issues/18740)).

<!-- fmt:off -->

```py
# https://github.com/astral-sh/ruff/issues/18740
# The autofix for this is unsafe due to the comments.
async def func():
    import trio

    await (
    # snapshot: async-zero-sleep
    trio # comment
    .sleep( # comment
    0 # comment
    )
    )
```

<!-- fmt:on -->

```snapshot
error[ASYNC115]: Use `trio.lowlevel.checkpoint()` instead of `trio.sleep(0)`
   --> src/mdtest_snippet.py:201:5
    |
201 | /     trio # comment
202 | |     .sleep( # comment
203 | |     0 # comment
204 | |     )
    | |_____^
help: Replace with `trio.lowlevel.checkpoint()`
    |
62  | from trio import Event, sleep
63  + import trio.lowlevel
64  |
--------------------------------------------------------------------------------
201 |     # snapshot: async-zero-sleep
    -     trio # comment
    -     .sleep( # comment
    -     0 # comment
    -     )
202 +     trio.lowlevel.checkpoint()
203 |     )
    |
note: This is an unsafe fix and may change runtime behavior
```

For an AnyIO alias, the fix imports `anyio.lowlevel` as a submodule rather than importing `lowlevel` from `anyio` ([#21693](https://github.com/astral-sh/ruff/issues/21693)).

```py
async def func():
    # https://github.com/astral-sh/ruff/issues/21693
    # The autofix for anyio should use `import anyio.lowlevel` instead of
    # `from anyio import lowlevel`, since `anyio.lowlevel` is a submodule.
    from anyio import sleep as anyio_sleep

    # snapshot: async-zero-sleep
    await anyio_sleep(0)  # ASYNC115
```

```snapshot
error[ASYNC115]: Use `anyio.lowlevel.checkpoint()` instead of `anyio.sleep(0)`
   --> src/mdtest_snippet.py:213:11
    |
213 |     await anyio_sleep(0)  # ASYNC115
    |           ^^^^^^^^^^^^^^
help: Replace with `anyio.lowlevel.checkpoint()`
    |
62  | from trio import Event, sleep
63  + import anyio.lowlevel
64  |
--------------------------------------------------------------------------------
213 |     # snapshot: async-zero-sleep
    -     await anyio_sleep(0)  # ASYNC115
214 +     await anyio.lowlevel.checkpoint()  # ASYNC115
    |
```
