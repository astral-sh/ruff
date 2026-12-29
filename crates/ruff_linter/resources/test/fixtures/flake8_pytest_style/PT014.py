import pytest


a = 1
b = 2
c = 3


@pytest.mark.parametrize(
    "x",
    [
        a,
        b,
        (a),
        c,
        ((a)),
    ],
)
def test_error_parentheses_trailing_comma(x):
    ...
