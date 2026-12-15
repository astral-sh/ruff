# `except-with-empty-tuple` (`B029`)

```toml
target-version = "py315"
lint.select = ["B029"]
```

## Ordinary exception handlers

An empty exception tuple catches nothing, with or without an exception binding.

```py
try:
    pass
# snapshot: except-with-empty-tuple
except ():
    pass

try:
    pass
# snapshot: except-with-empty-tuple
except () as e:
    pass
```

```snapshot
error[B029]: Using `except ():` with an empty tuple does not catch anything; add exceptions to handle
 --> src/mdtest_snippet.py:4:1
  |
4 | / except ():
5 | |     pass
  | |________^


error[B029]: Using `except ():` with an empty tuple does not catch anything; add exceptions to handle
  --> src/mdtest_snippet.py:10:1
   |
10 | / except () as e:
11 | |     pass
   | |________^
```

## Exception-group handlers

The same applies to an `except*` handler, which receives its own diagnostic message.

```py
try:
    pass
# snapshot: except-with-empty-tuple
except* ():
    pass

try:
    pass
# snapshot: except-with-empty-tuple
except* () as e:
    pass
```

```snapshot
error[B029]: Using `except* ():` with an empty tuple does not catch anything; add exceptions to handle
 --> src/mdtest_snippet.py:4:1
  |
4 | / except* ():
5 | |     pass
  | |________^


error[B029]: Using `except* ():` with an empty tuple does not catch anything; add exceptions to handle
  --> src/mdtest_snippet.py:10:1
   |
10 | / except* () as e:
11 | |     pass
   | |________^
```
