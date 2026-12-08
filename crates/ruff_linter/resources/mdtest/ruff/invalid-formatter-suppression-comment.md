# `invalid-formatter-suppression-comment` (`RUF028`)

```toml
target-version = "py315"
lint.select = ["RUF028"]
```

## Suppressions inside expressions and on their own line

`fmt: off` cannot appear inside an expression, and `fmt: skip` must be a trailing comment on a statement. The suggested removal is unsafe.

```py
def fmt_off_between_lists():
    test_list = [
        # snapshot: invalid-formatter-suppression-comment
        # fmt: off
        1,
        2,
        3,
    ]


# note: the second `fmt: skip`` should be OK
def fmt_skip_on_own_line():
    # snapshot: invalid-formatter-suppression-comment
    # fmt: skip
    pass  # fmt: skip
```

```snapshot
error[RUF028]: This suppression comment is invalid because it cannot be in an expression, pattern, argument list, or other non-statement
 --> src/mdtest_snippet.py:4:9
  |
4 |         # fmt: off
  |         ^^^^^^^^^^
help: Remove this comment
  |
3 |         # snapshot: invalid-formatter-suppression-comment
  -         # fmt: off
4 |         1,
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF028]: This suppression comment is invalid because it cannot be on its own line
  --> src/mdtest_snippet.py:14:5
   |
14 |     # fmt: skip
   |     ^^^^^^^^^^^
help: Remove this comment
   |
13 |     # snapshot: invalid-formatter-suppression-comment
   -     # fmt: skip
14 |     pass  # fmt: skip
   |
note: This is an unsafe fix and may change runtime behavior
```

## Decorators and alternate bodies

Ruff reports suppression comments after decorators and immediately before an `else` body. A trailing suppression on the decorated declaration remains accepted.

```py
@fmt_skip_on_own_line
# snapshot: invalid-formatter-suppression-comment
# fmt: off
@fmt_off_between_lists
def fmt_off_between_decorators():
    pass


@fmt_off_between_decorators
# error: [invalid-formatter-suppression-comment]
# fmt: off
class FmtOffBetweenClassDecorators: ...


def fmt_off_in_else():
    x = [1, 2, 3]
    for val in x:
        print(x)
    # snapshot: invalid-formatter-suppression-comment
    # fmt: off
    else:
        print("done")
    while False:
        print("while")
        # fmt: off
    # error: [invalid-formatter-suppression-comment]
    # fmt: off
    else:
        print("done")
    if len(x) > 3:
        print("huh?")
    # fmt: on
    # error: [invalid-formatter-suppression-comment]
    # fmt: off
    else:
        print("expected")


class Test:
    @classmethod
    # error: [invalid-formatter-suppression-comment]
    # fmt: off
    def cls_method_a(
        # error: [invalid-formatter-suppression-comment]
        # fmt: off
        cls,
    ) -> None:  # noqa: test # fmt: skip
        pass
```

```snapshot
error[RUF028]: This suppression comment is invalid because it cannot be after a decorator
 --> src/mdtest_snippet.py:3:1
  |
3 | # fmt: off
  | ^^^^^^^^^^
help: Remove this comment
  |
2 | # snapshot: invalid-formatter-suppression-comment
  - # fmt: off
3 | @fmt_off_between_lists
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF028]: This suppression comment is invalid because it cannot be directly above an alternate body
  --> src/mdtest_snippet.py:20:5
   |
20 |     # fmt: off
   |     ^^^^^^^^^^
help: Remove this comment
   |
19 |     # snapshot: invalid-formatter-suppression-comment
   -     # fmt: off
20 |     else:
   |
note: This is an unsafe fix and may change runtime behavior
```

## Trailing `fmt: on`

`fmt: on` must stand on its own line.

```py
def fmt_on_trailing():
    # fmt: off
    # snapshot: invalid-formatter-suppression-comment
    val = 5 # fmt: on
    # error: [invalid-formatter-suppression-comment]
    pass # fmt: on
```

```snapshot
error[RUF028]: This suppression comment is invalid because it cannot be at the end of a line
 --> src/mdtest_snippet.py:4:13
  |
4 |     val = 5 # fmt: on
  |             ^^^^^^^^^
help: Remove this comment
  |
3 |     # snapshot: invalid-formatter-suppression-comment
  -     val = 5 # fmt: on
4 +     val = 5
5 |     # error: [invalid-formatter-suppression-comment]
  |
note: This is an unsafe fix and may change runtime behavior
```

## Accepted case and decorator suppressions

Trailing `fmt: skip` comments are accepted on patterns, alternate bodies, and decorated functions.

```py
def match_case_and_elif():
    string = "hello"
    match string:
        case ("C"
            | "CX"
            | "R"
            | "RX"
            | "S"
            | "SP"
            | "WAP"
            | "XX"
            | "Y"
            | "YY"
            | "YZ"
            | "Z"
            | "ZZ"
        ):  # fmt: skip
            pass
        case _:  # fmt: skip
            if string != "Hello":
                pass
            elif string == "Hello":  # fmt: skip
                pass


# Regression test for decorators
import pytest


@pytest.mark.parametrize(
    "test_input,expected",
     [
          ("3+5",  8 ),
          ("17+2", 19),
     ],
)  # fmt: skip
def test_eval(test_input, expected):
    assert eval(test_input) == expected
```
