# `pytest-parameter-with-default-value` (`PT028`)

```toml
target-version = "py315"
lint.select = ["PT028"]
```

## Default values in test signatures

A default value prevents pytest from injecting a fixture for that parameter. Ruff highlights each
default and displays a deletion suggestion that requires manual review. The suggestion preserves
annotation syntax and handles whitespace, parentheses, positional-only parameters and keyword-only
parameters.

`PT028.py`:

<!-- fmt:off -->

```py
# Errors

# snapshot: pytest-parameter-with-default-value
def test_foo(a=1): ...
# snapshot: pytest-parameter-with-default-value
def test_foo(a = 1): ...
# snapshot: pytest-parameter-with-default-value
def test_foo(a = (1)): ...
# snapshot: pytest-parameter-with-default-value
def test_foo(a: int=1): ...
# snapshot: pytest-parameter-with-default-value
def test_foo(a: int = 1): ...
# snapshot: pytest-parameter-with-default-value
def test_foo(a: (int) = 1): ...
# snapshot: pytest-parameter-with-default-value
def test_foo(a: int = (1)): ...
# snapshot: pytest-parameter-with-default-value
def test_foo(a: (int) = (1)): ...
# snapshot: pytest-parameter-with-default-value
# snapshot: pytest-parameter-with-default-value
# snapshot: pytest-parameter-with-default-value
def test_foo(a=1, /, b=2, *, c=3): ...


# No errors

def test_foo(a): ...
def test_foo(a: int): ...

```

```snapshot
error[PT028]: Test function parameter `a` has a default value
 --> src/PT028.py:4:16
  |
4 | def test_foo(a=1): ...
  |                ^
help: Remove default value
  |
3 | # snapshot: pytest-parameter-with-default-value
  - def test_foo(a=1): ...
4 + def test_foo(a): ...
5 | # snapshot: pytest-parameter-with-default-value
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[PT028]: Test function parameter `a` has a default value
 --> src/PT028.py:6:18
  |
6 | def test_foo(a = 1): ...
  |                  ^
help: Remove default value
  |
5 | # snapshot: pytest-parameter-with-default-value
  - def test_foo(a = 1): ...
6 + def test_foo(a): ...
7 | # snapshot: pytest-parameter-with-default-value
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[PT028]: Test function parameter `a` has a default value
 --> src/PT028.py:8:19
  |
8 | def test_foo(a = (1)): ...
  |                   ^
help: Remove default value
  |
7 | # snapshot: pytest-parameter-with-default-value
  - def test_foo(a = (1)): ...
8 + def test_foo(a): ...
9 | # snapshot: pytest-parameter-with-default-value
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[PT028]: Test function parameter `a` has a default value
  --> src/PT028.py:10:21
   |
10 | def test_foo(a: int=1): ...
   |                     ^
help: Remove default value
   |
9  | # snapshot: pytest-parameter-with-default-value
   - def test_foo(a: int=1): ...
10 + def test_foo(a: int): ...
11 | # snapshot: pytest-parameter-with-default-value
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[PT028]: Test function parameter `a` has a default value
  --> src/PT028.py:12:23
   |
12 | def test_foo(a: int = 1): ...
   |                       ^
help: Remove default value
   |
11 | # snapshot: pytest-parameter-with-default-value
   - def test_foo(a: int = 1): ...
12 + def test_foo(a: int): ...
13 | # snapshot: pytest-parameter-with-default-value
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[PT028]: Test function parameter `a` has a default value
  --> src/PT028.py:14:25
   |
14 | def test_foo(a: (int) = 1): ...
   |                         ^
help: Remove default value
   |
13 | # snapshot: pytest-parameter-with-default-value
   - def test_foo(a: (int) = 1): ...
14 + def test_foo(a: (int)): ...
15 | # snapshot: pytest-parameter-with-default-value
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[PT028]: Test function parameter `a` has a default value
  --> src/PT028.py:16:24
   |
16 | def test_foo(a: int = (1)): ...
   |                        ^
help: Remove default value
   |
15 | # snapshot: pytest-parameter-with-default-value
   - def test_foo(a: int = (1)): ...
16 + def test_foo(a: int): ...
17 | # snapshot: pytest-parameter-with-default-value
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[PT028]: Test function parameter `a` has a default value
  --> src/PT028.py:18:26
   |
18 | def test_foo(a: (int) = (1)): ...
   |                          ^
help: Remove default value
   |
17 | # snapshot: pytest-parameter-with-default-value
   - def test_foo(a: (int) = (1)): ...
18 + def test_foo(a: (int)): ...
19 | # snapshot: pytest-parameter-with-default-value
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[PT028]: Test function parameter `a` has a default value
  --> src/PT028.py:22:16
   |
22 | def test_foo(a=1, /, b=2, *, c=3): ...
   |                ^
help: Remove default value
   |
21 | # snapshot: pytest-parameter-with-default-value
   - def test_foo(a=1, /, b=2, *, c=3): ...
22 + def test_foo(a, /, b=2, *, c=3): ...
23 |
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[PT028]: Test function parameter `b` has a default value
  --> src/PT028.py:22:24
   |
22 | def test_foo(a=1, /, b=2, *, c=3): ...
   |                        ^
help: Remove default value
   |
21 | # snapshot: pytest-parameter-with-default-value
   - def test_foo(a=1, /, b=2, *, c=3): ...
22 + def test_foo(a=1, /, b, *, c=3): ...
23 |
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[PT028]: Test function parameter `c` has a default value
  --> src/PT028.py:22:32
   |
22 | def test_foo(a=1, /, b=2, *, c=3): ...
   |                                ^
help: Remove default value
   |
21 | # snapshot: pytest-parameter-with-default-value
   - def test_foo(a=1, /, b=2, *, c=3): ...
22 + def test_foo(a=1, /, b=2, *, c): ...
23 |
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

<!-- fmt:on -->

## Recognizing test functions

Names beginning with `test` are checked at module scope and inside `Test` classes without an
initializer. Other functions and test-like classes that define `__init__` are not treated as
pytest tests.

`is_pytest_test.py`:

```py
# Errors

# snapshot: pytest-parameter-with-default-value
def test_this_is_a_test(a=1): ...
# error: [pytest-parameter-with-default-value] "Test function parameter `a` has a default value"
def testThisIsAlsoATest(a=1): ...


class TestClass:
    # snapshot: pytest-parameter-with-default-value
    def test_this_too_is_a_test(self, a=1): ...
    # error: [pytest-parameter-with-default-value] "Test function parameter `a` has a default value"
    def testAndOfCourseThis(self, a=1): ...


# No errors


def this_is_not_a_test(a=1): ...


class TestClassLookalike:
    def __init__(self): ...
    def test_this_is_not_a_test(self, a=1): ...
```

```snapshot
error[PT028]: Test function parameter `a` has a default value
 --> src/is_pytest_test.py:4:27
  |
4 | def test_this_is_a_test(a=1): ...
  |                           ^
help: Remove default value
  |
3 | # snapshot: pytest-parameter-with-default-value
  - def test_this_is_a_test(a=1): ...
4 + def test_this_is_a_test(a): ...
5 | # error: [pytest-parameter-with-default-value] "Test function parameter `a` has a default value"
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[PT028]: Test function parameter `a` has a default value
  --> src/is_pytest_test.py:11:41
   |
11 |     def test_this_too_is_a_test(self, a=1): ...
   |                                         ^
help: Remove default value
   |
10 |     # snapshot: pytest-parameter-with-default-value
   -     def test_this_too_is_a_test(self, a=1): ...
11 +     def test_this_too_is_a_test(self, a): ...
12 |     # error: [pytest-parameter-with-default-value] "Test function parameter `a` has a default value"
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```
