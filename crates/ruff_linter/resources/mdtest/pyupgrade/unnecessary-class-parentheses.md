# `unnecessary-class-parentheses` (`UP039`)

```toml
target-version = "py315"
lint.select = ["UP039"]
```

## Classes without bases

An empty base list is unnecessary. The safe fix removes the parentheses from the class header.

<!-- fmt:off -->

```py
# snapshot: unnecessary-class-parentheses
class A():
    pass


```

```snapshot
error[UP039]: Unnecessary parentheses after class definition
 --> src/mdtest_snippet.py:2:8
  |
2 | class A():
  |        ^^
help: Remove parentheses
  |
1 | # snapshot: unnecessary-class-parentheses
  - class A():
2 + class A:
3 |     pass
  |
```

<!-- fmt:on -->

An explicit line continuation after the empty parentheses is preserved by the safe fix.

<!-- fmt:off -->

```py
# snapshot: unnecessary-class-parentheses
class A() \
    :
    pass


```

```snapshot
error[UP039]: Unnecessary parentheses after class definition
 --> src/mdtest_snippet.py:7:8
  |
7 | class A() \
  |        ^^
help: Remove parentheses
  |
6 | # snapshot: unnecessary-class-parentheses
  - class A() \
7 + class A \
8 |     :
  |
```

<!-- fmt:on -->

Decorated classes are checked in the same way.

<!-- fmt:off -->

```py
@decorator()
# error: 8 [unnecessary-class-parentheses] "Unnecessary parentheses after class definition"
class A():
    pass
```

<!-- fmt:on -->

<!-- fmt:off -->

```py

@decorator
# error: 8 [unnecessary-class-parentheses] "Unnecessary parentheses after class definition"
class A():
    pass
```

<!-- fmt:on -->

Classes without parentheses, classes with a base, and classes with a metaclass are accepted.

```py
# OK
class A:
    pass


class A(A):
    pass


class A(metaclass=type):
    pass


@decorator()
class A:
    pass


@decorator
class A:
    pass
```

A multiline empty base list containing a comment is removed by an unsafe fix.

```py
# snapshot: unnecessary-class-parentheses
class Foo(
    # text
): ...
```

```snapshot
error[UP039]: Unnecessary parentheses after class definition
  --> src/mdtest_snippet.py:43:10
   |
43 |   class Foo(
   |  __________^
44 | |     # text
45 | | ): ...
   | |_^
help: Remove parentheses
   |
42 | # snapshot: unnecessary-class-parentheses
   - class Foo(
   -     # text
   - ): ...
43 + class Foo: ...
   |
note: This is an unsafe fix and may change runtime behavior
```

## Continued class headers

The parentheses are also removed when the class header uses an explicit line continuation.

<!-- fmt:off -->

```py
class A \
        ():  # snapshot: unnecessary-class-parentheses
    pass
```

```snapshot
error[UP039]: Unnecessary parentheses after class definition
 --> src/mdtest_snippet.py:2:9
  |
2 |         ():  # snapshot: unnecessary-class-parentheses
  |         ^^
help: Remove parentheses
  |
1 | class A \
  -         ():  # snapshot: unnecessary-class-parentheses
2 +         :  # snapshot: unnecessary-class-parentheses
3 |     pass
  |
```

<!-- fmt:on -->
