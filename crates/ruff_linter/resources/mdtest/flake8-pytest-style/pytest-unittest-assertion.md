# `pytest-unittest-assertion` (`PT009`)

```toml
target-version = "py315"
lint.select = ["PT009"]
```

## Unittest assertion methods

Ruff prefers ordinary `assert` statements to unittest assertion methods. It offers unsafe rewrites for supported positional and keyword forms, including an optional message. Starred arguments, unexpected or missing arguments, calls embedded in expressions, and returned calls are reported without a fix.

Boolean and comparison assertions become the corresponding Python expressions.

Membership, identity, and instance checks use the matching operator or `isinstance` call.

Regex assertions and legacy unittest method names are recognized as well.

```py
import unittest


class Test(unittest.TestCase):
    def test_xxx(self):
        assert 1 == 1  # OK no parameters

    def test_assert_true(self):
        expr = 1
        msg = "Must be True"
        # snapshot: pytest-unittest-assertion
        self.assertTrue(expr)  # Error
        # snapshot: pytest-unittest-assertion
        self.assertTrue(expr=expr)  # Error
        # snapshot: pytest-unittest-assertion
        self.assertTrue(expr, msg)  # Error
        # snapshot: pytest-unittest-assertion
        self.assertTrue(expr=expr, msg=msg)  # Error
        # snapshot: pytest-unittest-assertion
        self.assertTrue(msg=msg, expr=expr)  # Error
        # snapshot: pytest-unittest-assertion
        self.assertTrue(*(expr, msg))  # Error, unfixable
        # snapshot: pytest-unittest-assertion
        self.assertTrue(**{"expr": expr, "msg": msg})  # Error, unfixable
        # snapshot: pytest-unittest-assertion
        self.assertTrue(msg=msg, expr=expr, unexpected_arg=False)  # Error, unfixable
        # snapshot: pytest-unittest-assertion
        self.assertTrue(msg=msg)  # Error, unfixable
        (
            # snapshot: pytest-unittest-assertion
            self.assertIsNotNone(value)  # Error, unfixable
            if expect_condition
            # snapshot: pytest-unittest-assertion
            else self.assertIsNone(value)  # Error, unfixable
        )
        # snapshot: pytest-unittest-assertion
        return self.assertEqual(True, False)  # Error, unfixable

    def test_assert_false(self):
        # snapshot: pytest-unittest-assertion
        self.assertFalse(True)  # Error

    def test_assert_equal(self):
        # snapshot: pytest-unittest-assertion
        self.assertEqual(1, 2)  # Error

    def test_assert_not_equal(self):
        # snapshot: pytest-unittest-assertion
        self.assertNotEqual(1, 1)  # Error

    def test_assert_greater(self):
        # snapshot: pytest-unittest-assertion
        self.assertGreater(1, 2)  # Error

    def test_assert_greater_equal(self):
        # snapshot: pytest-unittest-assertion
        self.assertGreaterEqual(1, 2)  # Error

    def test_assert_less(self):
        # snapshot: pytest-unittest-assertion
        self.assertLess(2, 1)  # Error

    def test_assert_less_equal(self):
        # snapshot: pytest-unittest-assertion
        self.assertLessEqual(1, 2)  # Error

    def test_assert_in(self):
        # snapshot: pytest-unittest-assertion
        self.assertIn(1, [2, 3])  # Error

    def test_assert_not_in(self):
        # snapshot: pytest-unittest-assertion
        self.assertNotIn(2, [2, 3])  # Error

    def test_assert_is_none(self):
        # snapshot: pytest-unittest-assertion
        self.assertIsNone(0)  # Error

    def test_assert_is_not_none(self):
        # snapshot: pytest-unittest-assertion
        self.assertIsNotNone(0)  # Error

    def test_assert_is(self):
        # snapshot: pytest-unittest-assertion
        self.assertIs([], [])  # Error

    def test_assert_is_not(self):
        # snapshot: pytest-unittest-assertion
        self.assertIsNot(1, 1)  # Error

    def test_assert_is_instance(self):
        # snapshot: pytest-unittest-assertion
        self.assertIsInstance(1, str)  # Error

    def test_assert_is_not_instance(self):
        # snapshot: pytest-unittest-assertion
        self.assertNotIsInstance(1, int)  # Error

    def test_assert_regex(self):
        # snapshot: pytest-unittest-assertion
        self.assertRegex("abc", r"def")  # Error

    def test_assert_not_regex(self):
        # snapshot: pytest-unittest-assertion
        self.assertNotRegex("abc", r"abc")  # Error

    def test_assert_regexp_matches(self):
        # snapshot: pytest-unittest-assertion
        self.assertRegexpMatches("abc", r"def")  # Error

    def test_assert_not_regexp_matches(self):
        # snapshot: pytest-unittest-assertion
        self.assertNotRegex("abc", r"abc")  # Error

    def test_fail_if(self):
        # snapshot: pytest-unittest-assertion
        self.failIf("abc")  # Error

    def test_fail_unless(self):
        # snapshot: pytest-unittest-assertion
        self.failUnless("abc")  # Error

    def test_fail_unless_equal(self):
        # snapshot: pytest-unittest-assertion
        self.failUnlessEqual(1, 2)  # Error

    def test_fail_if_equal(self):
        # snapshot: pytest-unittest-assertion
        self.failIfEqual(1, 2)  # Error
```

```snapshot
error[PT009]: Use a regular `assert` instead of unittest-style `assertTrue`
  --> src/mdtest_snippet.py:12:9
   |
12 |         self.assertTrue(expr)  # Error
   |         ^^^^^^^^^^^^^^^
help: Replace `assertTrue(...)` with `assert ...`
   |
11 |         # snapshot: pytest-unittest-assertion
   -         self.assertTrue(expr)  # Error
12 +         assert expr  # Error
13 |         # snapshot: pytest-unittest-assertion
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertTrue`
  --> src/mdtest_snippet.py:14:9
   |
14 |         self.assertTrue(expr=expr)  # Error
   |         ^^^^^^^^^^^^^^^
help: Replace `assertTrue(...)` with `assert ...`
   |
13 |         # snapshot: pytest-unittest-assertion
   -         self.assertTrue(expr=expr)  # Error
14 +         assert expr  # Error
15 |         # snapshot: pytest-unittest-assertion
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertTrue`
  --> src/mdtest_snippet.py:16:9
   |
16 |         self.assertTrue(expr, msg)  # Error
   |         ^^^^^^^^^^^^^^^
help: Replace `assertTrue(...)` with `assert ...`
   |
15 |         # snapshot: pytest-unittest-assertion
   -         self.assertTrue(expr, msg)  # Error
16 +         assert expr, msg  # Error
17 |         # snapshot: pytest-unittest-assertion
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertTrue`
  --> src/mdtest_snippet.py:18:9
   |
18 |         self.assertTrue(expr=expr, msg=msg)  # Error
   |         ^^^^^^^^^^^^^^^
help: Replace `assertTrue(...)` with `assert ...`
   |
17 |         # snapshot: pytest-unittest-assertion
   -         self.assertTrue(expr=expr, msg=msg)  # Error
18 +         assert expr, msg  # Error
19 |         # snapshot: pytest-unittest-assertion
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertTrue`
  --> src/mdtest_snippet.py:20:9
   |
20 |         self.assertTrue(msg=msg, expr=expr)  # Error
   |         ^^^^^^^^^^^^^^^
help: Replace `assertTrue(...)` with `assert ...`
   |
19 |         # snapshot: pytest-unittest-assertion
   -         self.assertTrue(msg=msg, expr=expr)  # Error
20 +         assert expr, msg  # Error
21 |         # snapshot: pytest-unittest-assertion
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertTrue`
  --> src/mdtest_snippet.py:22:9
   |
22 |         self.assertTrue(*(expr, msg))  # Error, unfixable
   |         ^^^^^^^^^^^^^^^
help: Replace `assertTrue(...)` with `assert ...`


error[PT009]: Use a regular `assert` instead of unittest-style `assertTrue`
  --> src/mdtest_snippet.py:24:9
   |
24 |         self.assertTrue(**{"expr": expr, "msg": msg})  # Error, unfixable
   |         ^^^^^^^^^^^^^^^
help: Replace `assertTrue(...)` with `assert ...`


error[PT009]: Use a regular `assert` instead of unittest-style `assertTrue`
  --> src/mdtest_snippet.py:26:9
   |
26 |         self.assertTrue(msg=msg, expr=expr, unexpected_arg=False)  # Error, unfixable
   |         ^^^^^^^^^^^^^^^
help: Replace `assertTrue(...)` with `assert ...`


error[PT009]: Use a regular `assert` instead of unittest-style `assertTrue`
  --> src/mdtest_snippet.py:28:9
   |
28 |         self.assertTrue(msg=msg)  # Error, unfixable
   |         ^^^^^^^^^^^^^^^
help: Replace `assertTrue(...)` with `assert ...`


error[PT009]: Use a regular `assert` instead of unittest-style `assertIsNotNone`
  --> src/mdtest_snippet.py:31:13
   |
31 |             self.assertIsNotNone(value)  # Error, unfixable
   |             ^^^^^^^^^^^^^^^^^^^^
help: Replace `assertIsNotNone(...)` with `assert ...`


error[PT009]: Use a regular `assert` instead of unittest-style `assertIsNone`
  --> src/mdtest_snippet.py:34:18
   |
34 |             else self.assertIsNone(value)  # Error, unfixable
   |                  ^^^^^^^^^^^^^^^^^
help: Replace `assertIsNone(...)` with `assert ...`


error[PT009]: Use a regular `assert` instead of unittest-style `assertEqual`
  --> src/mdtest_snippet.py:37:16
   |
37 |         return self.assertEqual(True, False)  # Error, unfixable
   |                ^^^^^^^^^^^^^^^^
help: Replace `assertEqual(...)` with `assert ...`


error[PT009]: Use a regular `assert` instead of unittest-style `assertFalse`
  --> src/mdtest_snippet.py:41:9
   |
41 |         self.assertFalse(True)  # Error
   |         ^^^^^^^^^^^^^^^^
help: Replace `assertFalse(...)` with `assert ...`
   |
40 |         # snapshot: pytest-unittest-assertion
   -         self.assertFalse(True)  # Error
41 +         assert not True  # Error
42 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertEqual`
  --> src/mdtest_snippet.py:45:9
   |
45 |         self.assertEqual(1, 2)  # Error
   |         ^^^^^^^^^^^^^^^^
help: Replace `assertEqual(...)` with `assert ...`
   |
44 |         # snapshot: pytest-unittest-assertion
   -         self.assertEqual(1, 2)  # Error
45 +         assert 1 == 2  # Error
46 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertNotEqual`
  --> src/mdtest_snippet.py:49:9
   |
49 |         self.assertNotEqual(1, 1)  # Error
   |         ^^^^^^^^^^^^^^^^^^^
help: Replace `assertNotEqual(...)` with `assert ...`
   |
48 |         # snapshot: pytest-unittest-assertion
   -         self.assertNotEqual(1, 1)  # Error
49 +         assert 1 != 1  # Error
50 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertGreater`
  --> src/mdtest_snippet.py:53:9
   |
53 |         self.assertGreater(1, 2)  # Error
   |         ^^^^^^^^^^^^^^^^^^
help: Replace `assertGreater(...)` with `assert ...`
   |
52 |         # snapshot: pytest-unittest-assertion
   -         self.assertGreater(1, 2)  # Error
53 +         assert 1 > 2  # Error
54 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertGreaterEqual`
  --> src/mdtest_snippet.py:57:9
   |
57 |         self.assertGreaterEqual(1, 2)  # Error
   |         ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `assertGreaterEqual(...)` with `assert ...`
   |
56 |         # snapshot: pytest-unittest-assertion
   -         self.assertGreaterEqual(1, 2)  # Error
57 +         assert 1 >= 2  # Error
58 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertLess`
  --> src/mdtest_snippet.py:61:9
   |
61 |         self.assertLess(2, 1)  # Error
   |         ^^^^^^^^^^^^^^^
help: Replace `assertLess(...)` with `assert ...`
   |
60 |         # snapshot: pytest-unittest-assertion
   -         self.assertLess(2, 1)  # Error
61 +         assert 2 < 1  # Error
62 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertLessEqual`
  --> src/mdtest_snippet.py:65:9
   |
65 |         self.assertLessEqual(1, 2)  # Error
   |         ^^^^^^^^^^^^^^^^^^^^
help: Replace `assertLessEqual(...)` with `assert ...`
   |
64 |         # snapshot: pytest-unittest-assertion
   -         self.assertLessEqual(1, 2)  # Error
65 +         assert 1 <= 2  # Error
66 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertIn`
  --> src/mdtest_snippet.py:69:9
   |
69 |         self.assertIn(1, [2, 3])  # Error
   |         ^^^^^^^^^^^^^
help: Replace `assertIn(...)` with `assert ...`
   |
68 |         # snapshot: pytest-unittest-assertion
   -         self.assertIn(1, [2, 3])  # Error
69 +         assert 1 in [2, 3]  # Error
70 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertNotIn`
  --> src/mdtest_snippet.py:73:9
   |
73 |         self.assertNotIn(2, [2, 3])  # Error
   |         ^^^^^^^^^^^^^^^^
help: Replace `assertNotIn(...)` with `assert ...`
   |
72 |         # snapshot: pytest-unittest-assertion
   -         self.assertNotIn(2, [2, 3])  # Error
73 +         assert 2 not in [2, 3]  # Error
74 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertIsNone`
  --> src/mdtest_snippet.py:77:9
   |
77 |         self.assertIsNone(0)  # Error
   |         ^^^^^^^^^^^^^^^^^
help: Replace `assertIsNone(...)` with `assert ...`
   |
76 |         # snapshot: pytest-unittest-assertion
   -         self.assertIsNone(0)  # Error
77 +         assert 0 is None  # Error
78 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertIsNotNone`
  --> src/mdtest_snippet.py:81:9
   |
81 |         self.assertIsNotNone(0)  # Error
   |         ^^^^^^^^^^^^^^^^^^^^
help: Replace `assertIsNotNone(...)` with `assert ...`
   |
80 |         # snapshot: pytest-unittest-assertion
   -         self.assertIsNotNone(0)  # Error
81 +         assert 0 is not None  # Error
82 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertIs`
  --> src/mdtest_snippet.py:85:9
   |
85 |         self.assertIs([], [])  # Error
   |         ^^^^^^^^^^^^^
help: Replace `assertIs(...)` with `assert ...`
   |
84 |         # snapshot: pytest-unittest-assertion
   -         self.assertIs([], [])  # Error
85 +         assert [] is []  # Error
86 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertIsNot`
  --> src/mdtest_snippet.py:89:9
   |
89 |         self.assertIsNot(1, 1)  # Error
   |         ^^^^^^^^^^^^^^^^
help: Replace `assertIsNot(...)` with `assert ...`
   |
88 |         # snapshot: pytest-unittest-assertion
   -         self.assertIsNot(1, 1)  # Error
89 +         assert 1 is not 1  # Error
90 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertIsInstance`
  --> src/mdtest_snippet.py:93:9
   |
93 |         self.assertIsInstance(1, str)  # Error
   |         ^^^^^^^^^^^^^^^^^^^^^
help: Replace `assertIsInstance(...)` with `assert ...`
   |
92 |         # snapshot: pytest-unittest-assertion
   -         self.assertIsInstance(1, str)  # Error
93 +         assert isinstance(1, str)  # Error
94 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertNotIsInstance`
  --> src/mdtest_snippet.py:97:9
   |
97 |         self.assertNotIsInstance(1, int)  # Error
   |         ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `assertNotIsInstance(...)` with `assert ...`
   |
96 |         # snapshot: pytest-unittest-assertion
   -         self.assertNotIsInstance(1, int)  # Error
97 +         assert not isinstance(1, int)  # Error
98 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertRegex`
   --> src/mdtest_snippet.py:101:9
    |
101 |         self.assertRegex("abc", r"def")  # Error
    |         ^^^^^^^^^^^^^^^^
help: Replace `assertRegex(...)` with `assert ...`
    |
1   | import unittest
2   + import re
3   |
--------------------------------------------------------------------------------
101 |         # snapshot: pytest-unittest-assertion
    -         self.assertRegex("abc", r"def")  # Error
102 +         assert re.search(r"def", "abc")  # Error
103 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertNotRegex`
   --> src/mdtest_snippet.py:105:9
    |
105 |         self.assertNotRegex("abc", r"abc")  # Error
    |         ^^^^^^^^^^^^^^^^^^^
help: Replace `assertNotRegex(...)` with `assert ...`
    |
1   | import unittest
2   + import re
3   |
--------------------------------------------------------------------------------
105 |         # snapshot: pytest-unittest-assertion
    -         self.assertNotRegex("abc", r"abc")  # Error
106 +         assert not re.search(r"abc", "abc")  # Error
107 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertRegexpMatches`
   --> src/mdtest_snippet.py:109:9
    |
109 |         self.assertRegexpMatches("abc", r"def")  # Error
    |         ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `assertRegexpMatches(...)` with `assert ...`
    |
1   | import unittest
2   + import re
3   |
--------------------------------------------------------------------------------
109 |         # snapshot: pytest-unittest-assertion
    -         self.assertRegexpMatches("abc", r"def")  # Error
110 +         assert re.search(r"def", "abc")  # Error
111 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertNotRegex`
   --> src/mdtest_snippet.py:113:9
    |
113 |         self.assertNotRegex("abc", r"abc")  # Error
    |         ^^^^^^^^^^^^^^^^^^^
help: Replace `assertNotRegex(...)` with `assert ...`
    |
1   | import unittest
2   + import re
3   |
--------------------------------------------------------------------------------
113 |         # snapshot: pytest-unittest-assertion
    -         self.assertNotRegex("abc", r"abc")  # Error
114 +         assert not re.search(r"abc", "abc")  # Error
115 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `failIf`
   --> src/mdtest_snippet.py:117:9
    |
117 |         self.failIf("abc")  # Error
    |         ^^^^^^^^^^^
help: Replace `failIf(...)` with `assert ...`
    |
116 |         # snapshot: pytest-unittest-assertion
    -         self.failIf("abc")  # Error
117 +         assert not "abc"  # Error
118 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `failUnless`
   --> src/mdtest_snippet.py:121:9
    |
121 |         self.failUnless("abc")  # Error
    |         ^^^^^^^^^^^^^^^
help: Replace `failUnless(...)` with `assert ...`
    |
120 |         # snapshot: pytest-unittest-assertion
    -         self.failUnless("abc")  # Error
121 +         assert "abc"  # Error
122 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `failUnlessEqual`
   --> src/mdtest_snippet.py:125:9
    |
125 |         self.failUnlessEqual(1, 2)  # Error
    |         ^^^^^^^^^^^^^^^^^^^^
help: Replace `failUnlessEqual(...)` with `assert ...`
    |
124 |         # snapshot: pytest-unittest-assertion
    -         self.failUnlessEqual(1, 2)  # Error
125 +         assert 1 == 2  # Error
126 |
    |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `failIfEqual`
   --> src/mdtest_snippet.py:129:9
    |
129 |         self.failIfEqual(1, 2)  # Error
    |         ^^^^^^^^^^^^^^^^
help: Replace `failIfEqual(...)` with `assert ...`
    |
128 |         # snapshot: pytest-unittest-assertion
    -         self.failIfEqual(1, 2)  # Error
129 +         assert 1 != 2  # Error
130 | # snapshot: pytest-unittest-assertion
    |
note: This is an unsafe fix and may change runtime behavior
```

A parenthesized multiline expression receives an unsafe fix ([#7455](https://github.com/astral-sh/ruff/issues/7455)).

<!-- fmt:off -->

```py
# snapshot: pytest-unittest-assertion
(self.assertTrue(
    "piAx_piAy_beta[r][x][y] = {17}".format(
        self.model.piAx_piAy_beta[r][x][y])))
```

```snapshot
error[PT009]: Use a regular `assert` instead of unittest-style `assertTrue`
   --> src/mdtest_snippet.py:131:2
    |
131 | (self.assertTrue(
    |  ^^^^^^^^^^^^^^^
help: Replace `assertTrue(...)` with `assert ...`
    |
130 | # snapshot: pytest-unittest-assertion
    - (self.assertTrue(
    -     "piAx_piAy_beta[r][x][y] = {17}".format(
    -         self.model.piAx_piAy_beta[r][x][y])))
131 + assert "piAx_piAy_beta[r][x][y] = {17}".format(self.model.piAx_piAy_beta[r][x][y])
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Regex assertions import their dependency

Regex assertions add `import re` to the fix when the name is available. If the
name is bound incompatibly, Ruff reports the diagnostic without offering a fix.

```py
class RegexAssertions:
    def missing_import(self):
        # snapshot: pytest-unittest-assertion
        self.assertRegex("abc", "a")

    def conflicting_name(self, re):
        # snapshot: pytest-unittest-assertion
        self.assertNotRegex("abc", "z")
```

```snapshot
error[PT009]: Use a regular `assert` instead of unittest-style `assertRegex`
 --> src/mdtest_snippet.py:4:9
  |
4 |         self.assertRegex("abc", "a")
  |         ^^^^^^^^^^^^^^^^
help: Replace `assertRegex(...)` with `assert ...`
  |
1 + import re
2 | class RegexAssertions:
3 |     def missing_import(self):
4 |         # snapshot: pytest-unittest-assertion
  -         self.assertRegex("abc", "a")
5 +         assert re.search("a", "abc")
6 |
  |
note: This is an unsafe fix and may change runtime behavior


error[PT009]: Use a regular `assert` instead of unittest-style `assertNotRegex`
 --> src/mdtest_snippet.py:8:9
  |
8 |         self.assertNotRegex("abc", "z")
  |         ^^^^^^^^^^^^^^^^^^^
help: Replace `assertNotRegex(...)` with `assert ...`
```

## Regex assertions reuse an existing module import

```py
import re

class ExistingRegexImport:
    def check(self):
        # snapshot: pytest-unittest-assertion
        self.assertRegex("abc", "a")
```

```snapshot
error[PT009]: Use a regular `assert` instead of unittest-style `assertRegex`
 --> src/mdtest_snippet.py:6:9
  |
6 |         self.assertRegex("abc", "a")
  |         ^^^^^^^^^^^^^^^^
help: Replace `assertRegex(...)` with `assert ...`
```

```py
from re import search as find

class FunctionRegexImport:
    def check(self):
        # snapshot: pytest-unittest-assertion
        self.assertRegex("abc", "a")
```

```snapshot
error[PT009]: Use a regular `assert` instead of unittest-style `assertRegex`
  --> src/mdtest_snippet.py:12:9
   |
12 |         self.assertRegex("abc", "a")
   |         ^^^^^^^^^^^^^^^^
help: Replace `assertRegex(...)` with `assert ...`
   |
11 |         # snapshot: pytest-unittest-assertion
   -         self.assertRegex("abc", "a")
12 +         assert find("a", "abc")
   |
note: This is an unsafe fix and may change runtime behavior
```
