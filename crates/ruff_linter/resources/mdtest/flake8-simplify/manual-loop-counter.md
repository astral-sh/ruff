# `manual-loop-counter` (`SIM113`)

```toml
target-version = "py315"
lint.select = ["SIM113"]
```

## Manual loop counters

A counter initialized to zero and incremented once per iteration can be replaced with `enumerate()`. Ruff reports the increment.

```py
def func():
    idx = 0
    for x in range(5):
        g(x, idx)
        # snapshot: manual-loop-counter
        idx += 1
        h(x)
```

```snapshot
error[SIM113]: Use `enumerate()` for index variable `idx` in `for` loop
 --> src/mdtest_snippet.py:6:9
  |
6 |         idx += 1
  |         ^^^^^^^^
```

The counter may accompany an accumulator, a destructured loop target, or an assignment that initializes several variables. A `break` before the increment does not prevent the diagnostic.

```py
def func():
    sum = 0
    idx = 0
    for x in range(5):
        if g(x):
            break
        # error: 9 [manual-loop-counter] "Use `enumerate()` for index variable `idx` in `for` loop"
        idx += 1
        sum += h(x, idx)


def func():
    idx = 0
    for x, y in zip(range(5), range(5)):
        g(x)
        h(x, y)
        # error: 9 [manual-loop-counter] "Use `enumerate()` for index variable `idx` in `for` loop"
        idx += 1


def func():
    idx = 0
    sum = 0
    for x in range(5):
        sum += h(x, idx)
        # error: 9 [manual-loop-counter] "Use `enumerate()` for index variable `idx` in `for` loop"
        idx += 1


def func():
    sum, idx = 0, 0
    for x in range(5):
        g(x, idx)
        # error: 9 [manual-loop-counter] "Use `enumerate()` for index variable `idx` in `for` loop"
        idx += 1
        h(x)
```

## Stable and preview behavior

Stable mode accepts a counter that starts above zero; preview reports it.

```py
def count(values):
    index = 10
    for value in values:
        print(index, value)
        index += 1  # error(preview): [manual-loop-counter]
```

## Nonzero initial values

```toml
target-version = "py315"
lint.select = ["SIM113"]
lint.preview = true
```

In preview mode, Ruff also reports a counter initialized to a nonzero value.

```py
def func():
    # https://github.com/astral-sh/ruff/pull/21395
    idx = 10
    for x in range(5):
        g(x, idx)
        # snapshot: manual-loop-counter
        idx += 1
        h(x)
```

```snapshot
error[SIM113]: Use `enumerate()` for index variable `idx` in `for` loop
 --> src/mdtest_snippet.py:7:9
  |
7 |         idx += 1
  |         ^^^^^^^^
```

## Updates that do not match enumeration

A counter incremented by a different amount or only inside a conditional is accepted.

```py
def func():
    idx = 0
    for x in range(5):
        g(x, idx)
        idx += 2
        h(x)


def func():
    idx = 0
    for x in range(5):
        if g(x):
            idx += 1
        h(x)
```

A `continue` can bypass the increment, including inside `match`, `with`, and `try` statements. These loops are accepted.

```py
def func():
    idx = 0
    for x in range(5):
        match g(x):
            case 1:
                h(x)
            case 2:
                continue
            case _:
                h(idx)
        idx += 1


def func():
    idx = 0
    for x in range(5):
        with context as c:
            if g(x):
                continue
            h(x, idx, c)
        idx += 1


def func():
    idx = 0
    for x in range(5):
        try:
            g(x, idx)
        except:
            h(x)
            continue
        idx += 1
```

An argument or a value initialized on different branches is not a known starting index.

```py
def func(idx: 0):
    for x in range(5):
        g(x, idx)
        idx += 1


def func(x: int):
    if x > 0:
        idx = 1
    else:
        idx = 0
    for x in range(5):
        g(x, idx)
        idx += 1
        h(x)
```

Ruff also accepts a counter that is updated more than once, changed conditionally, or used after the loop.

```py
def func():
    idx = 0
    for x in range(5):
        g(x, idx)
        idx += 1
        idx += 1
        h(x)


def func():
    idx = 0
    for x in range(5):
        g(x, idx)
        idx += 1
        if idx > 10:
            idx *= 2
        h(x)


def func():
    idx = 0
    for x in range(5):
        g(x, idx)
        idx += 1
        h(x)
    print(idx)
```

## Nested loops and closures

A counter initialized before both loops and updated in the inner loop is accepted, including when a nested function reads or rebinds it.

```py
def func():
    idx = 0
    for x in range(5):
        for y in range(5):
            g(x, idx)
            idx += 1


def func():
    idx = 0

    def inner():
        print(idx)

    for x in range(5):
        for y in range(5):
            g(x, idx)
            idx += 1


def func():
    idx = 0

    def inner():
        nonlocal idx
        idx = 3

    for x in range(5):
        for y in range(5):
            g(x, idx)
            idx += 1
```

## Reused counter names

Separate loops can reuse the same counter name. Each manual counter is reported, even after an earlier loop already uses `enumerate()`.

```py
def func():
    i = 0
    for val in [1, 2, 3]:
        print(f"{i}: {val}")
        # error: 9 [manual-loop-counter] "Use `enumerate()` for index variable `i` in `for` loop"
        i += 1

    i = 0
    for val in [1, 2, 3]:
        print(f"{i}: {val}")
        # error: 9 [manual-loop-counter] "Use `enumerate()` for index variable `i` in `for` loop"
        i += 1


def func():
    for i, val in enumerate([1, 2, 3]):
        print(f"{i}: {val}")

    i = 0
    for val in [1, 2, 3]:
        print(f"{i}: {val}")
        # error: 9 [manual-loop-counter] "Use `enumerate()` for index variable `i` in `for` loop"
        i += 1
```

## Asynchronous loops

An `async for` loop is accepted.

```py
async def func():
    idx = 0

    async for x in async_gen():
        g(x, idx)
        idx += 1
```
