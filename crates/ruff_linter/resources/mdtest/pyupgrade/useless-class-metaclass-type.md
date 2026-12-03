# `useless-class-metaclass-type` (`UP050`)

```toml
target-version = "py315"
lint.select = ["UP050"]
```

## Default metaclass

`type` is the default metaclass. Removing the explicit keyword is safe when the fix does not
remove a comment. A class that does not specify a metaclass is not reported.

```py
class A: ...


# snapshot: useless-class-metaclass-type
class A(metaclass=type): ...
```

```snapshot
error[UP050]: Class `A` uses `metaclass=type`, which is redundant
 --> src/mdtest_snippet.py:5:9
  |
5 | class A(metaclass=type): ...
  |         ^^^^^^^^^^^^^^
help: Remove `metaclass=type`
  |
4 | # snapshot: useless-class-metaclass-type
  - class A(metaclass=type): ...
5 + class A: ...
6 | # snapshot: useless-class-metaclass-type
  |
```

The explicit default metaclass is also redundant when the class has another base.

```py
# snapshot: useless-class-metaclass-type
class B(A, metaclass=type): ...
```

```snapshot
error[UP050]: Class `B` uses `metaclass=type`, which is redundant
 --> src/mdtest_snippet.py:7:12
  |
7 | class B(A, metaclass=type): ...
  |            ^^^^^^^^^^^^^^
help: Remove `metaclass=type`
  |
6 | # snapshot: useless-class-metaclass-type
  - class B(A, metaclass=type): ...
7 + class B(A): ...
  |
```

## Shadowed and qualified names

The nested class uses the later module-level `type` binding, as does `Foo`; neither refers to the
builtin metaclass.

```py
def foo():
    class A(metaclass=type): ...


type = str


class Foo(metaclass=type): ...
```

A qualified `builtins.type` still refers to the default metaclass and can be removed safely.

```py
import builtins


# snapshot: useless-class-metaclass-type
class A(metaclass=builtins.type): ...
```

```snapshot
error[UP050]: Class `A` uses `metaclass=type`, which is redundant
  --> src/mdtest_snippet.py:13:9
   |
13 | class A(metaclass=builtins.type): ...
   |         ^^^^^^^^^^^^^^^^^^^^^^^
help: Remove `metaclass=type`
   |
12 | # snapshot: useless-class-metaclass-type
   - class A(metaclass=builtins.type): ...
13 + class A: ...
   |
```

## Comments in multiline class arguments

Removing the redundant argument can also remove nearby comments. Ruff marks those fixes unsafe.

<!-- fmt:off -->

```py
class A(
    # snapshot: useless-class-metaclass-type
    metaclass=type
):
    ...
```

```snapshot
error[UP050]: Class `A` uses `metaclass=type`, which is redundant
 --> src/mdtest_snippet.py:3:5
  |
3 |     metaclass=type
  |     ^^^^^^^^^^^^^^
help: Remove `metaclass=type`
  |
  - class A(
  -     # snapshot: useless-class-metaclass-type
  -     metaclass=type
  - ):
1 + class A:
2 |     ...
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
class A(
    # snapshot: useless-class-metaclass-type
    metaclass=type,
    #
):
    ...
```

```snapshot
error[UP050]: Class `A` uses `metaclass=type`, which is redundant
 --> src/mdtest_snippet.py:8:5
  |
8 |     metaclass=type,
  |     ^^^^^^^^^^^^^^
help: Remove `metaclass=type`
  |
5 |     ...
  - class A(
  -     # snapshot: useless-class-metaclass-type
  -     metaclass=type,
  -     #
  - ):
6 + class A:
7 |     ...
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
class B(
    A,
    # snapshot: useless-class-metaclass-type # comment
    metaclass=type,
):
    ...
```

```snapshot
error[UP050]: Class `B` uses `metaclass=type`, which is redundant
  --> src/mdtest_snippet.py:15:5
   |
15 |     metaclass=type,
   |     ^^^^^^^^^^^^^^
help: Remove `metaclass=type`
   |
13 |     A,
   -     # snapshot: useless-class-metaclass-type # comment
   -     metaclass=type,
14 | ):
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class A(
    metaclass=type  # snapshot: useless-class-metaclass-type # comment
    ,
):
    ...
```

```snapshot
error[UP050]: Class `A` uses `metaclass=type`, which is redundant
  --> src/mdtest_snippet.py:19:5
   |
19 |     metaclass=type  # snapshot: useless-class-metaclass-type # comment
   |     ^^^^^^^^^^^^^^
help: Remove `metaclass=type`
   |
17 |     ...
   - class A(
   -     metaclass=type  # snapshot: useless-class-metaclass-type # comment
   -     ,
   - ):
18 + class A:
19 |     ...
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
