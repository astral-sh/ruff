# `unnecessary-if` (`RUF050`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["RUF050"]
```

## Empty bodies without side effects

An `if` whose body consists only of `pass` or ellipsis can be removed when evaluating the condition
has no side effects.

```py
# snapshot: unnecessary-if
if True:
    pass
```

```snapshot
error[RUF050]: Empty `if` statement
 --> src/mdtest_snippet.py:2:1
  |
2 | / if True:
3 | |     pass
  | |________^
help: Remove the `if` statement
  |
1 | # snapshot: unnecessary-if
  - if True:
  -     pass
2 | # error: 1 [unnecessary-if] "Empty `if` statement"
  |
```

```py
# error: 1 [unnecessary-if] "Empty `if` statement"
if True:
    ...

import sys

# error: 1 [unnecessary-if] "Empty `if` statement"
if sys.version_info >= (3, 11):
    pass

# snapshot: unnecessary-if
if x and y:
    pass
```

```snapshot
error[RUF050]: Empty `if` statement
  --> src/mdtest_snippet.py:15:1
   |
15 | / if x and y:
16 | |     pass
   | |________^
help: Remove the `if` statement
   |
14 | # snapshot: unnecessary-if
   - if x and y:
   -     pass
15 | def nested():
   |
```

Removing the only statement from an enclosing suite leaves a `pass` behind.

```py
def nested():
    # snapshot: unnecessary-if
    if a:
        pass
```

```snapshot
error[RUF050]: Empty `if` statement
  --> src/mdtest_snippet.py:19:5
   |
19 | /     if a:
20 | |         pass
   | |____________^
help: Remove the `if` statement
   |
18 |     # snapshot: unnecessary-if
   -     if a:
   -         pass
19 +     pass
20 | # snapshot: unnecessary-if
   |
```

An inline suite has a single-line diagnostic and is removed as a whole.

<!-- fmt:off -->

```py
# snapshot: unnecessary-if
if True: pass
```

```snapshot
error[RUF050]: Empty `if` statement
  --> src/mdtest_snippet.py:22:1
   |
22 | if True: pass
   | ^^^^^^^^^^^^^
help: Remove the `if` statement
   |
21 | # snapshot: unnecessary-if
   - if True: pass
22 | # error: 1 [unnecessary-if] "Empty `if` statement"
   |
```

```py
# error: 1 [unnecessary-if] "Empty `if` statement"
if True: ...
```

<!-- fmt:on -->

Multiple empty statements can be removed together.

```py
# error: 1 [unnecessary-if] "Empty `if` statement"
if True:
    pass
    pass

# snapshot: unnecessary-if
if True:
    pass
    ...
```

```snapshot
error[RUF050]: Empty `if` statement
  --> src/mdtest_snippet.py:31:1
   |
31 | / if True:
32 | |     pass
33 | |     ...
   | |_______^
help: Remove the `if` statement
   |
30 | # snapshot: unnecessary-if
   - if True:
   -     pass
   -     ...
31 | with pytest.raises(ValueError, match=msg):
   |
```

```py
with pytest.raises(ValueError, match=msg):
    # snapshot: unnecessary-if
    if obj1:
        pass
```

```snapshot
error[RUF050]: Empty `if` statement
  --> src/mdtest_snippet.py:36:5
   |
36 | /     if obj1:
37 | |         pass
   | |____________^
help: Remove the `if` statement
   |
35 |     # snapshot: unnecessary-if
   -     if obj1:
   -         pass
36 +     pass
   |
```

## Conditions with side effects

If evaluating the condition can have side effects, the fix retains it as an expression statement.

```py
# snapshot: unnecessary-if
if foo():
    pass
```

```snapshot
error[RUF050]: Empty `if` statement
 --> src/mdtest_snippet.py:2:1
  |
2 | / if foo():
3 | |     pass
  | |________^
help: Remove the `if` statement
  |
1 | # snapshot: unnecessary-if
  - if foo():
  -     pass
2 + foo()
3 | # snapshot: unnecessary-if
  |
```

```py
# snapshot: unnecessary-if
if bar.baz():
    pass
```

```snapshot
error[RUF050]: Empty `if` statement
 --> src/mdtest_snippet.py:5:1
  |
5 | / if bar.baz():
6 | |     pass
  | |________^
help: Remove the `if` statement
  |
4 | # snapshot: unnecessary-if
  - if bar.baz():
  -     pass
5 + bar.baz()
6 |
  |
```

```py

# snapshot: unnecessary-if
if x and foo():
    pass
```

```snapshot
error[RUF050]: Empty `if` statement
  --> src/mdtest_snippet.py:9:1
   |
 9 | / if x and foo():
10 | |     pass
   | |________^
help: Remove the `if` statement
   |
8  | # snapshot: unnecessary-if
   - if x and foo():
   -     pass
9  + x and foo()
10 | # snapshot: unnecessary-if
   |
```

The fix preserves the original expression layout, adding parentheses when they are needed for a
multiline statement.

<!-- fmt:off -->

```py
# snapshot: unnecessary-if
if (
    id(0)
    + 0
):
    pass
```

```snapshot
error[RUF050]: Empty `if` statement
  --> src/mdtest_snippet.py:12:1
   |
12 | / if (
13 | |     id(0)
14 | |     + 0
15 | | ):
16 | |     pass
   | |________^
help: Remove the `if` statement
   |
11 | # snapshot: unnecessary-if
   - if (
12 + (
13 |     id(0)
14 |     + 0
   - ):
   -     pass
15 + )
16 | # snapshot: unnecessary-if
   |
```

<!-- fmt:on -->

```py
# snapshot: unnecessary-if
if foo(
    1,
    2,
):
    pass
```

```snapshot
error[RUF050]: Empty `if` statement
  --> src/mdtest_snippet.py:18:1
   |
18 | / if foo(
19 | |     1,
20 | |     2,
21 | | ):
22 | |     pass
   | |________^
help: Remove the `if` statement
   |
17 | # snapshot: unnecessary-if
   - if foo(
18 + foo(
19 |     1,
20 |     2,
   - ):
   -     pass
21 + )
22 | # snapshot: unnecessary-if
   |
```

Assignment expressions retain their parentheses, whether or not the assigned value is a call.

<!-- fmt:off -->

```py
# snapshot: unnecessary-if
if (x := foo()):
    pass
```

```snapshot
error[RUF050]: Empty `if` statement
  --> src/mdtest_snippet.py:24:1
   |
24 | / if (x := foo()):
25 | |     pass
   | |________^
help: Remove the `if` statement
   |
23 | # snapshot: unnecessary-if
   - if (x := foo()):
   -     pass
24 + (x := foo())
25 | # snapshot: unnecessary-if
   |
```

```py
# snapshot: unnecessary-if
if (x := y):
    pass
```

```snapshot
error[RUF050]: Empty `if` statement
  --> src/mdtest_snippet.py:27:1
   |
27 | / if (x := y):
28 | |     pass
   | |________^
help: Remove the `if` statement
   |
26 | # snapshot: unnecessary-if
   - if (x := y):
   -     pass
27 + (x := y)
28 | class Foo:
   |
```

<!-- fmt:on -->

```py
class Foo:
    # snapshot: unnecessary-if
    if foo():
        pass
```

```snapshot
error[RUF050]: Empty `if` statement
  --> src/mdtest_snippet.py:31:5
   |
31 | /     if foo():
32 | |         pass
   | |____________^
help: Remove the `if` statement
   |
30 |     # snapshot: unnecessary-if
   -     if foo():
   -         pass
31 +     foo()
   |
```

## Accepted bodies and branches

Nonempty bodies, `elif` or `else` branches, and type-checking guards are left alone.

```py
if True:
    bar()

if True:
    pass
    foo()

if True:
    pass
elif True:
    pass

if True:
    pass
else:
    pass

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    pass
```

Comments associated with the header or body suppress the diagnostic.

```py
if True:
    # comment
    pass

if True:
    pass  # comment

if True:  # comment
    pass

if True:
    pass
    # trailing comment
```

The same applies to a comment indented more deeply than the body.

<!-- fmt:off -->

```py
if True:
    pass
        # deeper trailing comment
```

<!-- fmt:on -->
