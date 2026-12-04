# `try-except-in-loop` (`PERF203`)

```toml
target-version = "py310"
lint.select = ["PERF203"]
```

## Exception handler inside a for loop

On Python 3.10, a `try`-`except` that wraps each iteration incurs exception-handling overhead. The
diagnostic highlights the entire first handler.

```py
for i in range(10):
    try:
        print(f"{i}")
    # snapshot: try-except-in-loop
    except:
        print("error")

```

```snapshot
error[PERF203]: `try`-`except` within a loop incurs performance overhead
 --> src/mdtest_snippet.py:5:5
  |
5 | /     except:
6 | |         print("error")
  | |______________________^
```

## Handler outside the loop

A `try` that wraps the loop is accepted.

```py
try:
    for i in range(10):
        print(f"{i}")
except:
    print("error")

```

## While loop

This rule does not report the handler inside this `while` loop.

```py
i = 0
while i < 10:
    try:
        print(f"{i}")
    except:
        print("error")

    i += 1

```

## Break in the try body

A `break` depends on the surrounding loop, so moving the handler outside the loop is not equivalent.

```py
for i in range(10):
    try:
        print(f"{i}")
        break
    except:
        print("error")

```

## Continue in the try body

A `continue` likewise keeps the handler inside the loop.

```py
for i in range(10):
    try:
        print(f"{i}")
        continue
    except:
        print("error")

```

## Nested break

Control flow nested inside the try body is recognized as well.

```py
for i in range(10):
    try:
        print(f"{i}")
        if i > 0:
            break
    except:
        print("error")

```
