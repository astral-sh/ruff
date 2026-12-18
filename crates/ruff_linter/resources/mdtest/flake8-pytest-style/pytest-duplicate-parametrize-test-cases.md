# `pytest-duplicate-parametrize-test-cases` (`PT014`)

```toml
target-version = "py315"
lint.select = ["PT014"]
```

## Duplicate literal cases

Ruff reports repeated literal cases and offers an unsafe deletion that removes the duplicate.

```py
import pytest


# snapshot: pytest-duplicate-parametrize-test-cases
@pytest.mark.parametrize("x", [1, 1, 2])
def test_error_literal(x): ...
```

```snapshot
error[PT014]: Duplicate of test case at index 0 in `pytest.mark.parametrize`
 --> src/mdtest_snippet.py:5:35
  |
5 | @pytest.mark.parametrize("x", [1, 1, 2])
  |                                   ^
help: Remove duplicate test case
  |
4 | # snapshot: pytest-duplicate-parametrize-test-cases
  - @pytest.mark.parametrize("x", [1, 1, 2])
5 + @pytest.mark.parametrize("x", [1, 2])
6 | def test_error_literal(x): ...
  |
note: This is an unsafe fix and may change runtime behavior
```

Distinct cases are not reported. Duplicate tuples in a multi-parameter case are reported as well.

```py
@pytest.mark.parametrize("x", [1, 2])
def test_ok(x): ...
```

<!-- fmt:off -->

```py
# snapshot: pytest-duplicate-parametrize-test-cases
@pytest.mark.parametrize('data, spec', [(1.0, 1.0), (1.0, 1.0)])
def test_numbers(data, spec):
    ...

```

```snapshot
error[PT014]: Duplicate of test case at index 0 in `pytest.mark.parametrize`
  --> src/mdtest_snippet.py:10:53
   |
10 | @pytest.mark.parametrize('data, spec', [(1.0, 1.0), (1.0, 1.0)])
   |                                                     ^^^^^^^^^^
help: Remove duplicate test case
   |
9  | # snapshot: pytest-duplicate-parametrize-test-cases
   - @pytest.mark.parametrize('data, spec', [(1.0, 1.0), (1.0, 1.0)])
10 + @pytest.mark.parametrize('data, spec', [(1.0, 1.0)])
11 | def test_numbers(data, spec):
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Duplicate expressions

Ruff recognizes repeated expressions as duplicate cases. Each duplicate refers to its first
occurrence and has an unsafe deletion.

```py
import pytest

a = 1
b = 2
c = 3


# snapshot: pytest-duplicate-parametrize-test-cases
# snapshot: pytest-duplicate-parametrize-test-cases
# error: 41 [pytest-duplicate-parametrize-test-cases] "Duplicate of test case at index 2 in `pytest.mark.parametrize`"
@pytest.mark.parametrize("x", [a, a, b, b, b, c])
def test_error_expr_simple(x): ...
```

```snapshot
error[PT014]: Duplicate of test case at index 0 in `pytest.mark.parametrize`
  --> src/mdtest_snippet.py:11:35
   |
11 | @pytest.mark.parametrize("x", [a, a, b, b, b, c])
   |                                   ^
help: Remove duplicate test case
   |
10 | # error: 41 [pytest-duplicate-parametrize-test-cases] "Duplicate of test case at index 2 in `pytest.mark.parametrize`"
   - @pytest.mark.parametrize("x", [a, a, b, b, b, c])
11 + @pytest.mark.parametrize("x", [a, b, b, b, c])
12 | def test_error_expr_simple(x): ...
   |
note: This is an unsafe fix and may change runtime behavior


error[PT014]: Duplicate of test case at index 2 in `pytest.mark.parametrize`
  --> src/mdtest_snippet.py:11:44
   |
11 | @pytest.mark.parametrize("x", [a, a, b, b, b, c])
   |                                            ^
help: Remove duplicate test case
   |
10 | # error: 41 [pytest-duplicate-parametrize-test-cases] "Duplicate of test case at index 2 in `pytest.mark.parametrize`"
   - @pytest.mark.parametrize("x", [a, a, b, b, b, c])
11 + @pytest.mark.parametrize("x", [a, a, b, b, c])
12 | def test_error_expr_simple(x): ...
   |
note: This is an unsafe fix and may change runtime behavior
```

A comment immediately before a duplicate prevents Ruff from offering a fix.

```py
@pytest.mark.parametrize(
    "x",
    [
        (a, b),
        # snapshot: pytest-duplicate-parametrize-test-cases # comment
        (a, b),
        (b, c),
    ],
)
def test_error_expr_complex(x): ...
```

```snapshot
error[PT014]: Duplicate of test case at index 0 in `pytest.mark.parametrize`
  --> src/mdtest_snippet.py:18:9
   |
18 |         (a, b),
   |         ^^^^^^
help: Remove duplicate test case
```

Parentheses do not make an expression distinct. Removing one or two pairs of parentheses follows
the original source spelling in the deletion.

<!-- fmt:off -->

```py
# snapshot: pytest-duplicate-parametrize-test-cases
# snapshot: pytest-duplicate-parametrize-test-cases
@pytest.mark.parametrize("x", [a, b, (a), c, ((a))])
def test_error_parentheses(x):
    ...
```

```snapshot
error[PT014]: Duplicate of test case at index 0 in `pytest.mark.parametrize`
  --> src/mdtest_snippet.py:25:39
   |
25 | @pytest.mark.parametrize("x", [a, b, (a), c, ((a))])
   |                                       ^
help: Remove duplicate test case
   |
24 | # snapshot: pytest-duplicate-parametrize-test-cases
   - @pytest.mark.parametrize("x", [a, b, (a), c, ((a))])
25 + @pytest.mark.parametrize("x", [a, b, c, ((a))])
26 | def test_error_parentheses(x):
   |
note: This is an unsafe fix and may change runtime behavior


error[PT014]: Duplicate of test case at index 0 in `pytest.mark.parametrize`
  --> src/mdtest_snippet.py:25:48
   |
25 | @pytest.mark.parametrize("x", [a, b, (a), c, ((a))])
   |                                                ^
help: Remove duplicate test case
   |
24 | # snapshot: pytest-duplicate-parametrize-test-cases
   - @pytest.mark.parametrize("x", [a, b, (a), c, ((a))])
25 + @pytest.mark.parametrize("x", [a, b, (a), c])
26 | def test_error_parentheses(x):
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
