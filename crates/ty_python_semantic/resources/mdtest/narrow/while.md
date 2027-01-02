# Narrowing in `while` loops

We only make sure that narrowing works for `while` loops in general, we do not exhaustively test all
narrowing forms here, as they are covered in other tests.

Note how type narrowing works subtly different from `if` ... `else`, because the negated constraint
is retained after the loop.

## Basic `while` loop

```py
def next_item() -> int | None:
    return 1

x = next_item()

while x is not None:
    reveal_type(x)  # revealed: int
    x = next_item()

reveal_type(x)  # revealed: None
```

## `while` loop with `else`

```py
def next_item() -> int | None:
    return 1

x = next_item()

while x is not None:
    reveal_type(x)  # revealed: int
    x = next_item()
else:
    reveal_type(x)  # revealed: None

reveal_type(x)  # revealed: None
```

## Nested `while` loops

```py
from typing import Literal

def next_item() -> Literal[1, 2, 3]:
    raise NotImplementedError

x = next_item()

while x != 1:
    reveal_type(x)  # revealed: Literal[2, 3]

    while x != 2:
        reveal_type(x)  # revealed: Literal[3, 1]
        x = next_item()

    x = next_item()
```

## With `break` statements

```py
def next_item() -> int | None:
    return 1

while True:
    x = next_item()
    if x is not None:
        break

reveal_type(x)  # revealed: int
```

Since `x == y` on entry and `break` skips the `else` suite, the only way to reach `else` is to
change `y` to `1` and take the `continue`. The next comparison fails with the original binding of
`x`.

```py
def compare(update: bool):
    x = y = 0
    while x == y:
        if update:
            y = 1
            continue
        break
    else:
        reveal_type((x, y))  # revealed: tuple[Literal[0], Literal[1]]
```

## A `TypeGuard` followed by a `break`

The guard narrows `xs` to `list[str]` inside the loop. Since the body immediately breaks, we reach
`xs.append(1)` whether the guard succeeds or fails. At that point `xs` has its original type,
`list[object]`.

```py
from typing import TypeGuard

def all_strings(xs: list[object]) -> TypeGuard[list[str]]:
    return all(isinstance(x, str) for x in xs)

def f(xs: list[object]):
    while all_strings(xs):
        reveal_type(xs)  # revealed: list[str]
        break
    reveal_type(xs)  # revealed: list[object]
    xs.append(1)  # ok
```

## A saved guard result

We save the guard result in `strings`. The inner loop returns immediately after reassigning it, so
the outer loop can reach its `else` suite only if the guard failed on entry. After the loop either
outcome is possible, but the earlier check for `None` still narrows `xs`.

```py
from collections.abc import Iterator
from typing import TypeGuard

def all_strings(xs: list[object]) -> TypeGuard[list[str]]:
    return all(isinstance(x, str) for x in xs)

def check_saved_result(xs: list[object] | None, stop: Iterator[bool]):
    if xs is None:
        return
    strings = all_strings(xs)
    while strings:
        reveal_type(xs)  # revealed: list[str]
        if next(stop):
            break
        while next(stop):
            strings = False
            return
    else:
        reveal_type(xs)  # revealed: list[object]
    reveal_type(xs)  # revealed: list[object]
```

## A `TypeGuard` that can be evaluated more than once

Whether we skip the loop or clear the list, only the earlier `is not None` check still narrows `xs`
after the loop.

```py
from typing import TypeGuard

def nonempty_strings(xs: list[object]) -> TypeGuard[list[str]]:
    return bool(xs) and all(isinstance(x, str) for x in xs)

def read() -> list[object] | None: ...

xs = read()
if xs is not None:
    while nonempty_strings(xs):
        xs.clear()
    reveal_type(xs)  # revealed: list[object]
    xs.append(1)  # ok
```

## Rebinding the guarded value

The original list reaches the end of the loop both when the first test fails and when we immediately
`break`. The guard therefore doesn't narrow it after the loop, even though another path rebinds
`xs`.

```py
from typing import TypeGuard

def nonempty_strings(xs: list[object]) -> TypeGuard[list[str]]:
    return bool(xs) and all(isinstance(x, str) for x in xs)

def replace_unless_stopped(xs: list[object], stop: bool):
    while nonempty_strings(xs):
        if stop:
            break
        xs = list[object]()
    reveal_type(xs)  # revealed: list[object]
    xs.append(1)  # ok
```

## Narrowing inside the loop body

We can skip the assertion entirely if the lists are distinct on entry. Even though rebinding `other`
lets us exit the loop after a successful assertion, we can't assume `xs` contains only strings after
the loop.

```py
from typing import TypeGuard

def all_strings(xs: list[object]) -> TypeGuard[list[str]]:
    return all(isinstance(x, str) for x in xs)

def compare_lists(xs: list[object], other: list[object]):
    while xs is other:
        assert all_strings(xs)
        other = []
    reveal_type(xs)  # revealed: list[object]
```

## Narrowing a new binding on a later test

Only rows with one or two elements reach the next test. A failed test narrows the new row to a pair
in the `else` suite. After the loop we can also have a three-element row from the `break`.

```py
from collections.abc import Iterator

Row = tuple[int] | tuple[int, int] | tuple[int, int, int]

def read_row(rows: Iterator[Row]):
    row = next(rows)
    while len(row) != 2:
        row = next(rows)
        if len(row) == 3:
            break
    else:
        reveal_type(row)  # revealed: tuple[int, int]
    reveal_type(row)  # revealed: tuple[int, int] | tuple[int, int, int]
```
