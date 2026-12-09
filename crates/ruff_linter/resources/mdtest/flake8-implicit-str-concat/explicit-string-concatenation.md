# `explicit-string-concatenation` (`ISC003`)

<!-- fmt:off -->

```toml
target-version = "py315"
lint.select = ["ISC003"]
```

## Module and attribute docstrings

Removing `+` can turn an expression into a docstring, so the fix is unsafe in docstring positions
([#27979](https://github.com/astral-sh/ruff/issues/27979)). At module scope, this includes the first
statement and a string expression immediately after a simple assignment.

```py
(
    # snapshot: explicit-string-concatenation
    "docstring"
    + "?"
)

```

```snapshot
error[ISC003]: Explicitly concatenated string should be implicitly concatenated
 --> src/mdtest_snippet.py:3:5
  |
3 | /     "docstring"
4 | |     + "?"
  | |_________^
help: Remove redundant '+' operator to implicitly concatenate
  |
3 |     "docstring"
  -     + "?"
4 +      "?"
5 | )
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
x = 1
(
    # snapshot: explicit-string-concatenation
    "not"
    + " a docstring"
)

```

```snapshot
error[ISC003]: Explicitly concatenated string should be implicitly concatenated
  --> src/mdtest_snippet.py:10:5
   |
10 | /     "not"
11 | |     + " a docstring"
   | |____________________^
help: Remove redundant '+' operator to implicitly concatenate
   |
10 |     "not"
   -     + " a docstring"
11 +      " a docstring"
12 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

## Function, class, and method docstrings

The same unsafe fix applies at the start of a function, class, or method body.

```py
def function_docstring():
    (
        # snapshot: explicit-string-concatenation
        "docstring"
        + "?"
    )
    return __doc__

```

```snapshot
error[ISC003]: Explicitly concatenated string should be implicitly concatenated
 --> src/mdtest_snippet.py:4:9
  |
4 | /         "docstring"
5 | |         + "?"
  | |_____________^
help: Remove redundant '+' operator to implicitly concatenate
  |
4 |         "docstring"
  -         + "?"
5 +          "?"
6 |     )
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
class ClassDocstring:
    (
        # snapshot: explicit-string-concatenation
        "docstring"
        + "?"
    )

    def method_docstring(self):
        (
            # snapshot: explicit-string-concatenation
            "docstring"
            + "?"
        )
        return self.__doc__

```

```snapshot
error[ISC003]: Explicitly concatenated string should be implicitly concatenated
  --> src/mdtest_snippet.py:12:9
   |
12 | /         "docstring"
13 | |         + "?"
   | |_____________^
help: Remove redundant '+' operator to implicitly concatenate
   |
12 |         "docstring"
   -         + "?"
13 +          "?"
14 |     )
   |
note: This is an unsafe fix and may change runtime behavior


error[ISC003]: Explicitly concatenated string should be implicitly concatenated
  --> src/mdtest_snippet.py:19:13
   |
19 | /             "docstring"
20 | |             + "?"
   | |_________________^
help: Remove redundant '+' operator to implicitly concatenate
   |
19 |             "docstring"
   -             + "?"
20 +              "?"
21 |         )
   |
note: This is an unsafe fix and may change runtime behavior
```

## Literals that cannot become docstrings

F-strings and byte strings cannot become docstrings, so removing `+` is safe even at the start of a
function body.

```py
def f_string_in_docstring_position():
    (
        # snapshot: explicit-string-concatenation
        f"not"
        + " a docstring"
    )

```

```snapshot
error[ISC003]: Explicitly concatenated string should be implicitly concatenated
 --> src/mdtest_snippet.py:4:9
  |
4 | /         f"not"
5 | |         + " a docstring"
  | |________________________^
help: Remove redundant '+' operator to implicitly concatenate
  |
4 |         f"not"
  -         + " a docstring"
5 +          " a docstring"
6 |     )
  |
```

```py
def bytes_in_docstring_position():
    (
        # snapshot: explicit-string-concatenation
        b"not"
        + b" a docstring"
    )

```

```snapshot
error[ISC003]: Explicitly concatenated string should be implicitly concatenated
  --> src/mdtest_snippet.py:11:9
   |
11 | /         b"not"
12 | |         + b" a docstring"
   | |_________________________^
help: Remove redundant '+' operator to implicitly concatenate
   |
11 |         b"not"
   -         + b" a docstring"
12 +          b" a docstring"
13 |     )
   |
```

## Concatenation inside another expression

A string concatenation nested within another expression cannot become a docstring.

```py
def nested_in_expression():
    print(
        # snapshot: explicit-string-concatenation
        "not"
        + " a docstring"
    )

```

```snapshot
error[ISC003]: Explicitly concatenated string should be implicitly concatenated
 --> src/mdtest_snippet.py:4:9
  |
4 | /         "not"
5 | |         + " a docstring"
  | |________________________^
help: Remove redundant '+' operator to implicitly concatenate
  |
4 |         "not"
  -         + " a docstring"
5 +          " a docstring"
6 |     )
  |
```
