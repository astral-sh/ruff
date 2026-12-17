# `pytest-parametrize-names-wrong-type` (`PT006`)

```toml
[lint]
select = ["PT006"]
```

## Avoid fixes for unknown `argvalues`

The following is a regression test for [#24715]. It's unsafe to replace `("param",)` with just
`"param"` because the elements of the list may be tuples themselves. We still emit a diagnostic, but
the fix should be suppressed.

```py
import pytest

variable = (2,)


# snapshot: pytest-parametrize-names-wrong-type
@pytest.mark.parametrize(("param",), [(1,), variable])
def test_single_element_tuple_and_variable_mix(param): ...
```

```snapshot
error[PT006]: Wrong type passed to first argument of `pytest.mark.parametrize`; expected `str`
 --> src/mdtest_snippet.py:7:26
  |
7 | @pytest.mark.parametrize(("param",), [(1,), variable])
  |                          ^^^^^^^^^^
help: Use a string for the first argument
```

## Names and values selected together

When both rules are enabled, the names fix flattens the single-element rows. Each values fix
rewrites one row as a tuple.

```toml
target-version = "py315"
lint.select = ["PT006", "PT007"]
```

```py
import pytest


# snapshot: pytest-parametrize-names-wrong-type
# snapshot: pytest-parametrize-values-wrong-type
# snapshot: pytest-parametrize-values-wrong-type
@pytest.mark.parametrize(("param",), [[1], [2]])
def test_PT006_and_PT007_do_not_conflict(param): ...
```

```snapshot
error[PT006]: Wrong type passed to first argument of `pytest.mark.parametrize`; expected `str`
 --> src/mdtest_snippet.py:7:26
  |
7 | @pytest.mark.parametrize(("param",), [[1], [2]])
  |                          ^^^^^^^^^^
help: Use a string for the first argument
  |
6 | # snapshot: pytest-parametrize-values-wrong-type
  - @pytest.mark.parametrize(("param",), [[1], [2]])
7 + @pytest.mark.parametrize("param", [1, 2])
8 | def test_PT006_and_PT007_do_not_conflict(param): ...
  |


error[PT007]: Wrong values type in `pytest.mark.parametrize` expected `list` of `tuple`
 --> src/mdtest_snippet.py:7:39
  |
7 | @pytest.mark.parametrize(("param",), [[1], [2]])
  |                                       ^^^
help: Use `list` of `tuple` for parameter values
  |
6 | # snapshot: pytest-parametrize-values-wrong-type
  - @pytest.mark.parametrize(("param",), [[1], [2]])
7 + @pytest.mark.parametrize(("param",), [(1,), [2]])
8 | def test_PT006_and_PT007_do_not_conflict(param): ...
  |
note: This is an unsafe fix and may change runtime behavior


error[PT007]: Wrong values type in `pytest.mark.parametrize` expected `list` of `tuple`
 --> src/mdtest_snippet.py:7:44
  |
7 | @pytest.mark.parametrize(("param",), [[1], [2]])
  |                                            ^^^
help: Use `list` of `tuple` for parameter values
  |
6 | # snapshot: pytest-parametrize-values-wrong-type
  - @pytest.mark.parametrize(("param",), [[1], [2]])
7 + @pytest.mark.parametrize(("param",), [[1], (2,)])
8 | def test_PT006_and_PT007_do_not_conflict(param): ...
  |
note: This is an unsafe fix and may change runtime behavior
```

[#24715]: https://github.com/astral-sh/ruff/issues/24715
