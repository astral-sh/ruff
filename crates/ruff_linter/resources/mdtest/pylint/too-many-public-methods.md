# `too-many-public-methods` (`PLR0904`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["PLR0904"]
lint.pylint.max-public-methods = 7
```

## Public method count

A class exceeding the configured number of public methods is reported.

```py
from typing import Any, Literal, overload


# snapshot: too-many-public-methods
class Everything:
    foo = 1

    def __init__(self):
        pass

    def _private(self):
        pass

    def method1(self):
        pass

    def method2(self):
        pass

    def method3(self):
        pass

    def method4(self):
        pass

    def method5(self):
        pass

    def method6(self):
        pass

    def method7(self):
        pass

    def method8(self):
        pass

    def method9(self):
        pass
```

```snapshot
error[PLR0904]: Too many public methods (10 > 7)
  --> src/mdtest_snippet.py:5:1
   |
 5 | / class Everything:
 6 | |     foo = 1
 7 | |
 8 | |     def __init__(self):
 9 | |         pass
10 | |
11 | |     def _private(self):
12 | |         pass
13 | |
14 | |     def method1(self):
15 | |         pass
16 | |
17 | |     def method2(self):
18 | |         pass
19 | |
20 | |     def method3(self):
21 | |         pass
22 | |
23 | |     def method4(self):
24 | |         pass
25 | |
26 | |     def method5(self):
27 | |         pass
28 | |
29 | |     def method6(self):
30 | |         pass
31 | |
32 | |     def method7(self):
33 | |         pass
34 | |
35 | |     def method8(self):
36 | |         pass
37 | |
38 | |     def method9(self):
39 | |         pass
   | |____________^
```

Private methods and overloaded declarations do not inflate the public-method count.

```py
class Small:
    def __init__(self):
        pass

    def _private(self):
        pass

    def method1(self):
        pass

    def method2(self):
        pass

    def method3(self):
        pass

    def method4(self):
        pass

    def method5(self):
        pass

    def method6(self):
        pass


class SmallWithOverload:
    @overload
    def method1(self, a: Literal[1]) -> None: ...
    @overload
    def method1(self, a: Literal[2]) -> None: ...
    @overload
    def method1(self, a: Literal[3]) -> None: ...
    @overload
    def method1(self, a: Literal[4]) -> None: ...
    @overload
    def method1(self, a: Literal[5]) -> None: ...
    @overload
    def method1(self, a: Literal[6]) -> None: ...
    @overload
    def method1(self, a: Literal[7]) -> None: ...
    @overload
    def method1(self, a: Literal[8]) -> None: ...
    @overload
    def method1(self, a: Literal[9]) -> None: ...

    def method1(self, a: Any) -> None: ...
```
