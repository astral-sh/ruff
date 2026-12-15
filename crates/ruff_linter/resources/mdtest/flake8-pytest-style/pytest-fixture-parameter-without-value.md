# `pytest-fixture-parameter-without-value` (`PT019`)

```toml
target-version = "py315"
lint.select = ["PT019"]
```

## Underscored fixture parameters

A test parameter beginning with an underscore is treated as a fixture that provides no value; use
`pytest.mark.usefixtures` instead. An ordinary parameter and an underscored parameter on a
non-test function are not reported.

```py
def test_xxx(fixture):  # Ok good param name
    pass


def xxx(_param):  # Ok not a test
    pass


# snapshot: pytest-fixture-parameter-without-value
def test_xxx(_fixture):  # Error arg
    pass


# snapshot: pytest-fixture-parameter-without-value
def test_xxx(*, _fixture):  # Error kwonly
    pass
```

```snapshot
error[PT019]: Fixture `_fixture` without value is injected as parameter, use `@pytest.mark.usefixtures` instead
  --> src/mdtest_snippet.py:10:14
   |
10 | def test_xxx(_fixture):  # Error arg
   |              ^^^^^^^^


error[PT019]: Fixture `_fixture` without value is injected as parameter, use `@pytest.mark.usefixtures` instead
  --> src/mdtest_snippet.py:15:17
   |
15 | def test_xxx(*, _fixture):  # Error kwonly
   |                 ^^^^^^^^
```

An underscored name explicitly declared by `parametrize` is a value-bearing parameter and is
exempt. Names not listed in the decorator are still reported; both comma-separated strings and
lists are recognized ([regression](https://github.com/astral-sh/ruff/issues/17599)).

```py
@pytest.mark.parametrize("_foo", [1, 2, 3])
def test_thingy(_foo):  # Ok defined in parametrize
    pass


@pytest.mark.parametrize(
    "_test_input,_expected",
    [("3+5", 8), ("2+4", 6), pytest.param("6*9", 42, marks=pytest.mark.xfail)],
)
def test_eval(_test_input, _expected):  # OK defined in parametrize
    pass


@pytest.mark.parametrize("_foo", [1, 2, 3])
# snapshot: pytest-fixture-parameter-without-value
def test_thingy2(_foo, _bar):  # Error _bar is not defined in parametrize
    pass


@pytest.mark.parametrize(["_foo", "_bar"], [1, 2, 3])
def test_thingy3(_foo, _bar):  # OK defined in parametrize
    pass


@pytest.mark.parametrize(("_foo"), [1, 2, 3])
# error: [pytest-fixture-parameter-without-value] "Fixture `_bar` without value is injected as parameter, use `@pytest.mark.usefixtures` instead"
def test_thingy4(_foo, _bar):  # Error _bar is not defined in parametrize
    pass


@pytest.mark.parametrize(["   _foo", "   _bar    "], [1, 2, 3])
def test_thingy5(_foo, _bar):  # OK defined in parametrize
    pass
```

```snapshot
error[PT019]: Fixture `_bar` without value is injected as parameter, use `@pytest.mark.usefixtures` instead
  --> src/mdtest_snippet.py:32:24
   |
32 | def test_thingy2(_foo, _bar):  # Error _bar is not defined in parametrize
   |                        ^^^^
```

Variable-valued parameter specifications are not resolved, so this case remains a known false
negative.

```py
x = "other"


@pytest.mark.parametrize(x, [1, 2, 3])
def test_thingy5(_foo, _bar):  # known false negative, we don't try to resolve variables
    pass
```
