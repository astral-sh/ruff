# No matching overload diagnostics

## Calls to overloaded functions

```py
from typing import overload

@overload
def f(x: int) -> int: ...
@overload
def f(x: str) -> str: ...
def f(x: int | str) -> int | str:
    return x

f(b"foo")  # snapshot: no-matching-overload
```

```snapshot
error[no-matching-overload]: No overload of function `f` matches arguments
  --> src/mdtest_snippet.py:10:1
   |
10 | f(b"foo")  # snapshot: no-matching-overload
   | ^^^^^^^^^
info: First overload defined here
 --> src/mdtest_snippet.py:3:1
  |
3 | / @overload
4 | | def f(x: int) -> int: ...
  | |_________________________^ First overload defined here
info: Possible overloads for function `f`:
info:   (x: int) -> int
info:   (x: str) -> str
info: Overload implementation defined here
 --> src/mdtest_snippet.py:7:5
  |
7 | def f(x: int | str) -> int | str:
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Call to function with many unmatched overloads

Note that it would be fine to use `pow` here as an example of a routine with many overloads, but at
time of writing (2025-05-14), ty doesn't support some of the type signatures of those overloads.
Which in turn makes snapshotting a bit annoying, since the output can depend on how ty is compiled
(because of how `Todo` types are dealt with when `debug_assertions` is enabled versus disabled).

```py
from typing import overload

class Foo: ...

@overload
def foo(a: int, b: int, c: int): ...
@overload
def foo(a: str, b: int, c: int): ...
@overload
def foo(a: int, b: str, c: int): ...
@overload
def foo(a: int, b: int, c: str): ...
@overload
def foo(a: str, b: str, c: int): ...
@overload
def foo(a: int, b: str, c: str): ...
@overload
def foo(a: str, b: str, c: str): ...
@overload
def foo(a: int, b: int, c: int): ...
@overload
def foo(a: float, b: int, c: int): ...
@overload
def foo(a: int, b: float, c: int): ...
@overload
def foo(a: int, b: int, c: float): ...
@overload
def foo(a: float, b: float, c: int): ...
@overload
def foo(a: int, b: float, c: float): ...
@overload
def foo(a: float, b: float, c: float): ...
@overload
def foo(a: str, b: str, c: str): ...
@overload
def foo(a: float, b: str, c: str): ...
@overload
def foo(a: str, b: float, c: str): ...
@overload
def foo(a: str, b: str, c: float): ...
@overload
def foo(a: float, b: float, c: str): ...
@overload
def foo(a: str, b: float, c: float): ...
@overload
def foo(a: float, b: float, c: float): ...
def foo(a, b, c): ...

foo(Foo(), Foo())  # snapshot: no-matching-overload
```

```snapshot
error[no-matching-overload]: No overload of function `foo` matches arguments
  --> src/mdtest_snippet.py:49:1
   |
49 | foo(Foo(), Foo())  # snapshot: no-matching-overload
   | ^^^^^^^^^^^^^^^^^
info: First overload defined here
 --> src/mdtest_snippet.py:5:1
  |
5 | / @overload
6 | | def foo(a: int, b: int, c: int): ...
  | |____________________________________^ First overload defined here
info: Possible overloads for function `foo`:
info:   (a: int, b: int, c: int) -> Unknown
info:   (a: str, b: int, c: int) -> Unknown
info:   (a: int, b: str, c: int) -> Unknown
info:   (a: int, b: int, c: str) -> Unknown
info:   (a: str, b: str, c: int) -> Unknown
info:   (a: int, b: str, c: str) -> Unknown
info:   (a: str, b: str, c: str) -> Unknown
info:   (a: int, b: int, c: int) -> Unknown
info:   (a: float, b: int, c: int) -> Unknown
info:   (a: int, b: float, c: int) -> Unknown
info:   (a: int, b: int, c: float) -> Unknown
info:   (a: float, b: float, c: int) -> Unknown
info:   (a: int, b: float, c: float) -> Unknown
info:   (a: float, b: float, c: float) -> Unknown
info:   (a: str, b: str, c: str) -> Unknown
info:   (a: float, b: str, c: str) -> Unknown
info:   (a: str, b: float, c: str) -> Unknown
info:   (a: str, b: str, c: float) -> Unknown
info:   (a: float, b: float, c: str) -> Unknown
info:   (a: str, b: float, c: float) -> Unknown
info:   (a: float, b: float, c: float) -> Unknown
info: Overload implementation defined here
  --> src/mdtest_snippet.py:47:5
   |
47 | def foo(a, b, c): ...
   |     ^^^^^^^^^^^^
```

## Call to function with too many unmatched overloads

This is like the above example, but has an excessive number of overloads to the point that ty will
cut off the list in the diagnostic and emit a message stating the number of omitted overloads.

```py
from typing import overload

class Foo: ...

@overload
def foo(a: int, b: int, c: int): ...
@overload
def foo(a: str, b: int, c: int): ...
@overload
def foo(a: int, b: str, c: int): ...
@overload
def foo(a: int, b: int, c: str): ...
@overload
def foo(a: str, b: str, c: int): ...
@overload
def foo(a: int, b: str, c: str): ...
@overload
def foo(a: str, b: str, c: str): ...
@overload
def foo(a: int, b: int, c: int): ...
@overload
def foo(a: float, b: int, c: int): ...
@overload
def foo(a: int, b: float, c: int): ...
@overload
def foo(a: int, b: int, c: float): ...
@overload
def foo(a: float, b: float, c: int): ...
@overload
def foo(a: int, b: float, c: float): ...
@overload
def foo(a: float, b: float, c: float): ...
@overload
def foo(a: str, b: str, c: str): ...
@overload
def foo(a: float, b: str, c: str): ...
@overload
def foo(a: str, b: float, c: str): ...
@overload
def foo(a: str, b: str, c: float): ...
@overload
def foo(a: float, b: float, c: str): ...
@overload
def foo(a: str, b: float, c: float): ...
@overload
def foo(a: float, b: float, c: float): ...
@overload
def foo(a: list[int], b: list[int], c: list[int]): ...
@overload
def foo(a: list[str], b: list[int], c: list[int]): ...
@overload
def foo(a: list[int], b: list[str], c: list[int]): ...
@overload
def foo(a: list[int], b: list[int], c: list[str]): ...
@overload
def foo(a: list[str], b: list[str], c: list[int]): ...
@overload
def foo(a: list[int], b: list[str], c: list[str]): ...
@overload
def foo(a: list[str], b: list[str], c: list[str]): ...
@overload
def foo(a: list[int], b: list[int], c: list[int]): ...
@overload
def foo(a: list[float], b: list[int], c: list[int]): ...
@overload
def foo(a: list[int], b: list[float], c: list[int]): ...
@overload
def foo(a: list[int], b: list[int], c: list[float]): ...
@overload
def foo(a: list[float], b: list[float], c: list[int]): ...
@overload
def foo(a: list[int], b: list[float], c: list[float]): ...
@overload
def foo(a: list[float], b: list[float], c: list[float]): ...
@overload
def foo(a: list[str], b: list[str], c: list[str]): ...
@overload
def foo(a: list[float], b: list[str], c: list[str]): ...
@overload
def foo(a: list[str], b: list[float], c: list[str]): ...
@overload
def foo(a: list[str], b: list[str], c: list[float]): ...
@overload
def foo(a: list[float], b: list[float], c: list[str]): ...
@overload
def foo(a: list[str], b: list[float], c: list[float]): ...
@overload
def foo(a: list[float], b: list[float], c: list[float]): ...
@overload
def foo(a: bool, b: bool, c: bool): ...
@overload
def foo(a: str, b: bool, c: bool): ...
@overload
def foo(a: bool, b: str, c: bool): ...
@overload
def foo(a: bool, b: bool, c: str): ...
@overload
def foo(a: str, b: str, c: bool): ...
@overload
def foo(a: bool, b: str, c: str): ...
@overload
def foo(a: str, b: str, c: str): ...
@overload
def foo(a: int, b: int, c: int): ...
@overload
def foo(a: bool, b: int, c: int): ...
@overload
def foo(a: int, b: bool, c: int): ...
@overload
def foo(a: int, b: int, c: bool): ...
@overload
def foo(a: bool, b: bool, c: int): ...
@overload
def foo(a: int, b: bool, c: bool): ...
@overload
def foo(a: str, b: str, c: str): ...
@overload
def foo(a: float, b: bool, c: bool): ...
@overload
def foo(a: bool, b: float, c: bool): ...
@overload
def foo(a: bool, b: bool, c: float): ...
@overload
def foo(a: float, b: float, c: bool): ...
@overload
def foo(a: bool, b: float, c: float): ...
def foo(a, b, c): ...

foo(Foo(), Foo())  # snapshot: no-matching-overload
```

```snapshot
error[no-matching-overload]: No overload of function `foo` matches arguments
   --> src/mdtest_snippet.py:129:1
    |
129 | foo(Foo(), Foo())  # snapshot: no-matching-overload
    | ^^^^^^^^^^^^^^^^^
info: First overload defined here
 --> src/mdtest_snippet.py:5:1
  |
5 | / @overload
6 | | def foo(a: int, b: int, c: int): ...
  | |____________________________________^ First overload defined here
info: Possible overloads for function `foo`:
info:   (a: int, b: int, c: int) -> Unknown
info:   (a: str, b: int, c: int) -> Unknown
info:   (a: int, b: str, c: int) -> Unknown
info:   (a: int, b: int, c: str) -> Unknown
info:   (a: str, b: str, c: int) -> Unknown
info:   (a: int, b: str, c: str) -> Unknown
info:   (a: str, b: str, c: str) -> Unknown
info:   (a: int, b: int, c: int) -> Unknown
info:   (a: float, b: int, c: int) -> Unknown
info:   (a: int, b: float, c: int) -> Unknown
info:   (a: int, b: int, c: float) -> Unknown
info:   (a: float, b: float, c: int) -> Unknown
info:   (a: int, b: float, c: float) -> Unknown
info:   (a: float, b: float, c: float) -> Unknown
info:   (a: str, b: str, c: str) -> Unknown
info:   (a: float, b: str, c: str) -> Unknown
info:   (a: str, b: float, c: str) -> Unknown
info:   (a: str, b: str, c: float) -> Unknown
info:   (a: float, b: float, c: str) -> Unknown
info:   (a: str, b: float, c: float) -> Unknown
info:   (a: float, b: float, c: float) -> Unknown
info:   (a: list[int], b: list[int], c: list[int]) -> Unknown
info:   (a: list[str], b: list[int], c: list[int]) -> Unknown
info:   (a: list[int], b: list[str], c: list[int]) -> Unknown
info:   (a: list[int], b: list[int], c: list[str]) -> Unknown
info:   (a: list[str], b: list[str], c: list[int]) -> Unknown
info:   (a: list[int], b: list[str], c: list[str]) -> Unknown
info:   (a: list[str], b: list[str], c: list[str]) -> Unknown
info:   (a: list[int], b: list[int], c: list[int]) -> Unknown
info:   (a: list[float], b: list[int], c: list[int]) -> Unknown
info:   (a: list[int], b: list[float], c: list[int]) -> Unknown
info:   (a: list[int], b: list[int], c: list[float]) -> Unknown
info:   (a: list[float], b: list[float], c: list[int]) -> Unknown
info:   (a: list[int], b: list[float], c: list[float]) -> Unknown
info:   (a: list[float], b: list[float], c: list[float]) -> Unknown
info:   (a: list[str], b: list[str], c: list[str]) -> Unknown
info:   (a: list[float], b: list[str], c: list[str]) -> Unknown
info:   (a: list[str], b: list[float], c: list[str]) -> Unknown
info:   (a: list[str], b: list[str], c: list[float]) -> Unknown
info:   (a: list[float], b: list[float], c: list[str]) -> Unknown
info:   (a: list[str], b: list[float], c: list[float]) -> Unknown
info:   (a: list[float], b: list[float], c: list[float]) -> Unknown
info:   (a: bool, b: bool, c: bool) -> Unknown
info:   (a: str, b: bool, c: bool) -> Unknown
info:   (a: bool, b: str, c: bool) -> Unknown
info:   (a: bool, b: bool, c: str) -> Unknown
info:   (a: str, b: str, c: bool) -> Unknown
info:   (a: bool, b: str, c: str) -> Unknown
info:   (a: str, b: str, c: str) -> Unknown
info:   (a: int, b: int, c: int) -> Unknown
info: ... omitted 11 overloads
info: Overload implementation defined here
   --> src/mdtest_snippet.py:127:5
    |
127 | def foo(a, b, c): ...
    |     ^^^^^^^^^^^^
```

## Calls to overloaded functions with lots of parameters

```py
from typing import overload

@overload
def f(
    lion: int,
    turtle: int,
    tortoise: int,
    goat: int,
    capybara: int,
    chicken: int,
    ostrich: int,
    gorilla: int,
    giraffe: int,
    condor: int,
    kangaroo: int,
    anaconda: int,
    tarantula: int,
    millipede: int,
    leopard: int,
    hyena: int,
) -> int: ...
@overload
def f(
    lion: str,
    turtle: str,
    tortoise: str,
    goat: str,
    capybara: str,
    chicken: str,
    ostrich: str,
    gorilla: str,
    giraffe: str,
    condor: str,
    kangaroo: str,
    anaconda: str,
    tarantula: str,
    millipede: str,
    leopard: str,
    hyena: str,
) -> str: ...
def f(
    lion: int | str,
    turtle: int | str,
    tortoise: int | str,
    goat: int | str,
    capybara: int | str,
    chicken: int | str,
    ostrich: int | str,
    gorilla: int | str,
    giraffe: int | str,
    condor: int | str,
    kangaroo: int | str,
    anaconda: int | str,
    tarantula: int | str,
    millipede: int | str,
    leopard: int | str,
    hyena: int | str,
) -> int | str:
    return 0

f(b"foo")  # snapshot: no-matching-overload
```

```snapshot
error[no-matching-overload]: No overload of function `f` matches arguments
  --> src/mdtest_snippet.py:61:1
   |
61 | f(b"foo")  # snapshot: no-matching-overload
   | ^^^^^^^^^
info: First overload defined here
  --> src/mdtest_snippet.py:3:1
   |
 3 | / @overload
 4 | | def f(
 5 | |     lion: int,
 6 | |     turtle: int,
 7 | |     tortoise: int,
 8 | |     goat: int,
 9 | |     capybara: int,
10 | |     chicken: int,
11 | |     ostrich: int,
12 | |     gorilla: int,
13 | |     giraffe: int,
14 | |     condor: int,
15 | |     kangaroo: int,
16 | |     anaconda: int,
17 | |     tarantula: int,
18 | |     millipede: int,
19 | |     leopard: int,
20 | |     hyena: int,
21 | | ) -> int: ...
   | |_____________^ First overload defined here
info: Possible overloads for function `f`:
info:   (lion: int, turtle: int, tortoise: int, goat: int, capybara: int, chicken: int, ostrich: int, gorilla: int, giraffe: int, condor: int, kangaroo: int, anaconda: int, tarantula: int, millipede: int, leopard: int, hyena: int) -> int
info:   (lion: str, turtle: str, tortoise: str, goat: str, capybara: str, chicken: str, ostrich: str, gorilla: str, giraffe: str, condor: str, kangaroo: str, anaconda: str, tarantula: str, millipede: str, leopard: str, hyena: str) -> str
info: Overload implementation defined here
  --> src/mdtest_snippet.py:41:5
   |
41 |   def f(
   |  _____^
42 | |     lion: int | str,
43 | |     turtle: int | str,
44 | |     tortoise: int | str,
45 | |     goat: int | str,
46 | |     capybara: int | str,
47 | |     chicken: int | str,
48 | |     ostrich: int | str,
49 | |     gorilla: int | str,
50 | |     giraffe: int | str,
51 | |     condor: int | str,
52 | |     kangaroo: int | str,
53 | |     anaconda: int | str,
54 | |     tarantula: int | str,
55 | |     millipede: int | str,
56 | |     leopard: int | str,
57 | |     hyena: int | str,
58 | | ) -> int | str:
   | |______________^
```

## A method call with unmatched overloads

```py
from typing import overload

class Foo:
    @overload
    def bar(self, x: int) -> int: ...
    @overload
    def bar(self, x: str) -> str: ...
    def bar(self, x: int | str) -> int | str:
        return x

foo = Foo()
foo.bar(b"wat")  # snapshot: no-matching-overload
```

```snapshot
error[no-matching-overload]: No overload of bound method `Foo.bar` matches arguments
  --> src/mdtest_snippet.py:12:1
   |
12 | foo.bar(b"wat")  # snapshot: no-matching-overload
   | ^^^^^^^^^^^^^^^
info: First overload defined here
 --> src/mdtest_snippet.py:4:5
  |
4 | /     @overload
5 | |     def bar(self, x: int) -> int: ...
  | |_____________________________________^ First overload defined here
info: Possible overloads for bound method `bar`:
info:   (self, x: int) -> int
info:   (self, x: str) -> str
info: Overload implementation defined here
 --> src/mdtest_snippet.py:8:9
  |
8 |     def bar(self, x: int | str) -> int | str:
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## An explicit `__get__` call on an overloaded function

The overloads used to bind `__get__` are synthesized separately from the declarations of `f`.
Diagnostics should still show every overload declaration of `f`.

```py
from typing import overload

@overload
def f(x: int) -> int: ...
@overload
def f(x: str) -> str: ...
@overload
def f(x: bytes) -> bytes: ...
def f(x: int | str | bytes) -> int | str | bytes:
    return x

f.__get__()  # snapshot: no-matching-overload
```

```snapshot
error[no-matching-overload]: No overload of method wrapper `__get__` of function `f` matches arguments
  --> src/mdtest_snippet.py:12:1
   |
12 | f.__get__()  # snapshot: no-matching-overload
   | ^^^^^^^^^^^
info: First overload defined here
 --> src/mdtest_snippet.py:3:1
  |
3 | / @overload
4 | | def f(x: int) -> int: ...
  | |_________________________^ First overload defined here
info: Possible overloads for method wrapper `__get__` of function `f`:
info:   (x: int) -> int
info:   (x: str) -> str
info:   (x: bytes) -> bytes
info: Overload implementation defined here
 --> src/mdtest_snippet.py:9:5
  |
9 | def f(x: int | str | bytes) -> int | str | bytes:
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## A class constructor with unmatched overloads

TODO: At time of writing (2025-05-15), this has non-ideal diagnostics that doesn't show the
unmatched overloads.

```py
type()  # snapshot: no-matching-overload
```

```snapshot
error[no-matching-overload]: No overload of class `type` matches arguments
 --> src/mdtest_snippet.py:1:1
  |
1 | type()  # snapshot: no-matching-overload
  | ^^^^^^
help: `builtins.type()` can either be called with one or three positional arguments (got 0)
```
