# `assert-string-literal` (`PLW0129`)

```toml
target-version = "py315"
lint.select = ["PLW0129"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Assertions on string literals

Asserting a non-empty literal always succeeds; an actual comparison is accepted.

```py
def test_division():
    a = 9 / 3
    # snapshot: assert-string-literal
    assert "No ZeroDivisionError were raised"  # [assert-on-string-literal]


def test_division():
    a = 9 / 3
    assert a == 3
```

```snapshot
error[PLW0129]: Asserting on a non-empty string literal will always pass
 --> src/mdtest_snippet.py:4:12
  |
4 |     assert "No ZeroDivisionError were raised"  # [assert-on-string-literal]
  |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Literal assertions are also diagnosed in a `try` body and handler.

```py
try:
    # error: 12 [assert-string-literal] "Asserting on a non-empty string literal will always pass"
    assert "bad"  # [assert-on-string-literal]
except:
    # error: 12 [assert-string-literal] "Asserting on a non-empty string literal will always pass"
    assert "bad again"  # [assert-on-string-literal]
```

An f-string with fixed text is non-empty; an interpolation-only f-string may be empty.

```py
a = 12
# snapshot: assert-string-literal
assert f"hello {a}"  # [assert-on-string-literal]
# snapshot: assert-string-literal
assert f"{a}"  # [assert-on-string-literal]
```

```snapshot
error[PLW0129]: Asserting on a non-empty string literal will always pass
  --> src/mdtest_snippet.py:18:8
   |
18 | assert f"hello {a}"  # [assert-on-string-literal]
   |        ^^^^^^^^^^^^


error[PLW0129]: Asserting on a string literal may have unintended results
  --> src/mdtest_snippet.py:20:8
   |
20 | assert f"{a}"  # [assert-on-string-literal]
   |        ^^^^^^
```

Empty strings and f-strings always fail, while non-empty bytes always succeed.

```py
# snapshot: assert-string-literal
assert f""  # [assert-on-string-literal]
# snapshot: assert-string-literal
assert ""  # [assert-on-string-literal]
# snapshot: assert-string-literal
assert b"hello"  # [assert-on-string-literal]
```

```snapshot
error[PLW0129]: Asserting on an empty string literal will never pass
  --> src/mdtest_snippet.py:22:8
   |
22 | assert f""  # [assert-on-string-literal]
   |        ^^^


error[PLW0129]: Asserting on an empty string literal will never pass
  --> src/mdtest_snippet.py:24:8
   |
24 | assert ""  # [assert-on-string-literal]
   |        ^^


error[PLW0129]: Asserting on a non-empty string literal will always pass
  --> src/mdtest_snippet.py:26:8
   |
26 | assert b"hello"  # [assert-on-string-literal]
   |        ^^^^^^^^
```

An assertion message does not change the truth of the test expression; a non-string test is accepted.

```py
# error: 8 [assert-string-literal] "Asserting on an empty string literal will never pass"
assert "", b"hi"  # [assert-on-string-literal]
# error: 8 [assert-string-literal] "Asserting on a non-empty string literal will always pass"
assert "WhyNotHere?", "HereIsOk"  # [assert-on-string-literal]
assert 12, "ok here"
```

Template strings are not diagnosed by this rule, including an empty template.

```py
assert t""
assert t"hey"
assert t"{a}"
```
