# `default-factory-kwarg` (`RUF026`)

```toml
target-version = "py315"
lint.select = ["RUF026"]
```

## Positional default factories

`default_factory` is positional-only in `collections.defaultdict`. A literal `None` is not reported by this check.

```py
from collections import defaultdict


def func():
    defaultdict(default_factory=None)  # ok
```

Passing a recognized callable as `default_factory=` is reported. The unsafe fix moves it to the first positional argument.

```py
def func():
    # snapshot: default-factory-kwarg
    defaultdict(default_factory=int)  # RUF026
```

```snapshot
error[RUF026]: `default_factory` is a positional-only argument to `defaultdict`
 --> src/mdtest_snippet.py:8:5
  |
8 |     defaultdict(default_factory=int)  # RUF026
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `defaultdict(default_factory=int)`
  |
7 |     # snapshot: default-factory-kwarg
  -     defaultdict(default_factory=int)  # RUF026
8 +     defaultdict(int)  # RUF026
9 | def func():
  |
note: This is an unsafe fix and may change runtime behavior
```

Other built-in factories are checked in the same way.

```py
def func():
    # error: 5 [default-factory-kwarg] "`default_factory` is a positional-only argument to `defaultdict`"
    defaultdict(default_factory=float)  # RUF026


def func():
    # error: 5 [default-factory-kwarg] "`default_factory` is a positional-only argument to `defaultdict`"
    defaultdict(default_factory=dict)  # RUF026


def func():
    # error: 5 [default-factory-kwarg] "`default_factory` is a positional-only argument to `defaultdict`"
    defaultdict(default_factory=list)  # RUF026


def func():
    # error: 5 [default-factory-kwarg] "`default_factory` is a positional-only argument to `defaultdict`"
    defaultdict(default_factory=tuple)  # RUF026
```

Local functions, lambdas, imported constructors, and callable instances are recognized too.

```py
def func():
    def foo():
        pass

    # snapshot: default-factory-kwarg
    defaultdict(default_factory=foo)  # RUF026
```

```snapshot
error[RUF026]: `default_factory` is a positional-only argument to `defaultdict`
  --> src/mdtest_snippet.py:32:5
   |
32 |     defaultdict(default_factory=foo)  # RUF026
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `defaultdict(default_factory=foo)`
   |
31 |     # snapshot: default-factory-kwarg
   -     defaultdict(default_factory=foo)  # RUF026
32 +     defaultdict(foo)  # RUF026
33 | def func():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def func():
    # snapshot: default-factory-kwarg
    defaultdict(default_factory=lambda: 1)  # RUF026
```

```snapshot
error[RUF026]: `default_factory` is a positional-only argument to `defaultdict`
  --> src/mdtest_snippet.py:35:5
   |
35 |     defaultdict(default_factory=lambda: 1)  # RUF026
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `defaultdict(default_factory=lambda: 1)`
   |
34 |     # snapshot: default-factory-kwarg
   -     defaultdict(default_factory=lambda: 1)  # RUF026
35 +     defaultdict(lambda: 1)  # RUF026
36 | def func():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def func():
    from collections import deque

    # snapshot: default-factory-kwarg
    defaultdict(default_factory=deque)  # RUF026
```

```snapshot
error[RUF026]: `default_factory` is a positional-only argument to `defaultdict`
  --> src/mdtest_snippet.py:40:5
   |
40 |     defaultdict(default_factory=deque)  # RUF026
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `defaultdict(default_factory=deque)`
   |
39 |     # snapshot: default-factory-kwarg
   -     defaultdict(default_factory=deque)  # RUF026
40 +     defaultdict(deque)  # RUF026
41 | def func():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def func():
    class MyCallable:
        def __call__(self):
            pass

    # snapshot: default-factory-kwarg
    defaultdict(default_factory=MyCallable())  # RUF026
```

```snapshot
error[RUF026]: `default_factory` is a positional-only argument to `defaultdict`
  --> src/mdtest_snippet.py:47:5
   |
47 |     defaultdict(default_factory=MyCallable())  # RUF026
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `defaultdict(default_factory=MyCallable())`
   |
46 |     # snapshot: default-factory-kwarg
   -     defaultdict(default_factory=MyCallable())  # RUF026
47 +     defaultdict(MyCallable())  # RUF026
48 | def func():
   |
note: This is an unsafe fix and may change runtime behavior
```

The replacement preserves other keyword arguments regardless of their position.

```py
def func():
    # snapshot: default-factory-kwarg
    defaultdict(default_factory=tuple, member=1)  # RUF026
```

```snapshot
error[RUF026]: `default_factory` is a positional-only argument to `defaultdict`
  --> src/mdtest_snippet.py:50:5
   |
50 |     defaultdict(default_factory=tuple, member=1)  # RUF026
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `defaultdict(default_factory=tuple)`
   |
49 |     # snapshot: default-factory-kwarg
   -     defaultdict(default_factory=tuple, member=1)  # RUF026
50 +     defaultdict(tuple, member=1)  # RUF026
51 | def func():
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def func():
    # snapshot: default-factory-kwarg
    defaultdict(member=1, default_factory=tuple)  # RUF026
```

```snapshot
error[RUF026]: `default_factory` is a positional-only argument to `defaultdict`
  --> src/mdtest_snippet.py:53:5
   |
53 |     defaultdict(member=1, default_factory=tuple)  # RUF026
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `defaultdict(default_factory=tuple)`
   |
52 |     # snapshot: default-factory-kwarg
   -     defaultdict(member=1, default_factory=tuple)  # RUF026
53 +     defaultdict(tuple, member=1)  # RUF026
54 |
   |
note: This is an unsafe fix and may change runtime behavior
```

A trailing comma is retained when the call is rewritten.

<!-- fmt:off -->

```py


def func():
    # snapshot: default-factory-kwarg
    defaultdict(member=1, default_factory=tuple,)  # RUF026
```

```snapshot
error[RUF026]: `default_factory` is a positional-only argument to `defaultdict`
  --> src/mdtest_snippet.py:58:5
   |
58 |     defaultdict(member=1, default_factory=tuple,)  # RUF026
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `defaultdict(default_factory=tuple)`
   |
57 |     # snapshot: default-factory-kwarg
   -     defaultdict(member=1, default_factory=tuple,)  # RUF026
58 +     defaultdict(tuple, member=1,)  # RUF026
59 | def func():
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

Multiline calls preserve the remaining keyword arguments.

```py
def func():
    # snapshot: default-factory-kwarg
    defaultdict(
        member=1,
        default_factory=tuple,
    )  # RUF026
```

```snapshot
error[RUF026]: `default_factory` is a positional-only argument to `defaultdict`
  --> src/mdtest_snippet.py:61:5
   |
61 | /     defaultdict(
62 | |         member=1,
63 | |         default_factory=tuple,
64 | |     )  # RUF026
   | |_____^
help: Replace with `defaultdict(default_factory=tuple)`
   |
61 |     defaultdict(
   -         member=1,
   -         default_factory=tuple,
62 +         tuple, member=1,
63 |     )  # RUF026
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def func():
    # snapshot: default-factory-kwarg
    defaultdict(
        default_factory=tuple,
        member=1,
    )  # RUF026
```

```snapshot
error[RUF026]: `default_factory` is a positional-only argument to `defaultdict`
  --> src/mdtest_snippet.py:67:5
   |
67 | /     defaultdict(
68 | |         default_factory=tuple,
69 | |         member=1,
70 | |     )  # RUF026
   | |_____^
help: Replace with `defaultdict(default_factory=tuple)`
   |
67 |     defaultdict(
   -         default_factory=tuple,
   -         member=1,
68 +         tuple, member=1,
69 |     )  # RUF026
   |
note: This is an unsafe fix and may change runtime behavior
```

Non-callable literal values are not reported.

```py
def func():
    defaultdict(default_factory=1)  # OK


def func():
    defaultdict(default_factory="wdefwef")  # OK


def func():
    defaultdict(default_factory=[1, 2, 3])  # OK
```

Omitting the factory or supplying it positionally is accepted.

```py
def func():
    defaultdict()  # OK


def func():
    defaultdict(int)  # OK


def func():
    defaultdict(list)  # OK


def func():
    defaultdict(dict)  # OK


def func():
    defaultdict(dict, default_factory=list)  # OK


def func():
    def constant_factory(value):
        return lambda: value

    defaultdict(constant_factory("<missing>"))
```

Template string literals are not callable factories.

```py
def func():
    defaultdict(default_factory=t"")  # OK


def func():
    defaultdict(default_factory=t"hello")  # OK
```
