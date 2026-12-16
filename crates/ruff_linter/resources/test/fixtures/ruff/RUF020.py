from typing import Never, NoReturn, Union


# Regression test for https://github.com/astral-sh/ruff/issues/23207
# Multi-line single-remaining-element Union should be wrapped in parentheses
from typing import Literal

x: Union[
    Never,
    Literal["LongLiteralNumberOne"]
    | Literal["LongLiteralNumberTwo"]
    | Literal["LongLiteralNumberThree"]
]