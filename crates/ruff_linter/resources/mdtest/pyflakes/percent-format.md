# Checking `%`-format strings (`F501`–`F509`)

```toml
target-version = "py315"
lint.select = ["F501", "F502", "F503", "F504", "F505", "F506", "F507", "F508", "F509"]
```

## Parsing the format string

```toml
target-version = "py315"
lint.select = ["F501"]
```

A named placeholder still needs a conversion type after the closing parenthesis.

```py
"%(foo)" % {"foo": "bar"}  # snapshot: percent-format-invalid-syntax
```

```snapshot
error[F501]: `%`-format string has invalid format string: incomplete format
 --> src/mdtest_snippet.py:1:1
  |
1 | "%(foo)" % {"foo": "bar"}  # snapshot: percent-format-invalid-syntax
  | ^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Mixing named and positional placeholders

```toml
target-version = "py315"
lint.select = ["F506"]
```

Ruff reports a mix of named and positional placeholders in either order.

```py
"%s %(foo)s" % {"foo": "bar"}  # snapshot: percent-format-mixed-positional-and-named
"%(foo)s %s" % {"foo": "bar"}  # snapshot: percent-format-mixed-positional-and-named
```

```snapshot
error[F506]: `%`-format string has mixed positional and named placeholders
 --> src/mdtest_snippet.py:1:1
  |
1 | "%s %(foo)s" % {"foo": "bar"}  # snapshot: percent-format-mixed-positional-and-named
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error[F506]: `%`-format string has mixed positional and named placeholders
 --> src/mdtest_snippet.py:2:1
  |
2 | "%(foo)s %s" % {"foo": "bar"}  # snapshot: percent-format-mixed-positional-and-named
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Unknown conversion types

```toml
target-version = "py315"
lint.select = ["F509"]
```

Here the placeholder is complete, but Python doesn't recognize `j` as a conversion type.

```py
"%j" % (1,)  # snapshot: percent-format-unsupported-format-character
```

```snapshot
error[F509]: `%`-format string has unsupported format character `j`
 --> src/mdtest_snippet.py:1:1
  |
1 | "%j" % (1,)  # snapshot: percent-format-unsupported-format-character
  | ^^^^^^^^^^^
```

## Matching the arguments to the placeholders

A tuple can have too few or too many elements.

```py
"%s %s" % (1,)  # snapshot: percent-format-positional-count-mismatch
"%s %s" % (1, 2, 3)  # snapshot: percent-format-positional-count-mismatch
```

```snapshot
error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:1:1
  |
1 | "%s %s" % (1,)  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^

error[F507]: `%`-format string has 2 placeholder(s) but 3 substitution(s)
 --> src/mdtest_snippet.py:2:1
  |
2 | "%s %s" % (1, 2, 3)  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^^^^^^
```

The placeholder `%(bar)s` requires a `bar` key. The first dictionary is missing it and the
second has an extra key, `baz`. Removing `baz` is safe here because the dictionary contains
only literals.

```py
"%(bar)s" % {}  # snapshot: percent-format-missing-argument
"%(bar)s" % {"bar": 1, "baz": 2}  # snapshot: percent-format-unused-named-arguments
```

```snapshot
error[F505]: `%`-format string is missing argument(s) for placeholder(s): bar
 --> src/mdtest_snippet.py:3:1
  |
3 | "%(bar)s" % {}  # snapshot: percent-format-missing-argument
  | ^^^^^^^^^^^^^^

error[F504]: `%`-format string has unused named argument(s): baz
 --> src/mdtest_snippet.py:4:1
  |
4 | "%(bar)s" % {"bar": 1, "baz": 2}  # snapshot: percent-format-unused-named-arguments
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove unused named arguments: baz
  |
3 | "%(bar)s" % {}  # snapshot: percent-format-missing-argument
  - "%(bar)s" % {"bar": 1, "baz": 2}  # snapshot: percent-format-unused-named-arguments
4 + "%(bar)s" % {"bar": 1, }  # snapshot: percent-format-unused-named-arguments
5 | "%(bar)s" % (1, 2, 3)  # snapshot: percent-format-expected-mapping
  |
```

A tuple can't supply a named argument. In the other direction, a mapping used with two
positional placeholders is also one argument short.

```py
"%(bar)s" % (1, 2, 3)  # snapshot: percent-format-expected-mapping
# snapshot: percent-format-expected-sequence
# snapshot: percent-format-positional-count-mismatch
"%s %s" % {"k": "v"}
```

```snapshot
error[F502]: `%`-format string expected mapping but got sequence
 --> src/mdtest_snippet.py:5:1
  |
5 | "%(bar)s" % (1, 2, 3)  # snapshot: percent-format-expected-mapping
  | ^^^^^^^^^^^^^^^^^^^^^

error[F503]: `%`-format string expected sequence but got mapping
 --> src/mdtest_snippet.py:8:1
  |
8 | "%s %s" % {"k": "v"}
  | ^^^^^^^^^^^^^^^^^^^^

error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:8:1
  |
8 | "%s %s" % {"k": "v"}
  | ^^^^^^^^^^^^^^^^^^^^
```

The `*` consumes a positional argument for the width. That conflicts with the named placeholder
and also means we can't use a mapping.

```py
# snapshot: percent-format-mixed-positional-and-named
# snapshot: percent-format-star-requires-sequence
"%(bar)*s" % {"bar": "baz"}
```

```snapshot
error[F506]: `%`-format string has mixed positional and named placeholders
  --> src/mdtest_snippet.py:11:1
   |
11 | "%(bar)*s" % {"bar": "baz"}
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^

error[F508]: `%`-format string `*` specifier requires sequence
  --> src/mdtest_snippet.py:11:1
   |
11 | "%(bar)*s" % {"bar": "baz"}
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## A width supplied by an argument

```toml
target-version = "py315"
lint.select = ["F508"]
```

Even without a named placeholder, we need a positional argument for the width. We can check
this independently of the number of placeholders.

```py
"%*s" % {"width": 5}  # error: [percent-format-star-requires-sequence]
```

## Counting positional arguments

A single `%s` can format a dictionary as a whole.

```py
"%s" % {"foo": "bar", "baz": "womp"}
```

A literal `%%` consumes no arguments. Each `*` consumes one, whether it supplies the width or the
precision.

```py
"%% %s %% %s" % (1, 2)
"%.*f" % (2, 1.1234)
"%*.*f" % (5, 2, 3.1234)
```

Unpacking into a list still gives us one argument. Unpacking into a tuple can change how many
arguments we have, just as unpacking into a dictionary can supply a missing key.

```py
a = []
"%s %s" % [*a]  # snapshot: percent-format-positional-count-mismatch
"%s %s" % (*a,)
k = {}
"%(k)s" % {**k}
```

```snapshot
error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:6:1
  |
6 | "%s %s" % [*a]  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^
```

Lists and sets both work with a single placeholder.

```py
"%s" % [1, 2, 3]
"%s" % {1, 2, 3}
```

## Values that can't be tuples

```toml
target-version = "py315"
lint.select = ["F507"]
```

With two placeholders, a single literal leaves one placeholder unfilled.

```py
"%s %s" % 42  # snapshot: percent-format-positional-count-mismatch
"%s %s" % 3.14  # snapshot: percent-format-positional-count-mismatch
"%s %s" % "hello"  # snapshot: percent-format-positional-count-mismatch
"%s %s" % b"hello"  # snapshot: percent-format-positional-count-mismatch
"%s %s" % True  # snapshot: percent-format-positional-count-mismatch
"%s %s" % None  # snapshot: percent-format-positional-count-mismatch
"%s %s" % ...  # snapshot: percent-format-positional-count-mismatch
"%s %s" % f"hello {name}"  # snapshot: percent-format-positional-count-mismatch
```

```snapshot
error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:1:1
  |
1 | "%s %s" % 42  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^

error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:2:1
  |
2 | "%s %s" % 3.14  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^

error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:3:1
  |
3 | "%s %s" % "hello"  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^^^^

error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:4:1
  |
4 | "%s %s" % b"hello"  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^^^^^

error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:5:1
  |
5 | "%s %s" % True  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^

error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:6:1
  |
6 | "%s %s" % None  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^

error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:7:1
  |
7 | "%s %s" % ...  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^

error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:8:1
  |
8 | "%s %s" % f"hello {name}"  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^^^^^^^^^^^^
```

We can also tell that some expressions produce a single value. For example, adding two strings
gives us a string, and either branch of the conditional gives us an integer.

```py
"%s %s" % -1  # snapshot: percent-format-positional-count-mismatch
"%s %s" % (1 + 2)  # snapshot: percent-format-positional-count-mismatch
"%s %s" % (not x)  # snapshot: percent-format-positional-count-mismatch
"%s %s" % ("a" + "b")  # snapshot: percent-format-positional-count-mismatch
"%s %s" % (1 if True else 2)  # snapshot: percent-format-positional-count-mismatch
```

```snapshot
error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:9:1
  |
9 | "%s %s" % -1  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^

error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
  --> src/mdtest_snippet.py:10:1
   |
10 | "%s %s" % (1 + 2)  # snapshot: percent-format-positional-count-mismatch
   | ^^^^^^^^^^^^^^^^^

error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
  --> src/mdtest_snippet.py:11:1
   |
11 | "%s %s" % (not x)  # snapshot: percent-format-positional-count-mismatch
   | ^^^^^^^^^^^^^^^^^

error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
  --> src/mdtest_snippet.py:12:1
   |
12 | "%s %s" % ("a" + "b")  # snapshot: percent-format-positional-count-mismatch
   | ^^^^^^^^^^^^^^^^^^^^^

error[F507]: `%`-format string has 2 placeholder(s) but 1 substitution(s)
  --> src/mdtest_snippet.py:13:1
   |
13 | "%s %s" % (1 if True else 2)  # snapshot: percent-format-positional-count-mismatch
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The same kinds of values work with one placeholder.

```py
"%s" % 42
"%s" % "hello"
"%s" % True
```

## Values that could be tuples

A name, an attribute, a subscript or a call could evaluate to a tuple of the right length.

```py
"%s %s" % banana
"%s %s" % obj.attr
"%s %s" % arr[0]
"%s %s" % get_args()
```

We also leave the expression alone when we can't rule out a tuple from either a conditional
expression or an addition.

```py
"%s %s" % (a if cond else b)
"%s %s" % (a + b)
```

## No placeholders

Even a single argument is too many.

```py
"hello" % 42  # snapshot: percent-format-positional-count-mismatch
"" % 42  # snapshot: percent-format-positional-count-mismatch
"hello" % (1,)  # snapshot: percent-format-positional-count-mismatch
```

```snapshot
error[F507]: `%`-format string has 0 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:1:1
  |
1 | "hello" % 42  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^

error[F507]: `%`-format string has 0 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:2:1
  |
2 | "" % 42  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^

error[F507]: `%`-format string has 0 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:3:1
  |
3 | "hello" % (1,)  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^
```

Here we report the mismatch even if we don't know the type of the right-hand side. With no
placeholders, it's unlikely that the author meant to substitute anything.

```py
banana = 42
"hello" % banana  # snapshot: percent-format-positional-count-mismatch
"" % banana  # snapshot: percent-format-positional-count-mismatch
"hello" % unknown_var  # snapshot: percent-format-positional-count-mismatch
"hello" % get_value()  # snapshot: percent-format-positional-count-mismatch
"hello" % obj.attr  # snapshot: percent-format-positional-count-mismatch
```

```snapshot
error[F507]: `%`-format string has 0 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:5:1
  |
5 | "hello" % banana  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^^^

error[F507]: `%`-format string has 0 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:6:1
  |
6 | "" % banana  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^

error[F507]: `%`-format string has 0 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:7:1
  |
7 | "hello" % unknown_var  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^^^^^^^^

error[F507]: `%`-format string has 0 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:8:1
  |
8 | "hello" % get_value()  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^^^^^^^^

error[F507]: `%`-format string has 0 placeholder(s) but 1 substitution(s)
 --> src/mdtest_snippet.py:9:1
  |
9 | "hello" % obj.attr  # snapshot: percent-format-positional-count-mismatch
  | ^^^^^^^^^^^^^^^^^^
```

An empty tuple supplies exactly zero arguments.

```py
"hello" % ()
```
