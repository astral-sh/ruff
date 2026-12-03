# `useless-with-lock` (`PLW2101`)

```toml
target-version = "py315"
lint.select = ["PLW2101"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Locks created by with statements

A newly created threading lock in a `with` statement cannot coordinate with other code, so Ruff
reports the constructor call.

```py
import threading
from threading import Lock, RLock, Condition, Semaphore, BoundedSemaphore


# snapshot: useless-with-lock
with threading.Lock():
    ...
```

```snapshot
error[PLW2101]: Threading lock directly created in `with` statement has no effect
 --> src/mdtest_snippet.py:6:6
  |
6 | with threading.Lock():
  |      ^^^^^^^^^^^^^^^^
```

Directly imported constructors are recognized too.

```py
# snapshot: useless-with-lock
with Lock():
    ...
```

```snapshot
error[PLW2101]: Threading lock directly created in `with` statement has no effect
 --> src/mdtest_snippet.py:9:6
  |
9 | with Lock():
  |      ^^^^^^
```

Binding the temporary lock with `as` does not make it useful.

```py
# snapshot: useless-with-lock
with threading.Lock() as this_shouldnt_matter:
    ...
```

```snapshot
error[PLW2101]: Threading lock directly created in `with` statement has no effect
  --> src/mdtest_snippet.py:12:6
   |
12 | with threading.Lock() as this_shouldnt_matter:
   |      ^^^^^^^^^^^^^^^^
```

Reentrant locks and conditions are checked in both qualified and imported forms.

```py
# error: 6 [useless-with-lock] "Threading lock directly created in `with` statement has no effect"
with threading.RLock():
    ...

# error: 6 [useless-with-lock] "Threading lock directly created in `with` statement has no effect"
with RLock():
    ...

# error: 6 [useless-with-lock] "Threading lock directly created in `with` statement has no effect"
with threading.Condition():
    ...

# error: 6 [useless-with-lock] "Threading lock directly created in `with` statement has no effect"
with Condition():
    ...
```

Semaphores and bounded semaphores are checked the same way.

```py
# error: 6 [useless-with-lock] "Threading lock directly created in `with` statement has no effect"
with threading.Semaphore():
    ...

# error: 6 [useless-with-lock] "Threading lock directly created in `with` statement has no effect"
with Semaphore():
    ...

# error: 6 [useless-with-lock] "Threading lock directly created in `with` statement has no effect"
with threading.BoundedSemaphore():
    ...

# error: 6 [useless-with-lock] "Threading lock directly created in `with` statement has no effect"
with BoundedSemaphore():
    ...
```

Constructing a lock separately and reusing that binding in the `with` statement is accepted for each
of these primitives.

```py
lock = threading.Lock()
with lock:  # this is ok
    ...

rlock = threading.RLock()
with rlock:  # this is ok
    ...

cond = threading.Condition()
with cond:  # this is ok
    ...

sem = threading.Semaphore()
with sem:  # this is ok
    ...

b_sem = threading.BoundedSemaphore()
with b_sem:  # this is ok
    ...
```
