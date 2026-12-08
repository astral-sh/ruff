# `useless-object-inheritance` (`UP004`)

```toml
target-version = "py315"
lint.select = ["UP004"]
```

## An explicit object base

A class implicitly inherits from `object`; removing the explicit base is safe when the fix does
not remove a comment.

```py
class A: ...


# snapshot: useless-object-inheritance
class A(object): ...
```

```snapshot
error[UP004]: Class `A` inherits from `object`
 --> src/mdtest_snippet.py:5:9
  |
5 | class A(object): ...
  |         ^^^^^^
help: Remove `object` inheritance
  |
4 | # snapshot: useless-object-inheritance
  - class A(object): ...
5 + class A: ...
6 | # snapshot: useless-object-inheritance
  |
```

An explicit builtin `object` base is also redundant alongside another base, in either order.

```py
# snapshot: useless-object-inheritance
class B(A, object): ...
```

```snapshot
error[UP004]: Class `B` inherits from `object`
 --> src/mdtest_snippet.py:7:12
  |
7 | class B(A, object): ...
  |            ^^^^^^
help: Remove `object` inheritance
  |
6 | # snapshot: useless-object-inheritance
  - class B(A, object): ...
7 + class B(A): ...
8 | # snapshot: useless-object-inheritance
  |
```

```py
# snapshot: useless-object-inheritance
class B(object, A): ...
```

```snapshot
error[UP004]: Class `B` inherits from `object`
 --> src/mdtest_snippet.py:9:9
  |
9 | class B(object, A): ...
  |         ^^^^^^
help: Remove `object` inheritance
   |
8  | # snapshot: useless-object-inheritance
   - class B(object, A): ...
9  + class B(A): ...
10 | class B(
   |
```

A multiline first base is removed without changing the other base.

```py
class B(
    # snapshot: useless-object-inheritance
    object,
    A,
): ...
```

```snapshot
error[UP004]: Class `B` inherits from `object`
  --> src/mdtest_snippet.py:12:5
   |
12 |     object,
   |     ^^^^^^
help: Remove `object` inheritance
   |
11 |     # snapshot: useless-object-inheritance
   -     object,
12 |     A,
   |
```

A nearby comment makes the fix unsafe, although the comment itself remains in place.

```py
class B(
    # snapshot: useless-object-inheritance
    object,
    # Comment on A.
    A,
): ...
```

```snapshot
error[UP004]: Class `B` inherits from `object`
  --> src/mdtest_snippet.py:17:5
   |
17 |     object,
   |     ^^^^^^
help: Remove `object` inheritance
   |
16 |     # snapshot: useless-object-inheritance
   -     object,
17 |     # Comment on A.
   |
note: This is an unsafe fix and may change runtime behavior
```

## Repeated bases, decorators, and shadowing

The function uses the later module-level `object` binding and is not reported. Repeated builtin
`object` bases are diagnosed separately.

Repeated builtin bases can each be safely removed.

```py
def f():
    class A(object): ...


# snapshot: useless-object-inheritance
# snapshot: useless-object-inheritance
class A(object, object): ...
```

```snapshot
error[UP004]: Class `A` inherits from `object`
 --> src/mdtest_snippet.py:7:9
  |
7 | class A(object, object): ...
  |         ^^^^^^
help: Remove `object` inheritance
  |
6 | # snapshot: useless-object-inheritance
  - class A(object, object): ...
7 + class A(object): ...
8 | @decorator()
  |


error[UP004]: Class `A` inherits from `object`
 --> src/mdtest_snippet.py:7:17
  |
7 | class A(object, object): ...
  |                 ^^^^^^
help: Remove `object` inheritance
  |
6 | # snapshot: useless-object-inheritance
  - class A(object, object): ...
7 + class A(object): ...
8 | @decorator()
  |
```

A decorator does not change the safe removal.

```py
@decorator()
# snapshot: useless-object-inheritance
class A(object): ...
```

```snapshot
error[UP004]: Class `A` inherits from `object`
  --> src/mdtest_snippet.py:10:9
   |
10 | class A(object): ...
   |         ^^^^^^
help: Remove `object` inheritance
   |
9  | # snapshot: useless-object-inheritance
   - class A(object): ...
10 + class A: ...
11 | @decorator()  # class A(object):
   |
```

Text resembling a class header inside a decorator comment is preserved.

```py
@decorator()  # class A(object):
# snapshot: useless-object-inheritance
class A(object): ...
```

```snapshot
error[UP004]: Class `A` inherits from `object`
  --> src/mdtest_snippet.py:13:9
   |
13 | class A(object): ...
   |         ^^^^^^
help: Remove `object` inheritance
   |
12 | # snapshot: useless-object-inheritance
   - class A(object): ...
13 + class A: ...
14 | object = A
   |
```

After assigning a class to `object`, that name no longer denotes the builtin.

```py
object = A


class B(object): ...
```

The qualified `builtins.object` base remains recognizable despite the shadowed name.

```py
import builtins


# snapshot: useless-object-inheritance
class Unusual(builtins.object): ...
```

```snapshot
error[UP004]: Class `Unusual` inherits from `object`
  --> src/mdtest_snippet.py:22:15
   |
22 | class Unusual(builtins.object): ...
   |               ^^^^^^^^^^^^^^^
help: Remove `object` inheritance
   |
21 | # snapshot: useless-object-inheritance
   - class Unusual(builtins.object): ...
22 + class Unusual: ...
   |
```

## Comments in multiline class arguments

Removing the redundant argument can also remove nearby comments. Ruff marks those fixes unsafe.

<!-- fmt:off -->

```py
class A(
    # snapshot: useless-object-inheritance
    object,
):
    ...
```

```snapshot
error[UP004]: Class `A` inherits from `object`
 --> src/mdtest_snippet.py:3:5
  |
3 |     object,
  |     ^^^^^^
help: Remove `object` inheritance
  |
  - class A(
  -     # snapshot: useless-object-inheritance
  -     object,
  - ):
1 + class A:
2 |     ...
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
class A(
    # snapshot: useless-object-inheritance
    object
):
    ...
```

```snapshot
error[UP004]: Class `A` inherits from `object`
 --> src/mdtest_snippet.py:8:5
  |
8 |     object
  |     ^^^^^^
help: Remove `object` inheritance
  |
5 |     ...
  - class A(
  -     # snapshot: useless-object-inheritance
  -     object
  - ):
6 + class A:
7 |     ...
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
class A(
    # snapshot: useless-object-inheritance
    object,
    #
):
    ...
```

```snapshot
error[UP004]: Class `A` inherits from `object`
  --> src/mdtest_snippet.py:13:5
   |
13 |     object,
   |     ^^^^^^
help: Remove `object` inheritance
   |
10 |     ...
   - class A(
   -     # snapshot: useless-object-inheritance
   -     object,
   -     #
   - ):
11 + class A:
12 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class A(
    # error: 5 [useless-object-inheritance] "Class `A` inherits from `object`"
    object,
    #
):
    ...
```

```py
class A(
    # snapshot: useless-object-inheritance
    object
    #
):
    ...
```

```snapshot
error[UP004]: Class `A` inherits from `object`
  --> src/mdtest_snippet.py:25:5
   |
25 |     object
   |     ^^^^^^
help: Remove `object` inheritance
   |
22 |     ...
   - class A(
   -     # snapshot: useless-object-inheritance
   -     object
   -     #
   - ):
23 + class A:
24 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class A(
    # error: 5 [useless-object-inheritance] "Class `A` inherits from `object`"
    object
    #
):
    ...
```

```py
class A(
    object,  # snapshot: useless-object-inheritance # )
):
    ...
```

```snapshot
error[UP004]: Class `A` inherits from `object`
  --> src/mdtest_snippet.py:36:5
   |
36 |     object,  # snapshot: useless-object-inheritance # )
   |     ^^^^^^
help: Remove `object` inheritance
   |
34 |     ...
   - class A(
   -     object,  # snapshot: useless-object-inheritance # )
   - ):
35 + class A:
36 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class A(
    object  # snapshot: useless-object-inheritance # )
    ,
):
    ...
```

```snapshot
error[UP004]: Class `A` inherits from `object`
  --> src/mdtest_snippet.py:40:5
   |
40 |     object  # snapshot: useless-object-inheritance # )
   |     ^^^^^^
help: Remove `object` inheritance
   |
38 |     ...
   - class A(
   -     object  # snapshot: useless-object-inheritance # )
   -     ,
   - ):
39 + class A:
40 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
