# `slice-to-remove-prefix-or-suffix` (`FURB188`)

```toml
target-version = "py315"
lint.select = ["FURB188"]
```

## Suffix and prefix removal

A matching `endswith` check followed by a slice can use `removesuffix`. The same rewrite applies
to a conditional expression and to an amount computed with `len`.

```py
def remove_extension_via_slice(filename: str) -> str:
    # snapshot: slice-to-remove-prefix-or-suffix
    if filename.endswith(".txt"):
        filename = filename[:-4]

    return filename
```

```snapshot
error[FURB188]: Prefer `str.removesuffix()` over conditionally replacing with slice.
 --> src/mdtest_snippet.py:3:5
  |
3 | /     if filename.endswith(".txt"):
4 | |         filename = filename[:-4]
  | |________________________________^
help: Use removesuffix instead of assignment conditional upon endswith.
  |
2 |     # snapshot: slice-to-remove-prefix-or-suffix
  -     if filename.endswith(".txt"):
  -         filename = filename[:-4]
3 +     filename = filename.removesuffix(".txt")
4 |
  |
```

<!-- fmt:off -->

```py
def remove_extension_via_slice_len(filename: str, extension: str) -> str:
    # snapshot: slice-to-remove-prefix-or-suffix
    if filename.endswith(extension):
        filename = filename[:-len(extension)]

    return filename

```

<!-- fmt:on -->

```snapshot
error[FURB188]: Prefer `str.removesuffix()` over conditionally replacing with slice.
  --> src/mdtest_snippet.py:9:5
   |
 9 | /     if filename.endswith(extension):
10 | |         filename = filename[:-len(extension)]
   | |_____________________________________________^
help: Use removesuffix instead of assignment conditional upon endswith.
   |
8  |     # snapshot: slice-to-remove-prefix-or-suffix
   -     if filename.endswith(extension):
   -         filename = filename[:-len(extension)]
9  +     filename = filename.removesuffix(extension)
10 |
   |
```

```py
def remove_extension_via_ternary(filename: str) -> str:
    # snapshot: slice-to-remove-prefix-or-suffix
    return filename[:-4] if filename.endswith(".txt") else filename
```

```snapshot
error[FURB188]: Prefer `str.removesuffix()` over conditionally replacing with slice.
  --> src/mdtest_snippet.py:16:12
   |
16 |     return filename[:-4] if filename.endswith(".txt") else filename
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use removesuffix instead of ternary expression conditional upon endswith.
   |
15 |     # snapshot: slice-to-remove-prefix-or-suffix
   -     return filename[:-4] if filename.endswith(".txt") else filename
16 +     return filename.removesuffix(".txt")
17 | def remove_extension_via_ternary_with_len(filename: str, extension: str) -> str:
   |
```

```py
def remove_extension_via_ternary_with_len(filename: str, extension: str) -> str:
    # snapshot: slice-to-remove-prefix-or-suffix
    return filename[: -len(extension)] if filename.endswith(extension) else filename
```

```snapshot
error[FURB188]: Prefer `str.removesuffix()` over conditionally replacing with slice.
  --> src/mdtest_snippet.py:19:12
   |
19 |     return filename[: -len(extension)] if filename.endswith(extension) else filename
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use removesuffix instead of ternary expression conditional upon endswith.
   |
18 |     # snapshot: slice-to-remove-prefix-or-suffix
   -     return filename[: -len(extension)] if filename.endswith(extension) else filename
19 +     return filename.removesuffix(extension)
20 | def remove_prefix(filename: str) -> str:
   |
```

The corresponding `startswith` patterns use `removeprefix`.

```py
def remove_prefix(filename: str) -> str:
    # snapshot: slice-to-remove-prefix-or-suffix
    return filename[4:] if filename.startswith("abc-") else filename
```

```snapshot
error[FURB188]: Prefer `str.removeprefix()` over conditionally replacing with slice.
  --> src/mdtest_snippet.py:22:12
   |
22 |     return filename[4:] if filename.startswith("abc-") else filename
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use removeprefix instead of ternary expression conditional upon startswith.
   |
21 |     # snapshot: slice-to-remove-prefix-or-suffix
   -     return filename[4:] if filename.startswith("abc-") else filename
22 +     return filename.removeprefix("abc-")
23 | def remove_prefix_via_len(filename: str, prefix: str) -> str:
   |
```

<!-- fmt:off -->

```py
def remove_prefix_via_len(filename: str, prefix: str) -> str:
    # snapshot: slice-to-remove-prefix-or-suffix
    return filename[len(prefix):] if filename.startswith(prefix) else filename
```

<!-- fmt:on -->

```snapshot
error[FURB188]: Prefer `str.removeprefix()` over conditionally replacing with slice.
  --> src/mdtest_snippet.py:25:12
   |
25 |     return filename[len(prefix):] if filename.startswith(prefix) else filename
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use removeprefix instead of ternary expression conditional upon startswith.
   |
24 |     # snapshot: slice-to-remove-prefix-or-suffix
   -     return filename[len(prefix):] if filename.startswith(prefix) else filename
25 +     return filename.removeprefix(prefix)
   |
```

## Patterns that remain unchanged

A mismatched slice length or receiver, a different assignment target, extra statements, `elif`, or
`else` prevents the rewrite.

```py
def remove_extension_with_mismatched_len(filename: str) -> str:
    if filename.endswith(".txt"):
        filename = filename[:3]

    return filename


def remove_extension_assign_to_different_var(filename: str) -> str:
    if filename.endswith(".txt"):
        other_var = filename[:-4]

    return filename


def remove_extension_with_multiple_stmts(filename: str) -> str:
    if filename.endswith(".txt"):
        print("do some work")

        filename = filename[:-4]

    if filename.endswith(".txt"):
        filename = filename[:-4]

        print("do some work")

    return filename


def remove_extension_from_unrelated_var(filename: str) -> str:
    xyz = "abc.txt"

    if filename.endswith(".txt"):
        filename = xyz[:-4]

    return filename
```

```py
def remove_extension_in_elif(filename: str) -> str:
    if filename:
        pass

    elif filename.endswith(".txt"):
        filename = filename[:-4]

    return filename


def remove_extension_in_multiple_elif(filename: str) -> str:
    if filename:
        pass

    elif filename:
        pass

    elif filename.endswith(".txt"):
        filename = filename[:-4]

    return filename


def remove_extension_in_if_with_else(filename: str) -> str:
    if filename.endswith(".txt"):
        filename = filename[:-4]

    else:
        pass

    return filename
```

```py
def remove_extension_ternary_name_mismatch(filename: str):
    xyz = ""

    _ = xyz[:-4] if filename.endswith(".txt") else filename
    _ = filename[:-4] if xyz.endswith(".txt") else filename
    _ = filename[:-4] if filename.endswith(".txt") else xyz


def remove_extension_slice_amount_mismatch(filename: str) -> None:
    extension = ".txt"

    _ = filename[:-1] if filename.endswith(".txt") else filename
    _ = filename[:-1] if filename.endswith(extension) else filename
    _ = filename[: -len("")] if filename.endswith(extension) else filename


def remove_prefix_size_mismatch(filename: str) -> str:
    return filename[3:] if filename.startswith("abc-") else filename


def remove_prefix_name_mismatch(filename: str) -> None:
    xyz = ""

    _ = xyz[4:] if filename.startswith("abc-") else filename
    _ = filename[4:] if xyz.startswith("abc-") else filename
    _ = filename[4:] if filename.startswith("abc-") else xyz
```

## Equivalent receivers and slice steps

Qualified receivers, concatenated string literals, and a directly imported alias for builtin `len`
are recognized.

```py
def remove_suffix_multiple_attribute_expr() -> None:
    import foo.bar

    SUFFIX = "suffix"

    # snapshot: slice-to-remove-prefix-or-suffix
    x = foo.bar.baz[: -len(SUFFIX)] if foo.bar.baz.endswith(SUFFIX) else foo.bar.baz
```

```snapshot
error[FURB188]: Prefer `str.removesuffix()` over conditionally replacing with slice.
 --> src/mdtest_snippet.py:7:9
  |
7 |     x = foo.bar.baz[: -len(SUFFIX)] if foo.bar.baz.endswith(SUFFIX) else foo.bar.baz
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use removesuffix instead of ternary expression conditional upon endswith.
  |
6 |     # snapshot: slice-to-remove-prefix-or-suffix
  -     x = foo.bar.baz[: -len(SUFFIX)] if foo.bar.baz.endswith(SUFFIX) else foo.bar.baz
7 +     x = foo.bar.baz.removesuffix(SUFFIX)
8 | def remove_prefix_comparable_literal_expr() -> None:
  |
```

<!-- fmt:off -->

```py
def remove_prefix_comparable_literal_expr() -> None:
    # snapshot: slice-to-remove-prefix-or-suffix
    return ("abc" "def")[3:] if ("abc" "def").startswith("abc") else "abc" "def"

```

<!-- fmt:on -->

```snapshot
error[FURB188]: Prefer `str.removeprefix()` over conditionally replacing with slice.
  --> src/mdtest_snippet.py:10:12
   |
10 |     return ("abc" "def")[3:] if ("abc" "def").startswith("abc") else "abc" "def"
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Use removeprefix instead of ternary expression conditional upon startswith.
   |
9  |     # snapshot: slice-to-remove-prefix-or-suffix
   -     return ("abc" "def")[3:] if ("abc" "def").startswith("abc") else "abc" "def"
10 +     return "abc" "def".removeprefix("abc")
11 |
   |
```

```py
def shadow_builtins(filename: str, extension: str) -> None:
    from builtins import len as builtins_len

    return (
        # snapshot: slice-to-remove-prefix-or-suffix
        filename[: -builtins_len(extension)]
        if filename.endswith(extension)
        else filename
    )
```

```snapshot
error[FURB188]: Prefer `str.removesuffix()` over conditionally replacing with slice.
  --> src/mdtest_snippet.py:17:9
   |
17 | /         filename[: -builtins_len(extension)]
18 | |         if filename.endswith(extension)
19 | |         else filename
   | |_____________________^
help: Use removesuffix instead of ternary expression conditional upon endswith.
   |
16 |         # snapshot: slice-to-remove-prefix-or-suffix
   -         filename[: -builtins_len(extension)]
   -         if filename.endswith(extension)
   -         else filename
17 +         filename.removesuffix(extension)
18 |     )
   |
```

A slice step of `1`, `True`, or `None` also removes the prefix; another step does not.

```py
def okay_steps():
    text = "!x!y!z"
    # snapshot: slice-to-remove-prefix-or-suffix
    if text.startswith("!"):
        text = text[1::1]

    # error: [slice-to-remove-prefix-or-suffix] "Prefer `str.removeprefix()` over conditionally replacing with slice."
    if text.startswith("!"):
        text = text[1::True]

    # error: [slice-to-remove-prefix-or-suffix] "Prefer `str.removeprefix()` over conditionally replacing with slice."
    if text.startswith("!"):
        text = text[1::None]
    print(text)
```

```snapshot
error[FURB188]: Prefer `str.removeprefix()` over conditionally replacing with slice.
  --> src/mdtest_snippet.py:24:5
   |
24 | /     if text.startswith("!"):
25 | |         text = text[1::1]
   | |_________________________^
help: Use removeprefix instead of assignment conditional upon startswith.
   |
23 |     # snapshot: slice-to-remove-prefix-or-suffix
   -     if text.startswith("!"):
   -         text = text[1::1]
24 +     text = text.removeprefix("!")
25 |
   |
```

```py
def ignore_step():
    text = "!x!y!z"
    if text.startswith("!"):
        text = text[1::2]
    print(text)
```

## Unicode character lengths

The slice length is measured in characters. Slicing two characters after a one-character Unicode
prefix is not equivalent.

```py
def handle_unicode():
    text = "řetězec"
    if text.startswith("ř"):
        text = text[2:]
```

## Length expressions and comments

Whitespace around a negated `len` call does not prevent suffix removal. See [the length-expression
regression](https://github.com/astral-sh/ruff/issues/16231).

```py
def func():
    a = "sjdfaskldjfakljklfoo"
    # snapshot: slice-to-remove-prefix-or-suffix
    if a.endswith("foo"):
        a = a[: -len("foo")]
    print(a)
```

```snapshot
error[FURB188]: Prefer `str.removesuffix()` over conditionally replacing with slice.
 --> src/mdtest_snippet.py:4:5
  |
4 | /     if a.endswith("foo"):
5 | |         a = a[: -len("foo")]
  | |____________________________^
help: Use removesuffix instead of assignment conditional upon endswith.
  |
3 |     # snapshot: slice-to-remove-prefix-or-suffix
  -     if a.endswith("foo"):
  -         a = a[: -len("foo")]
4 +     a = a.removesuffix("foo")
5 |     print(a)
  |
```

A multiline conditional expression is also rewritten, but deleting its comments makes the fix
unsafe.

```py
def example(filename: str, text: str):
    filename = (
        # snapshot: slice-to-remove-prefix-or-suffix
        filename[:-4]  # text
        if filename.endswith(".txt")  # text
        else filename
    )
```

```snapshot
error[FURB188]: Prefer `str.removesuffix()` over conditionally replacing with slice.
  --> src/mdtest_snippet.py:10:9
   |
10 | /         filename[:-4]  # text
11 | |         if filename.endswith(".txt")  # text
12 | |         else filename
   | |_____________________^
help: Use removesuffix instead of ternary expression conditional upon endswith.
   |
9  |         # snapshot: slice-to-remove-prefix-or-suffix
   -         filename[:-4]  # text
   -         if filename.endswith(".txt")  # text
   -         else filename
10 +         filename.removesuffix(".txt")
11 |     )
   |
note: This is an unsafe fix and may change runtime behavior
```

## Unicode prefix length

A prefix containing a non-ASCII code point is removed using its character length, rather than the UTF-8 byte length.

```py
def handle_unicode():
    # should be linted
    # with fix `text = text.removeprefix("ř")`
    text = "řetězec"
    # snapshot: slice-to-remove-prefix-or-suffix
    if text.startswith("ř"):
        text = text[1:]
```

```snapshot
error[FURB188]: Prefer `str.removeprefix()` over conditionally replacing with slice.
 --> src/mdtest_snippet.py:6:5
  |
6 | /     if text.startswith("ř"):
7 | |         text = text[1:]
  | |_______________________^
help: Use removeprefix instead of assignment conditional upon startswith.
  |
5 |     # snapshot: slice-to-remove-prefix-or-suffix
  -     if text.startswith("ř"):
  -         text = text[1:]
6 +     text = text.removeprefix("ř")
  |
```

## Surrogate pairs and Unicode scalars

A surrogate pair occupies two code points, while the corresponding Unicode scalar occupies one. The slice must remove the entire prefix.

```py
def handle_surrogates():
    # should be linted
    text = "\ud800\udc00heythere"
    # snapshot: slice-to-remove-prefix-or-suffix
    if text.startswith("\ud800\udc00"):
        text = text[2:]
    text = "\U00010000heythere"
    # snapshot: slice-to-remove-prefix-or-suffix
    if text.startswith("\U00010000"):
        text = text[1:]

    # should not be linted
    text = "\ud800\udc00heythere"
    if text.startswith("\ud800\udc00"):
        text = text[1:]
```

```snapshot
error[FURB188]: Prefer `str.removeprefix()` over conditionally replacing with slice.
 --> src/mdtest_snippet.py:5:5
  |
5 | /     if text.startswith("\ud800\udc00"):
6 | |         text = text[2:]
  | |_______________________^
help: Use removeprefix instead of assignment conditional upon startswith.
  |
4 |     # snapshot: slice-to-remove-prefix-or-suffix
  -     if text.startswith("\ud800\udc00"):
  -         text = text[2:]
5 +     text = text.removeprefix("\ud800\udc00")
6 |     text = "\U00010000heythere"
  |

error[FURB188]: Prefer `str.removeprefix()` over conditionally replacing with slice.
  --> src/mdtest_snippet.py:9:5
   |
 9 | /     if text.startswith("\U00010000"):
10 | |         text = text[1:]
   | |_______________________^
help: Use removeprefix instead of assignment conditional upon startswith.
   |
8  |     # snapshot: slice-to-remove-prefix-or-suffix
   -     if text.startswith("\U00010000"):
   -         text = text[1:]
9  +     text = text.removeprefix("\U00010000")
10 |
   |
```

## Bytes literals

`bytes` and `bytearray` have `removeprefix` and `removesuffix` too, so a `bytes` literal affix is
checked the same way as a `str` literal. The slice length is the number of bytes in the literal.

```py
def bytes_prefix(data: bytes) -> bytes:
    # snapshot: slice-to-remove-prefix-or-suffix
    if data.startswith(b"ab"):
        data = data[2:]
    return data


def bytes_suffix(data: bytes) -> bytes:
    # error: [slice-to-remove-prefix-or-suffix]
    if data.endswith(b"ab"):
        data = data[:-2]
    return data


def bytes_ternary(data: bytes) -> bytes:
    # error: [slice-to-remove-prefix-or-suffix]
    prefix = data[2:] if data.startswith(b"ab") else data
    # error: [slice-to-remove-prefix-or-suffix]
    return data[:-2] if data.endswith(b"ab") else data


def bytes_len(data: bytes) -> bytes:
    # error: [slice-to-remove-prefix-or-suffix]
    if data.startswith(b"ab"):
        data = data[len(b"ab"):]
    # error: [slice-to-remove-prefix-or-suffix]
    if data.endswith(b"ab"):
        data = data[: -len(b"ab")]
    return data


def escaped_bytes(data: bytes) -> bytes:
    # error: [slice-to-remove-prefix-or-suffix]
    if data.startswith(b"\xff\x00"):
        data = data[2:]
    # error: [slice-to-remove-prefix-or-suffix]
    if data.endswith(rb"\n"):
        data = data[:-2]
    return data


def concatenated_bytes(data: bytes) -> bytes:
    # error: [slice-to-remove-prefix-or-suffix]
    prefix = data[2:] if data.startswith(b"a" b"b") else data
    # error: [slice-to-remove-prefix-or-suffix]
    return data[:-2] if data.endswith(b"a" b"b") else data


def bytearray_receiver(data: bytearray) -> bytearray:
    # error: [slice-to-remove-prefix-or-suffix]
    if data.startswith(b"ab"):
        data = data[2:]
    return data


def bytes_length_mismatch(data: bytes) -> bytes:
    if data.startswith(b"ab"):
        data = data[3:]
    if data.endswith(b"ab"):
        data = data[:-1]
    if data.startswith(b"\xff\x00"):
        data = data[4:]
    if data.endswith(rb"\n"):
        data = data[:-1]
    if data.startswith(b"a" b"b"):
        data = data[1:]
    return data
```

```snapshot
error[FURB188]: Prefer `str.removeprefix()` over conditionally replacing with slice.
 --> src/mdtest_snippet.py:3:5
  |
3 | /     if data.startswith(b"ab"):
4 | |         data = data[2:]
  | |_______________________^
help: Use removeprefix instead of assignment conditional upon startswith.
  |
2 |     # snapshot: slice-to-remove-prefix-or-suffix
  -     if data.startswith(b"ab"):
  -         data = data[2:]
3 +     data = data.removeprefix(b"ab")
4 |     return data
  |
```
