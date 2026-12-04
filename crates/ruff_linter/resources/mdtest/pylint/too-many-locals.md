# `too-many-locals` (`PLR0914`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLR0914"]
lint.pylint.max-locals = 15
```

## Local variable limit

A function with at most fifteen local variables is accepted.

```py
def func() -> None:  # OK
    # 15 is max default
    first = 1
    second = 2
    third = 3
    fourth = 4
    fifth = 5
    sixth = 6
    seventh = 7
    eighth = 8
    ninth = 9
    tenth = 10
    eleventh = 11
    twelfth = 12
    thirteenth = 13
    fourteenth = 14
    fifteenth = 15
```

A function exceeding the configured limit is reported.

```py
# snapshot: too-many-locals
def func() -> None:  # PLR0914
    first = 1
    second = 2
    third = 3
    fourth = 4
    fifth = 5
    sixth = 6
    seventh = 7
    eighth = 8
    ninth = 9
    tenth = 10
    eleventh = 11
    twelfth = 12
    thirteenth = 13
    fourteenth = 14
    fifteenth = 15
    sixteenth = 16
```

```snapshot
error[PLR0914]: Too many local variables (16 > 15)
  --> src/mdtest_snippet.py:19:5
   |
19 | def func() -> None:  # PLR0914
   |     ^^^^
```
