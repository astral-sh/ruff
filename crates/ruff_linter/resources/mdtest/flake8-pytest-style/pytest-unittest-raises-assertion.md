# `pytest-unittest-raises-assertion` (`PT027`)

```toml
target-version = "py315"
lint.select = ["PT027"]
```

## unittest exception assertions

Use `pytest.raises` instead of unittest’s exception assertion methods. Ruff offers unsafe fixes
that add a pytest import and rewrite positional or keyword exception arguments.

Regex assertions become `pytest.raises(..., match=...)`, including the legacy method spelling and
either keyword order.

A `msg` argument or a comment inside the assertion prevents the rewrite; the diagnostic and
guidance remain.

```py
import unittest


class Test(unittest.TestCase):
    def test_errors(self):
        # snapshot: pytest-unittest-raises-assertion
        with self.assertRaises(ValueError):
            raise ValueError
        # snapshot: pytest-unittest-raises-assertion
        with self.assertRaises(expected_exception=ValueError):
            raise ValueError

        # snapshot: pytest-unittest-raises-assertion
        with self.failUnlessRaises(ValueError):
            raise ValueError

        # snapshot: pytest-unittest-raises-assertion
        with self.assertRaisesRegex(ValueError, "test"):
            raise ValueError("test")

        # snapshot: pytest-unittest-raises-assertion
        with self.assertRaisesRegex(ValueError, expected_regex="test"):
            raise ValueError("test")

        # snapshot: pytest-unittest-raises-assertion
        with self.assertRaisesRegex(
            expected_exception=ValueError, expected_regex="test"
        ):
            raise ValueError("test")

        # snapshot: pytest-unittest-raises-assertion
        with self.assertRaisesRegex(
            expected_regex="test", expected_exception=ValueError
        ):
            raise ValueError("test")

        # snapshot: pytest-unittest-raises-assertion
        with self.assertRaisesRegexp(ValueError, "test"):
            raise ValueError("test")

    def test_unfixable_errors(self):
        # snapshot: pytest-unittest-raises-assertion
        with self.assertRaises(ValueError, msg="msg"):
            raise ValueError

        # snapshot: pytest-unittest-raises-assertion
        with self.assertRaises(
            # comment
            ValueError
        ):
            raise ValueError

        with (
            # snapshot: pytest-unittest-raises-assertion
            self
            # comment
            .assertRaises(ValueError)
        ):
            raise ValueError
```

```snapshot
error[PT027]: Use `pytest.raises` instead of unittest-style `assertRaises`
 --> src/mdtest_snippet.py:7:14
  |
7 |         with self.assertRaises(ValueError):
  |              ^^^^^^^^^^^^^^^^^
help: Replace `assertRaises` with `pytest.raises`
  |
1 | import unittest
2 + import pytest
3 |
--------------------------------------------------------------------------------
7 |         # snapshot: pytest-unittest-raises-assertion
  -         with self.assertRaises(ValueError):
8 +         with pytest.raises(ValueError):
9 |             raise ValueError
  |
note: This is an unsafe fix and may change runtime behavior


error[PT027]: Use `pytest.raises` instead of unittest-style `assertRaises`
  --> src/mdtest_snippet.py:10:14
   |
10 |         with self.assertRaises(expected_exception=ValueError):
   |              ^^^^^^^^^^^^^^^^^
help: Replace `assertRaises` with `pytest.raises`
   |
1  | import unittest
2  + import pytest
3  |
--------------------------------------------------------------------------------
10 |         # snapshot: pytest-unittest-raises-assertion
   -         with self.assertRaises(expected_exception=ValueError):
11 +         with pytest.raises(ValueError):
12 |             raise ValueError
   |
note: This is an unsafe fix and may change runtime behavior


error[PT027]: Use `pytest.raises` instead of unittest-style `failUnlessRaises`
  --> src/mdtest_snippet.py:14:14
   |
14 |         with self.failUnlessRaises(ValueError):
   |              ^^^^^^^^^^^^^^^^^^^^^
help: Replace `failUnlessRaises` with `pytest.raises`
   |
1  | import unittest
2  + import pytest
3  |
--------------------------------------------------------------------------------
14 |         # snapshot: pytest-unittest-raises-assertion
   -         with self.failUnlessRaises(ValueError):
15 +         with pytest.raises(ValueError):
16 |             raise ValueError
   |
note: This is an unsafe fix and may change runtime behavior


error[PT027]: Use `pytest.raises` instead of unittest-style `assertRaisesRegex`
  --> src/mdtest_snippet.py:18:14
   |
18 |         with self.assertRaisesRegex(ValueError, "test"):
   |              ^^^^^^^^^^^^^^^^^^^^^^
help: Replace `assertRaisesRegex` with `pytest.raises`
   |
1  | import unittest
2  + import pytest
3  |
--------------------------------------------------------------------------------
18 |         # snapshot: pytest-unittest-raises-assertion
   -         with self.assertRaisesRegex(ValueError, "test"):
19 +         with pytest.raises(ValueError, match="test"):
20 |             raise ValueError("test")
   |
note: This is an unsafe fix and may change runtime behavior


error[PT027]: Use `pytest.raises` instead of unittest-style `assertRaisesRegex`
  --> src/mdtest_snippet.py:22:14
   |
22 |         with self.assertRaisesRegex(ValueError, expected_regex="test"):
   |              ^^^^^^^^^^^^^^^^^^^^^^
help: Replace `assertRaisesRegex` with `pytest.raises`
   |
1  | import unittest
2  + import pytest
3  |
--------------------------------------------------------------------------------
22 |         # snapshot: pytest-unittest-raises-assertion
   -         with self.assertRaisesRegex(ValueError, expected_regex="test"):
23 +         with pytest.raises(ValueError, match="test"):
24 |             raise ValueError("test")
   |
note: This is an unsafe fix and may change runtime behavior


error[PT027]: Use `pytest.raises` instead of unittest-style `assertRaisesRegex`
  --> src/mdtest_snippet.py:26:14
   |
26 |         with self.assertRaisesRegex(
   |              ^^^^^^^^^^^^^^^^^^^^^^
help: Replace `assertRaisesRegex` with `pytest.raises`
   |
1  | import unittest
2  + import pytest
3  |
--------------------------------------------------------------------------------
26 |         # snapshot: pytest-unittest-raises-assertion
   -         with self.assertRaisesRegex(
   -             expected_exception=ValueError, expected_regex="test"
   -         ):
27 +         with pytest.raises(ValueError, match="test"):
28 |             raise ValueError("test")
   |
note: This is an unsafe fix and may change runtime behavior


error[PT027]: Use `pytest.raises` instead of unittest-style `assertRaisesRegex`
  --> src/mdtest_snippet.py:32:14
   |
32 |         with self.assertRaisesRegex(
   |              ^^^^^^^^^^^^^^^^^^^^^^
help: Replace `assertRaisesRegex` with `pytest.raises`
   |
1  | import unittest
2  + import pytest
3  |
--------------------------------------------------------------------------------
32 |         # snapshot: pytest-unittest-raises-assertion
   -         with self.assertRaisesRegex(
   -             expected_regex="test", expected_exception=ValueError
   -         ):
33 +         with pytest.raises(ValueError, match="test"):
34 |             raise ValueError("test")
   |
note: This is an unsafe fix and may change runtime behavior


error[PT027]: Use `pytest.raises` instead of unittest-style `assertRaisesRegexp`
  --> src/mdtest_snippet.py:38:14
   |
38 |         with self.assertRaisesRegexp(ValueError, "test"):
   |              ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `assertRaisesRegexp` with `pytest.raises`
   |
1  | import unittest
2  + import pytest
3  |
--------------------------------------------------------------------------------
38 |         # snapshot: pytest-unittest-raises-assertion
   -         with self.assertRaisesRegexp(ValueError, "test"):
39 +         with pytest.raises(ValueError, match="test"):
40 |             raise ValueError("test")
   |
note: This is an unsafe fix and may change runtime behavior


error[PT027]: Use `pytest.raises` instead of unittest-style `assertRaises`
  --> src/mdtest_snippet.py:43:14
   |
43 |         with self.assertRaises(ValueError, msg="msg"):
   |              ^^^^^^^^^^^^^^^^^
help: Replace `assertRaises` with `pytest.raises`


error[PT027]: Use `pytest.raises` instead of unittest-style `assertRaises`
  --> src/mdtest_snippet.py:47:14
   |
47 |         with self.assertRaises(
   |              ^^^^^^^^^^^^^^^^^
help: Replace `assertRaises` with `pytest.raises`


error[PT027]: Use `pytest.raises` instead of unittest-style `assertRaises`
  --> src/mdtest_snippet.py:55:13
   |
55 | /             self
56 | |             # comment
57 | |             .assertRaises(ValueError)
   | |_________________________^
help: Replace `assertRaises` with `pytest.raises`
```

## Existing pytest imports and exception information

An existing `pytest` import is reused. When an `assertRaises` context manager binds the exception
information, the fix also rewrites `.exception` references to `.value`; unrelated attributes are
left alone. An existing `pytest.raises` call is accepted.

```py
import unittest
import pytest


class Test(unittest.TestCase):
    def test_pytest_raises(self):
        with pytest.raises(ValueError):
            raise ValueError

    def test_errors(self):
        # snapshot: pytest-unittest-raises-assertion
        with self.assertRaises(ValueError):
            raise ValueError

    def test_rewrite_references(self):
        # snapshot: pytest-unittest-raises-assertion
        with self.assertRaises(ValueError) as e:
            raise ValueError

        print(e.foo)
        print(e.exception)
```

```snapshot
error[PT027]: Use `pytest.raises` instead of unittest-style `assertRaises`
  --> src/mdtest_snippet.py:12:14
   |
12 |         with self.assertRaises(ValueError):
   |              ^^^^^^^^^^^^^^^^^
help: Replace `assertRaises` with `pytest.raises`
   |
11 |         # snapshot: pytest-unittest-raises-assertion
   -         with self.assertRaises(ValueError):
12 +         with pytest.raises(ValueError):
13 |             raise ValueError
   |
note: This is an unsafe fix and may change runtime behavior


error[PT027]: Use `pytest.raises` instead of unittest-style `assertRaises`
  --> src/mdtest_snippet.py:17:14
   |
17 |         with self.assertRaises(ValueError) as e:
   |              ^^^^^^^^^^^^^^^^^
help: Replace `assertRaises` with `pytest.raises`
   |
16 |         # snapshot: pytest-unittest-raises-assertion
   -         with self.assertRaises(ValueError) as e:
17 +         with pytest.raises(ValueError) as e:
18 |             raise ValueError
19 |
20 |         print(e.foo)
   -         print(e.exception)
21 +         print(e.value)
   |
note: This is an unsafe fix and may change runtime behavior
```
