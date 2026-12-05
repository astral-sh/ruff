# `unintentional-type-annotation` (`B032`)

```toml
target-version = "py315"
lint.select = ["B032"]
```

## Annotations that resemble assignments

An annotation on a dictionary item or an object attribute can be an accidental substitution of `:`
for `=`. Literal, name, and call annotations are reported.

```py
dct = {"a": 1}

# snapshot: unintentional-type-annotation
dct["b"]: 2
# snapshot: unintentional-type-annotation
dct.b: 2

# snapshot: unintentional-type-annotation
dct["b"]: "test"
# snapshot: unintentional-type-annotation
dct.b: "test"

test = "test"
# snapshot: unintentional-type-annotation
dct["b"]: test
# snapshot: unintentional-type-annotation
dct["b"]: test.lower()
# snapshot: unintentional-type-annotation
dct.b: test
# snapshot: unintentional-type-annotation
dct.b: test.lower()
```

```snapshot
error[B032]: Possible unintentional type annotation (using `:`). Did you mean to assign (using `=`)?
 --> src/mdtest_snippet.py:4:1
  |
4 | dct["b"]: 2
  | ^^^^^^^^^^^


error[B032]: Possible unintentional type annotation (using `:`). Did you mean to assign (using `=`)?
 --> src/mdtest_snippet.py:6:1
  |
6 | dct.b: 2
  | ^^^^^^^^


error[B032]: Possible unintentional type annotation (using `:`). Did you mean to assign (using `=`)?
 --> src/mdtest_snippet.py:9:1
  |
9 | dct["b"]: "test"
  | ^^^^^^^^^^^^^^^^


error[B032]: Possible unintentional type annotation (using `:`). Did you mean to assign (using `=`)?
  --> src/mdtest_snippet.py:11:1
   |
11 | dct.b: "test"
   | ^^^^^^^^^^^^^


error[B032]: Possible unintentional type annotation (using `:`). Did you mean to assign (using `=`)?
  --> src/mdtest_snippet.py:15:1
   |
15 | dct["b"]: test
   | ^^^^^^^^^^^^^^


error[B032]: Possible unintentional type annotation (using `:`). Did you mean to assign (using `=`)?
  --> src/mdtest_snippet.py:17:1
   |
17 | dct["b"]: test.lower()
   | ^^^^^^^^^^^^^^^^^^^^^^


error[B032]: Possible unintentional type annotation (using `:`). Did you mean to assign (using `=`)?
  --> src/mdtest_snippet.py:19:1
   |
19 | dct.b: test
   | ^^^^^^^^^^^


error[B032]: Possible unintentional type annotation (using `:`). Did you mean to assign (using `=`)?
  --> src/mdtest_snippet.py:21:1
   |
21 | dct.b: test.lower()
   | ^^^^^^^^^^^^^^^^^^^
```

A typed dictionary declaration, ordinary item or attribute assignment, and a class’s `self`
attribute annotation are not reported.

```py
typed_dct: dict[str, int] = {"a": 1}
typed_dct["b"] = 2
typed_dct.b = 2


class TestClass:
    def test_self(self):
        self.test: int
```
