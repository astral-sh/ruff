# `meta-class-abc-meta` (`FURB180`)

```toml
target-version = "py315"
lint.select = ["FURB180"]
lint.preview = true
```

## ABC metaclasses

Classes using `ABCMeta` can inherit from `ABC` instead. Existing bases and metaclasses, aliases, and comments determine the edit and its safety.

```py
import abc
from abc import abstractmethod, ABCMeta
```

```py
# snapshot: meta-class-abc-meta
class A0(metaclass=abc.ABCMeta):
    @abstractmethod
    def foo(self):
        pass
```

```snapshot
error[FURB180]: Use of `metaclass=abc.ABCMeta` to define abstract base class
 --> src/mdtest_snippet.py:4:10
  |
4 | class A0(metaclass=abc.ABCMeta):
  |          ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `abc.ABC`
  |
3 | # snapshot: meta-class-abc-meta
  - class A0(metaclass=abc.ABCMeta):
4 + class A0(abc.ABC):
5 |     @abstractmethod
  |
```

```py
# snapshot: meta-class-abc-meta
class A1(metaclass=ABCMeta):
    @abstractmethod
    def foo(self):
        pass
```

```snapshot
error[FURB180]: Use of `metaclass=abc.ABCMeta` to define abstract base class
 --> src/mdtest_snippet.py:9:10
  |
9 | class A1(metaclass=ABCMeta):
  |          ^^^^^^^^^^^^^^^^^
help: Replace with `abc.ABC`
   |
8  | # snapshot: meta-class-abc-meta
   - class A1(metaclass=ABCMeta):
9  + class A1(abc.ABC):
10 |     @abstractmethod
   |
```

```py
class B0:
    def __init_subclass__(cls, **kwargs):
        super().__init_subclass__()


class B1:
    pass
```

```py
# snapshot: meta-class-abc-meta
class A2(B0, B1, metaclass=ABCMeta):
    @abstractmethod
    def foo(self):
        pass
```

```snapshot
error[FURB180]: Use of `metaclass=abc.ABCMeta` to define abstract base class
  --> src/mdtest_snippet.py:21:18
   |
21 | class A2(B0, B1, metaclass=ABCMeta):
   |                  ^^^^^^^^^^^^^^^^^
help: Replace with `abc.ABC`
   |
20 | # snapshot: meta-class-abc-meta
   - class A2(B0, B1, metaclass=ABCMeta):
21 + class A2(B0, B1, abc.ABC):
22 |     @abstractmethod
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: meta-class-abc-meta
class A3(B0, before_metaclass=1, metaclass=abc.ABCMeta):
    pass
```

```snapshot
error[FURB180]: Use of `metaclass=abc.ABCMeta` to define abstract base class
  --> src/mdtest_snippet.py:26:34
   |
26 | class A3(B0, before_metaclass=1, metaclass=abc.ABCMeta):
   |                                  ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `abc.ABC`
   |
25 | # snapshot: meta-class-abc-meta
   - class A3(B0, before_metaclass=1, metaclass=abc.ABCMeta):
26 + class A3(B0, abc.ABC, before_metaclass=1):
27 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
# OK


class Meta(type):
    def __new__(cls, *args, **kwargs):
        return super().__new__(cls, *args)


class A4(metaclass=Meta, no_metaclass=ABCMeta):
    @abstractmethod
    def foo(self):
        pass


class A5(metaclass=Meta):
    pass


class A6(abc.ABC):
    @abstractmethod
    def foo(self):
        pass


class A7(B0, abc.ABC, B1):
    @abstractmethod
    def foo(self):
        pass
```

```py
# Regression tests for https://github.com/astral-sh/ruff/issues/17162
class A8(abc.ABC, metaclass=ABCMeta):  # snapshot: meta-class-abc-meta
    @abstractmethod
    def foo(self):
        pass
```

```snapshot
error[FURB180]: Use of `metaclass=abc.ABCMeta` to define abstract base class
  --> src/mdtest_snippet.py:57:19
   |
57 | class A8(abc.ABC, metaclass=ABCMeta):  # snapshot: meta-class-abc-meta
   |                   ^^^^^^^^^^^^^^^^^
help: Replace with `abc.ABC`
   |
56 | # Regression tests for https://github.com/astral-sh/ruff/issues/17162
   - class A8(abc.ABC, metaclass=ABCMeta):  # snapshot: meta-class-abc-meta
57 + class A8(abc.ABC):  # snapshot: meta-class-abc-meta
58 |     @abstractmethod
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def a9():
    from abc import ABC

    class A9(ABC, metaclass=ABCMeta):  # snapshot: meta-class-abc-meta
        @abstractmethod
        def foo(self):
            pass
```

```snapshot
error[FURB180]: Use of `metaclass=abc.ABCMeta` to define abstract base class
  --> src/mdtest_snippet.py:64:19
   |
64 |     class A9(ABC, metaclass=ABCMeta):  # snapshot: meta-class-abc-meta
   |                   ^^^^^^^^^^^^^^^^^
help: Replace with `abc.ABC`
   |
63 |
   -     class A9(ABC, metaclass=ABCMeta):  # snapshot: meta-class-abc-meta
64 +     class A9(ABC):  # snapshot: meta-class-abc-meta
65 |         @abstractmethod
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
def a10():
    from abc import ABC as ABCAlternativeName

    class A10(ABCAlternativeName, metaclass=ABCMeta):  # snapshot: meta-class-abc-meta
        @abstractmethod
        def foo(self):
            pass
```

```snapshot
error[FURB180]: Use of `metaclass=abc.ABCMeta` to define abstract base class
  --> src/mdtest_snippet.py:71:35
   |
71 |     class A10(ABCAlternativeName, metaclass=ABCMeta):  # snapshot: meta-class-abc-meta
   |                                   ^^^^^^^^^^^^^^^^^
help: Replace with `abc.ABC`
   |
70 |
   -     class A10(ABCAlternativeName, metaclass=ABCMeta):  # snapshot: meta-class-abc-meta
71 +     class A10(ABCAlternativeName):  # snapshot: meta-class-abc-meta
72 |         @abstractmethod
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class MyMetaClass(abc.ABC): ...
```

```py
class A11(MyMetaClass, metaclass=ABCMeta):  # snapshot: meta-class-abc-meta
    @abstractmethod
    def foo(self):
        pass
```

```snapshot
error[FURB180]: Use of `metaclass=abc.ABCMeta` to define abstract base class
  --> src/mdtest_snippet.py:76:24
   |
76 | class A11(MyMetaClass, metaclass=ABCMeta):  # snapshot: meta-class-abc-meta
   |                        ^^^^^^^^^^^^^^^^^
help: Replace with `abc.ABC`
   |
75 | class MyMetaClass(abc.ABC): ...
   - class A11(MyMetaClass, metaclass=ABCMeta):  # snapshot: meta-class-abc-meta
76 + class A11(MyMetaClass):  # snapshot: meta-class-abc-meta
77 |     @abstractmethod
   |
note: This is an unsafe fix and may change runtime behavior
```

```py
class A12(
    keyword_argument=1,
    # snapshot: meta-class-abc-meta # comment
    metaclass=abc.ABCMeta,
):  # FURB180
    pass
```

```snapshot
error[FURB180]: Use of `metaclass=abc.ABCMeta` to define abstract base class
  --> src/mdtest_snippet.py:83:5
   |
83 |     metaclass=abc.ABCMeta,
   |     ^^^^^^^^^^^^^^^^^^^^^
help: Replace with `abc.ABC`
   |
80 | class A12(
   -     keyword_argument=1,
   -     # snapshot: meta-class-abc-meta # comment
   -     metaclass=abc.ABCMeta,
81 +     abc.ABC, keyword_argument=1,
82 | ):  # FURB180
   |
note: This is an unsafe fix and may change runtime behavior
```
