# `commented-out-code` (`ERA001`)

```toml
target-version = "py315"
lint.select = ["ERA001"]
```

## Commented statements

Comments that contain Python statements are reported. The suggestion deletes the whole line, but
requires manual review because the comment may have been mistaken for code.

<!-- fmt:off -->

```py
# snapshot:
# from foo import junk
# snapshot:
#a = 3

```

<!-- fmt:on -->

```snapshot
error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:2:1
  |
2 | # from foo import junk
  | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove commented-out code
  |
1 | # snapshot:
  - # from foo import junk
2 | # snapshot:
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:4:1
  |
4 | #a = 3
  | ^^^^^^
help: Remove commented-out code
  |
3 | # snapshot:
  - #a = 3
4 |
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

<!-- fmt:off -->

```py
a = 4
# snapshot:
#foo(1, 2, 3)

```

<!-- fmt:on -->

```snapshot
error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:8:1
  |
8 | #foo(1, 2, 3)
  | ^^^^^^^^^^^^^
help: Remove commented-out code
  |
7 | # snapshot:
  - #foo(1, 2, 3)
8 |
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

Trailing comments on executable code and ordinary or nested comments are not reported.

<!-- fmt:off -->

```py
def foo(x, y, z):
    content = 1 # print('hello')
    print(x, y, z)

    # This is a real comment.
    # # This is a (nested) comment.
    # snapshot:
    #return True
    return False

```

<!-- fmt:on -->

```snapshot
error[ERA001]: Found commented-out code
  --> src/mdtest_snippet.py:17:5
   |
17 |     #return True
   |     ^^^^^^^^^^^^
help: Remove commented-out code
   |
16 |     # snapshot:
   -     #return True
17 |     return False
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

Rule-specific and blanket `noqa` comments suppress the diagnostic.

<!-- fmt:off -->

```py
#import os  # noqa: ERA001

```

<!-- fmt:on -->

<!-- fmt:off -->

```py
#import os  # noqa

```

<!-- fmt:on -->

## Indented comments and dictionary entries

The suggestion removes an indented line, including any trailing comment. Suppressed entries remain
untouched.

```py
class A:
    pass
    # snapshot:
    # b = c
```

```snapshot
error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:4:5
  |
4 |     # b = c
  |     ^^^^^^^
help: Remove commented-out code
  |
3 |     # snapshot:
  -     # b = c
4 | dictionary = {
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

```py
dictionary = {
    # "key1": 123,  # noqa: ERA001
    # snapshot:
    # "key2": 456,
    # snapshot:
    # "key3": 789,  # test
}
```

```snapshot
error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:8:5
  |
8 |     # "key2": 456,
  |     ^^^^^^^^^^^^^^
help: Remove commented-out code
  |
7 |     # snapshot:
  -     # "key2": 456,
8 |     # snapshot:
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[ERA001]: Found commented-out code
  --> src/mdtest_snippet.py:10:5
   |
10 |     # "key3": 789,  # test
   |     ^^^^^^^^^^^^^^^^^^^^^^
help: Remove commented-out code
   |
9  |     # snapshot:
   -     # "key3": 789,  # test
10 | }
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

## Tab-indented comments

A comment that is not Python code is accepted when it is indented with a literal tab.

<!-- markdownlint-disable MD010 -->

<!-- fmt:off -->

```py
# Regression test for https://github.com/astral-sh/ruff/issues/25116,
# note the leading tab character
def foo():
	# testing: Foo Bar Baz
	...
```

<!-- fmt:on -->

<!-- markdownlint-enable MD010 -->

## Commented compound statements

Patterns that resemble compound-statement headers or contain an inline body are reported too.

```py
# snapshot:
# case 1:
# snapshot:
# try:
# snapshot:
# try:  # with comment
# snapshot:
# try: print()
# snapshot:
# except:
# snapshot:
# except Foo:
# snapshot:
# except Exception as e: print(e)

```

```snapshot
error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:2:1
  |
2 | # case 1:
  | ^^^^^^^^^
help: Remove commented-out code
  |
1 | # snapshot:
  - # case 1:
2 | # snapshot:
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:4:1
  |
4 | # try:
  | ^^^^^^
help: Remove commented-out code
  |
3 | # snapshot:
  - # try:
4 | # snapshot:
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:6:1
  |
6 | # try:  # with comment
  | ^^^^^^^^^^^^^^^^^^^^^^
help: Remove commented-out code
  |
5 | # snapshot:
  - # try:  # with comment
6 | # snapshot:
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:8:1
  |
8 | # try: print()
  | ^^^^^^^^^^^^^^
help: Remove commented-out code
  |
7 | # snapshot:
  - # try: print()
8 | # snapshot:
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[ERA001]: Found commented-out code
  --> src/mdtest_snippet.py:10:1
   |
10 | # except:
   | ^^^^^^^^^
help: Remove commented-out code
   |
9  | # snapshot:
   - # except:
10 | # snapshot:
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[ERA001]: Found commented-out code
  --> src/mdtest_snippet.py:12:1
   |
12 | # except Foo:
   | ^^^^^^^^^^^^^
help: Remove commented-out code
   |
11 | # snapshot:
   - # except Foo:
12 | # snapshot:
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[ERA001]: Found commented-out code
  --> src/mdtest_snippet.py:14:1
   |
14 | # except Exception as e: print(e)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove commented-out code
   |
13 | # snapshot:
   - # except Exception as e: print(e)
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

## Script metadata without an opening marker

Without an opening PEP 723 script marker, metadata lines that resemble Python are still reported.

```py
# requires-python = ">=3.11"
# snapshot:
# dependencies = [
#   "requests<3",
#   "rich",
# snapshot:
# ]
# ///

```

```snapshot
error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:3:1
  |
3 | # dependencies = [
  | ^^^^^^^^^^^^^^^^^^
help: Remove commented-out code
  |
2 | # snapshot:
  - # dependencies = [
3 | #   "requests<3",
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:7:1
  |
7 | # ]
  | ^^^
help: Remove commented-out code
  |
6 | # snapshot:
  - # ]
7 | # ///
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

## Valid script metadata

A complete PEP 723 script block is ignored, including a block that contains more than one apparent
closing marker inside a multiline string.

```py
# /// script
# requires-python = ">=3.11"
# dependencies = [
#   "requests<3",
#   "rich",
# ]
# ///

```

Code-like comments after the closing metadata marker are checked normally.

<!-- fmt:off -->

```py
# snapshot:
#import os

```

<!-- fmt:on -->

```snapshot
error[ERA001]: Found commented-out code
  --> src/mdtest_snippet.py:10:1
   |
10 | #import os
   | ^^^^^^^^^^
help: Remove commented-out code
   |
9  | # snapshot:
   - #import os
10 |
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

```py
# /// script
# [tool.uv]
# extra-index-url = ["https://pypi.org/simple", """\
# https://example.com/
# ///
# """
# ]
# ///
print(1)
```

## Script metadata without a closing marker

An unclosed script block is not ignored, so its code-like comment lines are reported.

```py
# /// script
# requires-python = ">=3.11"
# snapshot:
# dependencies = [
#   "requests<3",
#   "rich",
# snapshot:
# ]

```

```snapshot
error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:4:1
  |
4 | # dependencies = [
  | ^^^^^^^^^^^^^^^^^^
help: Remove commented-out code
  |
3 | # snapshot:
  - # dependencies = [
4 | #   "requests<3",
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically


error[ERA001]: Found commented-out code
 --> src/mdtest_snippet.py:8:1
  |
8 | # ]
  | ^^^
help: Remove commented-out code
  |
7 | # snapshot:
  - # ]
8 |
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

A separate complete script block and ordinary comments can follow the unclosed block. The blank line
keeps the two script blocks separate.

```py
# /// script
# # https://github.com/astral-sh/ruff/issues/15321
# requires-python = ">=3.12"
# dependencies = [
#   "requests<3",
#   "rich",
# ]
# ///
#
# Foobar

```

## Tool directives

Type-checker and Ruff directives are treated as comments, not commented-out Python. These cover
regressions [#19713](https://github.com/astral-sh/ruff/issues/19713),
[#24186](https://github.com/astral-sh/ruff/issues/24186), and
[#25535](https://github.com/astral-sh/ruff/issues/25535).

```py
# ty: ignore
# ruff: ignore[ARG001]
# ruff: file-ignore[ARG001]

# mypy: ignore-errors
# pyright: ignore-errors
# pyrefly: ignore-errors
# ty: ignore[unresolved-import]
# pyrefly: ignore[unused-import]

print(1)
```
