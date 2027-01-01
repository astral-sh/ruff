# `cast-with-unquoted-type` (`TC006`)

```toml
target-version = "py315"
lint.select = ["TC006"]
```

## Type arguments to `cast`

Ruff quotes an unquoted type argument to `typing.cast`. Nested types are quoted as one expression; already quoted arguments are accepted.

```py
def f():
    from typing import cast

    # snapshot: cast-with-unquoted-type
    cast(int, 3.0)  # TC006


def f():
    from typing import cast

    # snapshot: cast-with-unquoted-type
    cast(list[tuple[bool | float | int | str]], 3.0)  # TC006


def f():
    from typing import Union, cast

    # snapshot: cast-with-unquoted-type
    cast(list[tuple[Union[bool, float, int, str]]], 3.0)  # TC006


def f():
    from typing import cast

    cast("list[tuple[bool | float | int | str]]", 3.0)  # OK


def f():
    from typing import Union, cast

    cast("list[tuple[Union[bool, float, int, str]]]", 3.0)  # OK
```

```snapshot
error[TC006]: Add quotes to type expression in `typing.cast()`
 --> src/mdtest_snippet.py:5:10
  |
5 |     cast(int, 3.0)  # TC006
  |          ^^^
help: Add quotes
  |
4 |     # snapshot: cast-with-unquoted-type
  -     cast(int, 3.0)  # TC006
5 +     cast("int", 3.0)  # TC006
6 |
  |

error[TC006]: Add quotes to type expression in `typing.cast()`
  --> src/mdtest_snippet.py:12:10
   |
12 |     cast(list[tuple[bool | float | int | str]], 3.0)  # TC006
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add quotes
   |
11 |     # snapshot: cast-with-unquoted-type
   -     cast(list[tuple[bool | float | int | str]], 3.0)  # TC006
12 +     cast("list[tuple[bool | float | int | str]]", 3.0)  # TC006
13 |
   |

error[TC006]: Add quotes to type expression in `typing.cast()`
  --> src/mdtest_snippet.py:19:10
   |
19 |     cast(list[tuple[Union[bool, float, int, str]]], 3.0)  # TC006
   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add quotes
   |
18 |     # snapshot: cast-with-unquoted-type
   -     cast(list[tuple[Union[bool, float, int, str]]], 3.0)  # TC006
19 +     cast("list[tuple[Union[bool, float, int, str]]]", 3.0)  # TC006
20 |
   |
```

## Aliased and qualified calls

Aliases and qualified forms of `typing.cast` receive the same fix.

<!-- fmt:off -->

```py
def f():
    from typing import cast as typecast

    # snapshot: cast-with-unquoted-type
    typecast(int, 3.0)  # TC006


def f():
    import typing

    # snapshot: cast-with-unquoted-type
    typing.cast(int, 3.0)  # TC006


def f():
    import typing as t

    # snapshot: cast-with-unquoted-type
    t.cast(t.Literal["3.0", '3'], 3.0)  # TC006
```

<!-- fmt:on -->

```snapshot
error[TC006]: Add quotes to type expression in `typing.cast()`
 --> src/mdtest_snippet.py:5:14
  |
5 |     typecast(int, 3.0)  # TC006
  |              ^^^
help: Add quotes
  |
4 |     # snapshot: cast-with-unquoted-type
  -     typecast(int, 3.0)  # TC006
5 +     typecast("int", 3.0)  # TC006
6 |
  |

error[TC006]: Add quotes to type expression in `typing.cast()`
  --> src/mdtest_snippet.py:12:17
   |
12 |     typing.cast(int, 3.0)  # TC006
   |                 ^^^
help: Add quotes
   |
11 |     # snapshot: cast-with-unquoted-type
   -     typing.cast(int, 3.0)  # TC006
12 +     typing.cast("int", 3.0)  # TC006
13 |
   |

error[TC006]: Add quotes to type expression in `typing.cast()`
  --> src/mdtest_snippet.py:19:12
   |
19 |     t.cast(t.Literal["3.0", '3'], 3.0)  # TC006
   |            ^^^^^^^^^^^^^^^^^^^^^
help: Add quotes
   |
18 |     # snapshot: cast-with-unquoted-type
   -     t.cast(t.Literal["3.0", '3'], 3.0)  # TC006
19 +     t.cast("t.Literal['3.0', '3']", 3.0)  # TC006
   |
```

## Other type expressions

Ruff also quotes unusual type expressions, including a call missing its value argument ([#14554](https://github.com/astral-sh/ruff/issues/14554)), and nested literal types.

<!-- fmt:off -->

```py
def f():
    # Regression test for #14554
    import typing
    # snapshot: cast-with-unquoted-type
    typing.cast(M-())


def f():
    # Simple case with Literal that should lead to nested quotes
    from typing import cast, Literal

    # snapshot: cast-with-unquoted-type
    cast(Literal["A"], 'A')
```

<!-- fmt:on -->

```snapshot
error[TC006]: Add quotes to type expression in `typing.cast()`
 --> src/mdtest_snippet.py:5:17
  |
5 |     typing.cast(M-())
  |                 ^^^^
help: Add quotes
  |
4 |     # snapshot: cast-with-unquoted-type
  -     typing.cast(M-())
5 +     typing.cast("M - ()")
6 |
  |

error[TC006]: Add quotes to type expression in `typing.cast()`
  --> src/mdtest_snippet.py:13:10
   |
13 |     cast(Literal["A"], 'A')
   |          ^^^^^^^^^^^^
help: Add quotes
   |
12 |     # snapshot: cast-with-unquoted-type
   -     cast(Literal["A"], 'A')
13 +     cast("Literal['A']", 'A')
   |
```

## Multiline and keyword arguments

A multiline argument and either keyword order can also be quoted.

<!-- fmt:off -->

```py
def f():
    from typing import cast

    cast("int", 3.0)  # OK


def f():
    from typing import cast

    cast(
        # snapshot: cast-with-unquoted-type
        int  # TC006
        , 6.0
    )


def f():
    # Keyword arguments
    from typing import cast

    # snapshot: cast-with-unquoted-type
    cast(typ=int, val=3.0)  # TC006
    # snapshot: cast-with-unquoted-type
    cast(val=3.0, typ=int)  # TC006
```

<!-- fmt:on -->

```snapshot
error[TC006]: Add quotes to type expression in `typing.cast()`
  --> src/mdtest_snippet.py:12:9
   |
12 |         int  # TC006
   |         ^^^
help: Add quotes
   |
11 |         # snapshot: cast-with-unquoted-type
   -         int  # TC006
12 +         "int"  # TC006
13 |         , 6.0
   |

error[TC006]: Add quotes to type expression in `typing.cast()`
  --> src/mdtest_snippet.py:22:14
   |
22 |     cast(typ=int, val=3.0)  # TC006
   |              ^^^
help: Add quotes
   |
21 |     # snapshot: cast-with-unquoted-type
   -     cast(typ=int, val=3.0)  # TC006
22 +     cast(typ="int", val=3.0)  # TC006
23 |     # snapshot: cast-with-unquoted-type
   |

error[TC006]: Add quotes to type expression in `typing.cast()`
  --> src/mdtest_snippet.py:24:23
   |
24 |     cast(val=3.0, typ=int)  # TC006
   |                       ^^^
help: Add quotes
   |
23 |     # snapshot: cast-with-unquoted-type
   -     cast(val=3.0, typ=int)  # TC006
24 +     cast(val=3.0, typ="int")  # TC006
   |
```

## Comments inside the type expression

Quoting a multiline type expression removes an embedded comment, so the fix is unsafe.

<!-- fmt:off -->

```py
def f():
    from typing import cast

    cast(
        # snapshot: cast-with-unquoted-type
        int  # TC006 (unsafe, because it will get rid of this comment)
        | None,
        3.0
    )
```

```snapshot
error[TC006]: Add quotes to type expression in `typing.cast()`
 --> src/mdtest_snippet.py:6:9
  |
6 | /         int  # TC006 (unsafe, because it will get rid of this comment)
7 | |         | None,
  | |______________^
help: Add quotes
  |
5 |         # snapshot: cast-with-unquoted-type
  -         int  # TC006 (unsafe, because it will get rid of this comment)
  -         | None,
6 +         "int | None",
7 |         3.0
  |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Nested escaped forward references

Quoting a nested type expression handles escaped quotes inside its forward references.

<!-- fmt:off -->

```py
def f():
    from typing import cast, Annotated, Literal

    # snapshot: cast-with-unquoted-type
    cast(list[Annotated["list['Literal[\"A\"]']", "Foo"]], ['A'])
```

```snapshot
error[TC006]: Add quotes to type expression in `typing.cast()`
 --> src/mdtest_snippet.py:5:10
  |
5 |     cast(list[Annotated["list['Literal[\"A\"]']", "Foo"]], ['A'])
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Add quotes
  |
4 |     # snapshot: cast-with-unquoted-type
  -     cast(list[Annotated["list['Literal[\"A\"]']", "Foo"]], ['A'])
5 +     cast("list[Annotated[list[Literal['A']], 'Foo']]", ['A'])
  |
```

<!-- fmt:on -->

## Escape sequences in the quoted type

Quoting a type that contains an escape sequence leaves a backslash in the forward reference, which
tools like ty can't analyze. The fix is display-only in that case.

```py
def f():
    from typing import cast, Literal

    # snapshot: cast-with-unquoted-type
    cast(Literal["'"], "'")  # TC006


def f():
    from typing import cast, Literal

    # snapshot: cast-with-unquoted-type
    cast(Literal["\n"], "\n")  # TC006


def f():
    from typing import cast, Literal

    # snapshot: cast-with-unquoted-type
    cast(Literal[r'''a
b'''], "")  # TC006
```

```snapshot
error[TC006]: Add quotes to type expression in `typing.cast()`
 --> src/mdtest_snippet.py:5:10
  |
5 |     cast(Literal["'"], "'")  # TC006
  |          ^^^^^^^^^^^^
help: Add quotes
  |
4 |     # snapshot: cast-with-unquoted-type
  -     cast(Literal["'"], "'")  # TC006
5 +     cast("Literal[\"'\"]", "'")  # TC006
6 |
  |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically

error[TC006]: Add quotes to type expression in `typing.cast()`
  --> src/mdtest_snippet.py:12:10
   |
12 |     cast(Literal["\n"], "\n")  # TC006
   |          ^^^^^^^^^^^^^
help: Add quotes
   |
11 |     # snapshot: cast-with-unquoted-type
   -     cast(Literal["\n"], "\n")  # TC006
12 +     cast("Literal['\\n']", "\n")  # TC006
13 |
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically

error[TC006]: Add quotes to type expression in `typing.cast()`
  --> src/mdtest_snippet.py:19:10
   |
19 |       cast(Literal[r'''a
   |  __________^
20 | | b'''], "")  # TC006
   | |_____^
help: Add quotes
   |
18 |     # snapshot: cast-with-unquoted-type
   -     cast(Literal[r'''a
   - b'''], "")  # TC006
19 +     cast("Literal[r'''a\nb''']", "")  # TC006
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```
