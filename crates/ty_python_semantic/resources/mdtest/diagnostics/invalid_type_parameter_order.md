# Invalid Order of Legacy Type Parameters

```toml
[environment]
python-version = "3.13"
```

```py
from typing import TypeVar, Generic, Protocol

T1 = TypeVar("T1", default=int)

T2 = TypeVar("T2")
T3 = TypeVar("T3")

DefaultStrT = TypeVar("DefaultStrT", default=str)

class SubclassMe(Generic[T1, DefaultStrT]):
    x: DefaultStrT

class Baz(SubclassMe[int, DefaultStrT]):
    pass

# snapshot: invalid-generic-class
class Foo(Generic[T1, T2]):
    pass
```

```snapshot
error[invalid-generic-class]: Type parameters without defaults cannot follow type parameters with defaults
  --> src/mdtest_snippet.py:17:19
   |
17 | class Foo(Generic[T1, T2]):
   |                   ^^^^^^
   |                   |
   |                   Type variable `T2` does not have a default
   |                   Earlier TypeVar `T1` has a default
   |
  ::: src/mdtest_snippet.py:3:1
   |
 3 | T1 = TypeVar("T1", default=int)
   | ------------------------------- `T1` defined here
 4 |
 5 | T2 = TypeVar("T2")
   | ------------------ `T2` defined here
```

```py
class Bar(Generic[T2, T1, T3]):  # snapshot: invalid-generic-class
    pass
```

```snapshot
error[invalid-generic-class]: Type parameters without defaults cannot follow type parameters with defaults
  --> src/mdtest_snippet.py:19:19
   |
19 | class Bar(Generic[T2, T1, T3]):  # snapshot: invalid-generic-class
   |                   ^^^^^^^^^^
   |                   |
   |                   Type variable `T3` does not have a default
   |                   Earlier TypeVar `T1` has a default
   |
  ::: src/mdtest_snippet.py:3:1
   |
 3 | T1 = TypeVar("T1", default=int)
   | ------------------------------- `T1` defined here
 4 |
 5 | T2 = TypeVar("T2")
 6 | T3 = TypeVar("T3")
   | ------------------ `T3` defined here
```

```py
class Spam(Generic[T1, T2, DefaultStrT, T3]):  # snapshot: invalid-generic-class
    pass
```

```snapshot
error[invalid-generic-class]: Type parameters without defaults cannot follow type parameters with defaults
  --> src/mdtest_snippet.py:21:20
   |
21 | class Spam(Generic[T1, T2, DefaultStrT, T3]):  # snapshot: invalid-generic-class
   |                    ^^^^^^^^^^^^^^^^^^^^^^^
   |                    |
   |                    Type variables `T2` and `T3` do not have defaults
   |                    Earlier TypeVar `T1` has a default
   |
  ::: src/mdtest_snippet.py:3:1
   |
 3 | T1 = TypeVar("T1", default=int)
   | ------------------------------- `T1` defined here
 4 |
 5 | T2 = TypeVar("T2")
   | ------------------ `T2` defined here
```

```py
class Ham(Protocol[T1, T2, DefaultStrT, T3]):  # snapshot: invalid-generic-class
    pass
```

```snapshot
error[invalid-generic-class]: Type parameters without defaults cannot follow type parameters with defaults
  --> src/mdtest_snippet.py:23:20
   |
23 | class Ham(Protocol[T1, T2, DefaultStrT, T3]):  # snapshot: invalid-generic-class
   |                    ^^^^^^^^^^^^^^^^^^^^^^^
   |                    |
   |                    Type variables `T2` and `T3` do not have defaults
   |                    Earlier TypeVar `T1` has a default
   |
  ::: src/mdtest_snippet.py:3:1
   |
 3 | T1 = TypeVar("T1", default=int)
   | ------------------------------- `T1` defined here
 4 |
 5 | T2 = TypeVar("T2")
   | ------------------ `T2` defined here
```

```py
class VeryBad(
    # snapshot: invalid-generic-class
    # snapshot: invalid-generic-class
    Protocol[T1, T2, DefaultStrT, T3],
    Generic[T1, T2, DefaultStrT, T3],
): ...
```

```snapshot
error[invalid-generic-class]: Cannot both inherit from subscripted `Protocol` and subscripted `Generic`
  --> src/mdtest_snippet.py:28:5
   |
28 |     Protocol[T1, T2, DefaultStrT, T3],
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove the type parameters from the `Protocol` base
   |
27 |     # snapshot: invalid-generic-class
   -     Protocol[T1, T2, DefaultStrT, T3],
28 +     Protocol,
29 |     Generic[T1, T2, DefaultStrT, T3],
   |
note: This is an unsafe fix and may change runtime behavior


error[invalid-generic-class]: Type parameters without defaults cannot follow type parameters with defaults
  --> src/mdtest_snippet.py:28:14
   |
28 |     Protocol[T1, T2, DefaultStrT, T3],
   |              ^^^^^^^^^^^^^^^^^^^^^^^
   |              |
   |              Type variables `T2` and `T3` do not have defaults
   |              Earlier TypeVar `T1` has a default
   |
  ::: src/mdtest_snippet.py:3:1
   |
 3 | T1 = TypeVar("T1", default=int)
   | ------------------------------- `T1` defined here
 4 |
 5 | T2 = TypeVar("T2")
   | ------------------ `T2` defined here
```

The concise message names every type parameter missing a default in both classes and functions.

```py
# error: [invalid-generic-class] "`T2` and `T3` without defaults cannot follow earlier parameter `T1` with a default"
class C(Generic[T1, T2, T3]): ...

# error: [invalid-type-variable-default] "`T2` and `T3` without defaults cannot follow earlier parameter `T1` with a default"
def f(x: T1, y: T2, z: T3) -> None: ...
```
