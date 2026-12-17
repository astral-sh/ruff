# `no-explicit-stacklevel` (`B028`)

```toml
target-version = "py315"
lint.select = ["B028"]
```

## Warning stack levels

A call to `warnings.warn` without an explicit stack level receives an unsafe fix that adds
`stacklevel=2`. Existing positional or keyword stack levels and unpacked arguments are left
unchanged.

```py
import warnings

# snapshot: no-explicit-stacklevel
warnings.warn("test", DeprecationWarning)
# snapshot: no-explicit-stacklevel
warnings.warn("test", DeprecationWarning, source=None)
```

```snapshot
error[B028]: No explicit `stacklevel` keyword argument found
 --> src/mdtest_snippet.py:4:1
  |
4 | warnings.warn("test", DeprecationWarning)
  | ^^^^^^^^^^^^^
help: Set `stacklevel=2`
  |
3 | # snapshot: no-explicit-stacklevel
  - warnings.warn("test", DeprecationWarning)
4 + warnings.warn("test", DeprecationWarning, stacklevel=2)
5 | # snapshot: no-explicit-stacklevel
  |
note: This is an unsafe fix and may change runtime behavior


error[B028]: No explicit `stacklevel` keyword argument found
 --> src/mdtest_snippet.py:6:1
  |
6 | warnings.warn("test", DeprecationWarning, source=None)
  | ^^^^^^^^^^^^^
help: Set `stacklevel=2`
  |
5 | # snapshot: no-explicit-stacklevel
  - warnings.warn("test", DeprecationWarning, source=None)
6 + warnings.warn("test", DeprecationWarning, stacklevel=2, source=None)
7 | warnings.warn("test", DeprecationWarning, source=None, stacklevel=2)
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
warnings.warn("test", DeprecationWarning, source=None, stacklevel=2)
warnings.warn("test", DeprecationWarning, stacklevel=1)
warnings.warn("test", DeprecationWarning, 1)
warnings.warn("test", category=DeprecationWarning, stacklevel=1)
args = ("test", DeprecationWarning, 1)
warnings.warn(*args)
kwargs = {"message": "test", "category": DeprecationWarning, "stacklevel": 1}
warnings.warn(**kwargs)
args = ("test", DeprecationWarning)
kwargs = {"stacklevel": 1}
warnings.warn(*args, **kwargs)
```

The insertion also works in a multiline call with comments and no trailing comma.

<!-- fmt:off -->

```py
# snapshot: no-explicit-stacklevel
warnings.warn(
        "test",
        DeprecationWarning,
        # some comments here
        source = None # no trailing comma
    )

```

```snapshot
error[B028]: No explicit `stacklevel` keyword argument found
  --> src/mdtest_snippet.py:19:1
   |
19 | warnings.warn(
   | ^^^^^^^^^^^^^
help: Set `stacklevel=2`
   |
22 |         # some comments here
   -         source = None # no trailing comma
23 +         stacklevel=2, source = None # no trailing comma
24 |     )
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A nonempty `skip_file_prefixes` setting supplies a useful caller location; its default empty tuple
still needs a stack level. See [the warning-prefix
regression](https://github.com/astral-sh/ruff/issues/18011).

```py
warnings.warn("test", skip_file_prefixes=(os.path.dirname(__file__),))
# snapshot: no-explicit-stacklevel
warnings.warn("test", skip_file_prefixes=())

_my_prefixes = ("this", "that")
warnings.warn("test", skip_file_prefixes=_my_prefixes)
```

```snapshot
error[B028]: No explicit `stacklevel` keyword argument found
  --> src/mdtest_snippet.py:28:1
   |
28 | warnings.warn("test", skip_file_prefixes=())
   | ^^^^^^^^^^^^^
help: Set `stacklevel=2`
   |
27 | # snapshot: no-explicit-stacklevel
   - warnings.warn("test", skip_file_prefixes=())
28 + warnings.warn("test", stacklevel=2, skip_file_prefixes=())
29 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Parentheses around a keyword value do not interfere with insertion, including a multiline
concatenated message.

<!-- fmt:off -->

```py
# snapshot: no-explicit-stacklevel
warnings.warn("test", category=(DeprecationWarning))
# snapshot: no-explicit-stacklevel
warnings.warn(
    message=(
        "a"
        "b"
    ),
    category=UserWarning,
)

```

```snapshot
error[B028]: No explicit `stacklevel` keyword argument found
  --> src/mdtest_snippet.py:33:1
   |
33 | warnings.warn("test", category=(DeprecationWarning))
   | ^^^^^^^^^^^^^
help: Set `stacklevel=2`
   |
32 | # snapshot: no-explicit-stacklevel
   - warnings.warn("test", category=(DeprecationWarning))
33 + warnings.warn("test", stacklevel=2, category=(DeprecationWarning))
34 | # snapshot: no-explicit-stacklevel
   |
note: This is an unsafe fix and may change runtime behavior


error[B028]: No explicit `stacklevel` keyword argument found
  --> src/mdtest_snippet.py:35:1
   |
35 | warnings.warn(
   | ^^^^^^^^^^^^^
help: Set `stacklevel=2`
   |
35 | warnings.warn(
   -     message=(
36 +     stacklevel=2, message=(
37 |         "a"
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
