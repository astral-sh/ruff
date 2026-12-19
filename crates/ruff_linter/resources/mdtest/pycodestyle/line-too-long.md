# `line-too-long` (`E501`)

```toml
target-version = "py315"
lint.select = ["E501"]
```

## Wide Unicode characters

The limit is measured in display columns. The ASCII line fits within 88 columns, while the equally
long string containing wide Unicode characters occupies 95 columns and is reported.

```py
_ = "---------------------------------------------------------------------------AAAAAAA"
# snapshot: line-too-long
_ = "---------------------------------------------------------------------------亜亜亜亜亜亜亜"
```

```snapshot
error[E501]: Line too long (95 > 88)
 --> src/mdtest_snippet.py:3:85
  |
3 | _ = "---------------------------------------------------------------------------亜亜亜亜亜亜亜"
  |                                                                                         ^^^^^^^
```

## A pragma on a multiline string

A `noqa: E501` pragma on the closing delimiter suppresses the long lines in this multiline string.

```py
_ = """Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.

    https://github.com/PyCQA/pycodestyle/pull/258/files#diff-841c622497a8033d10152bfdfb15b20b92437ecdea21a260944ea86b77b51533

Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.
"""  # noqa: E501
```

## URLs and license identifiers

A long URL at the end of a comment or string line is accepted, including Markdown links and URLs in
docstrings.

```py
# OK
# A very long URL: https://loooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooong.url.com

# OK
# https://loooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooong.url.com

# OK
_ = """
Source: https://github.com/PyCQA/pycodestyle/pull/258/files#diff-841c622497a8033d10152bfdfb15b20b92437ecdea21a260944ea86b77b51533
"""

# OK
_ = """
[this-is-ok](https://github.com/PyCQA/pycodestyle/pull/258/files#diff-841c622497a8033d10152bfdfb15b20b92437ecdea21a260944ea86b77b51533)
[this is ok](https://github.com/PyCQA/pycodestyle/pull/258/files#diff-841c622497a8033d10152bfdfb15b20b92437ecdea21a260944ea86b77b51533)
"""


# OK
class Foo:
    """
    @see https://looooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooong.url.com

    :param dynamodb_scan_kwargs: kwargs pass to <https://boto3.amazonaws.com/v1/documentation/api/latest/reference/services/dynamodb.html#DynamoDB.Table.scan>
    """
```

SPDX copyright and license identifier comments are accepted even when they exceed the limit.

```py
# OK
# SPDX-FileCopyrightText: Copyright 2012-2015 Charlie Marsh <very-long-email-address@fake.com>
# SPDX-License-Identifier: a very long license identifier that exceeds the line length limit

```

## Trailing type-checker pragmas

A trailing type-checker pragma does not count toward the limit. The significant prefix may occupy
88 columns; a prefix of 89 columns is still reported, regardless of spacing before the pragma.

<!-- fmt:off -->

```py
# OK (88 characters)
"shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaa"  # type: ignore

# OK (88 characters)
"shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaa"# type: ignore

# OK (88 characters)
"shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaa"    # type: ignore

# Error (89 characters)
# snapshot: line-too-long
"shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaaa"  # type: ignore

```

```snapshot
error[E501]: Line too long (89 > 88)
  --> src/mdtest_snippet.py:12:89
   |
12 | "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaaa"  # type: ignore
   |                                                                                         ^
```

<!-- fmt:on -->

The same cutoff applies to a `pyrefly: ignore` pragma.

<!-- fmt:off -->

```py
# OK (88 characters)
"shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaa"  # pyrefly: ignore[missing-attribute]

# Error (89 characters)
# error: 89 [line-too-long] "Line too long (89 > 88)"
"shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaaa"  # pyrefly: ignore[missing-attribute]

```

<!-- fmt:on -->

The same cutoff applies to a `mypy: ignore` pragma.

<!-- fmt:off -->

```py
# OK (88 characters)
"shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaa"  # mypy: ignore[operator]

# Error (89 characters)
# error: 89 [line-too-long] "Line too long (89 > 88)"
"shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaaa"  # mypy: ignore[operator]

```

<!-- fmt:on -->

## Pragmas following ordinary comments

A `noqa` or `type: ignore` pragma can follow another comment. Only the pragma is excluded: an
89-column prefix including the ordinary comment is reported. A doubled hash before `noqa` is also
recognized.

<!-- fmt:off -->

```py
# OK - trailing noqa after another comment (88 characters before noqa pragma)
"shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaa"  # comment  # noqa: F401

# Error - trailing noqa after another comment (89 characters before noqa pragma)
# error: 89 [line-too-long] "Line too long (89 > 88)"
"shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaaa"  # comment  # noqa: F401

# OK - double hash before noqa (80 characters before noqa pragma)
"shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaa"  ## noqa: F401

# OK - trailing type: ignore after another comment (88 characters before pragma)
"shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaa"  # comment  # type: ignore

# Error - trailing type: ignore after another comment (89 characters before pragma)
# error: 89 [line-too-long] "Line too long (89 > 88)"
"shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:" + "shape:aaaa"  # comment  # type: ignore

```

<!-- fmt:on -->

## Long dictionary entries

A dictionary entry is measured as one physical line, including its indentation and trailing comma.

<!-- fmt:off -->

```py
multiple_strings_per_line = {
    # snapshot: line-too-long
    "Lorem ipsum dolor": "sit amet consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.",
}
```

```snapshot
error[E501]: Line too long (132 > 88)
 --> src/mdtest_snippet.py:3:89
  |
3 |     "Lorem ipsum dolor": "sit amet consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.",
  |                                                                                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

<!-- fmt:on -->
