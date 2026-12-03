# `deprecated-unittest-alias` (`UP005`)

```toml
target-version = "py315"
lint.select = ["UP005"]
```

## Deprecated assertion aliases

Deprecated `unittest.TestCase` method aliases are replaced with their supported names. The replacement preserves spacing before the call, and a supported method name is left alone.

```py
import unittest
```

<!-- fmt:off -->

```py
class Suite(unittest.TestCase):
    def test(self) -> None:
        # snapshot: deprecated-unittest-alias
        self.assertEquals (1, 2)
```

```snapshot
error[UP005]: `assertEquals` is deprecated, use `assertEqual`
 --> src/mdtest_snippet.py:5:9
  |
5 |         self.assertEquals (1, 2)
  |         ^^^^^^^^^^^^^^^^^
help: Replace `assertEqual` with `assertEquals`
  |
4 |         # snapshot: deprecated-unittest-alias
  -         self.assertEquals (1, 2)
5 +         self.assertEqual (1, 2)
6 | class Suite(unittest.TestCase):
  |
```

<!-- fmt:on -->

```py
class Suite(unittest.TestCase):
    def test(self) -> None:
        # snapshot: deprecated-unittest-alias
        self.assertEquals(1, 2)

        self.assertEqual(3, 4)
        # snapshot: deprecated-unittest-alias
        self.failUnlessAlmostEqual(1, 1.1)

        # snapshot: deprecated-unittest-alias
        self.assertNotRegexpMatches("a", "b")
```

```snapshot
error[UP005]: `assertEquals` is deprecated, use `assertEqual`
 --> src/mdtest_snippet.py:9:9
  |
9 |         self.assertEquals(1, 2)
  |         ^^^^^^^^^^^^^^^^^
help: Replace `assertEqual` with `assertEquals`
   |
8  |         # snapshot: deprecated-unittest-alias
   -         self.assertEquals(1, 2)
9  +         self.assertEqual(1, 2)
10 |
   |


error[UP005]: `failUnlessAlmostEqual` is deprecated, use `assertAlmostEqual`
  --> src/mdtest_snippet.py:13:9
   |
13 |         self.failUnlessAlmostEqual(1, 1.1)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `assertAlmostEqual` with `failUnlessAlmostEqual`
   |
12 |         # snapshot: deprecated-unittest-alias
   -         self.failUnlessAlmostEqual(1, 1.1)
13 +         self.assertAlmostEqual(1, 1.1)
14 |
   |


error[UP005]: `assertNotRegexpMatches` is deprecated, use `assertNotRegex`
  --> src/mdtest_snippet.py:16:9
   |
16 |         self.assertNotRegexpMatches("a", "b")
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace `assertNotRegex` with `assertNotRegexpMatches`
   |
15 |         # snapshot: deprecated-unittest-alias
   -         self.assertNotRegexpMatches("a", "b")
16 +         self.assertNotRegex("a", "b")
   |
```
