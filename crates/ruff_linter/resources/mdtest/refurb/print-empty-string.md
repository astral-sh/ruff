# `print-empty-string` (`FURB105`)

```toml
target-version = "py315"
lint.select = ["FURB105"]
```

## Empty arguments and separators

An empty string contributes no output when it is the only positional argument. Redundant
separators can be removed too, while an `end` argument is retained.

```py
# snapshot: print-empty-string
print("")
# snapshot: print-empty-string
print("", sep=",")
# snapshot: print-empty-string
print("", end="bar")
# snapshot: print-empty-string
print("", sep=",", end="bar")
# snapshot: print-empty-string
print(sep="")
```

```snapshot
error[FURB105]: Unnecessary empty string passed to `print`
 --> src/mdtest_snippet.py:2:1
  |
2 | print("")
  | ^^^^^^^^^
help: Remove empty string
  |
1 | # snapshot: print-empty-string
  - print("")
2 + print()
3 | # snapshot: print-empty-string
  |


error[FURB105]: Unnecessary empty string and separator passed to `print`
 --> src/mdtest_snippet.py:4:1
  |
4 | print("", sep=",")
  | ^^^^^^^^^^^^^^^^^^
help: Remove empty string and separator
  |
3 | # snapshot: print-empty-string
  - print("", sep=",")
4 + print()
5 | # snapshot: print-empty-string
  |


error[FURB105]: Unnecessary empty string passed to `print`
 --> src/mdtest_snippet.py:6:1
  |
6 | print("", end="bar")
  | ^^^^^^^^^^^^^^^^^^^^
help: Remove empty string
  |
5 | # snapshot: print-empty-string
  - print("", end="bar")
6 + print(end="bar")
7 | # snapshot: print-empty-string
  |


error[FURB105]: Unnecessary empty string and separator passed to `print`
 --> src/mdtest_snippet.py:8:1
  |
8 | print("", sep=",", end="bar")
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove empty string and separator
  |
7 | # snapshot: print-empty-string
  - print("", sep=",", end="bar")
8 + print(end="bar")
9 | # snapshot: print-empty-string
  |


error[FURB105]: Unnecessary separator passed to `print`
  --> src/mdtest_snippet.py:10:1
   |
10 | print(sep="")
   | ^^^^^^^^^^^^^
help: Remove separator
   |
9  | # snapshot: print-empty-string
   - print(sep="")
10 + print()
11 | # error: [print-empty-string] "Unnecessary empty string and separator passed to `print`"
   |
```

Several empty strings can be removed when the separator is empty. The fix keeps the requested
ending.

```py
# error: [print-empty-string] "Unnecessary empty string and separator passed to `print`"
print("", sep="")
# snapshot: print-empty-string
print("", "", sep="")
# snapshot: print-empty-string
print("", "", sep="", end="")
# error: [print-empty-string] "Unnecessary empty string and separator passed to `print`"
print("", "", sep="", end="bar")
# error: [print-empty-string] "Unnecessary empty string and separator passed to `print`"
print("", sep="", end="bar")
# snapshot: print-empty-string
print(sep="", end="bar")
```

```snapshot
error[FURB105]: Unnecessary empty string and separator passed to `print`
  --> src/mdtest_snippet.py:14:1
   |
14 | print("", "", sep="")
   | ^^^^^^^^^^^^^^^^^^^^^
help: Remove empty string and separator
   |
13 | # snapshot: print-empty-string
   - print("", "", sep="")
14 + print()
15 | # snapshot: print-empty-string
   |


error[FURB105]: Unnecessary empty string and separator passed to `print`
  --> src/mdtest_snippet.py:16:1
   |
16 | print("", "", sep="", end="")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove empty string and separator
   |
15 | # snapshot: print-empty-string
   - print("", "", sep="", end="")
16 + print(end="")
17 | # error: [print-empty-string] "Unnecessary empty string and separator passed to `print`"
   |


error[FURB105]: Unnecessary separator passed to `print`
  --> src/mdtest_snippet.py:22:1
   |
22 | print(sep="", end="bar")
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove separator
   |
21 | # snapshot: print-empty-string
   - print(sep="", end="bar")
22 + print(end="bar")
23 | # snapshot: print-empty-string
   |
```

An empty leading, trailing, or middle argument can be removed when it does not contribute a
separator. Starred positional arguments and keyword unpacking keep their original form.

```py
# snapshot: print-empty-string
print("", "foo", sep="")
# snapshot: print-empty-string
print("foo", "", sep="")
# snapshot: print-empty-string
print("foo", "", "bar", sep="")
print("", *args)
# snapshot: print-empty-string
print("", *args, sep="")
# snapshot: print-empty-string
print("", **kwargs)
```

```snapshot
error[FURB105]: Unnecessary empty string and separator passed to `print`
  --> src/mdtest_snippet.py:24:1
   |
24 | print("", "foo", sep="")
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove empty string and separator
   |
23 | # snapshot: print-empty-string
   - print("", "foo", sep="")
24 + print("foo")
25 | # snapshot: print-empty-string
   |


error[FURB105]: Unnecessary empty string and separator passed to `print`
  --> src/mdtest_snippet.py:26:1
   |
26 | print("foo", "", sep="")
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove empty string and separator
   |
25 | # snapshot: print-empty-string
   - print("foo", "", sep="")
26 + print("foo")
27 | # snapshot: print-empty-string
   |


error[FURB105]: Unnecessary empty string passed to `print`
  --> src/mdtest_snippet.py:28:1
   |
28 | print("foo", "", "bar", sep="")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove empty string
   |
27 | # snapshot: print-empty-string
   - print("foo", "", "bar", sep="")
28 + print("foo", "bar", sep="")
29 | print("", *args)
   |


error[FURB105]: Unnecessary empty string passed to `print`
  --> src/mdtest_snippet.py:31:1
   |
31 | print("", *args, sep="")
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove empty string
   |
30 | # snapshot: print-empty-string
   - print("", *args, sep="")
31 + print(*args, sep="")
32 | # snapshot: print-empty-string
   |


error[FURB105]: Unnecessary empty string passed to `print`
  --> src/mdtest_snippet.py:33:1
   |
33 | print("", **kwargs)
   | ^^^^^^^^^^^^^^^^^^^
help: Remove empty string
   |
32 | # snapshot: print-empty-string
   - print("", **kwargs)
33 + print(**kwargs)
   |
```

## Starred argument between keywords

The fix keeps `end`, `*args`, and `sep` in their original order. The empty separator is still
needed because `*args` may supply multiple values.

```py
# snapshot: print-empty-string
print("", end="!", *args, sep="")
```

```snapshot
error[FURB105]: Unnecessary empty string passed to `print`
 --> src/mdtest_snippet.py:2:1
  |
2 | print("", end="!", *args, sep="")
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Remove empty string
  |
1 | # snapshot: print-empty-string
  - print("", end="!", *args, sep="")
2 + print(end="!", *args, sep="")
  |
```

## Empty f-strings

An empty f-string is handled like an empty ordinary string.

```py
# snapshot: print-empty-string
print(f"")
# error: [print-empty-string] "Unnecessary empty string and separator passed to `print`"
print(f"", sep=",")
# error: [print-empty-string] "Unnecessary empty string passed to `print`"
print(f"", end="bar")
```

```snapshot
error[FURB105]: Unnecessary empty string passed to `print`
 --> src/mdtest_snippet.py:2:1
  |
2 | print(f"")
  | ^^^^^^^^^^
help: Remove empty string
  |
1 | # snapshot: print-empty-string
  - print(f"")
2 + print()
3 | # error: [print-empty-string] "Unnecessary empty string and separator passed to `print`"
  |
```

## Separator evaluation

Removing a separator expression that might have effects or might be invalid is unsafe. A literal
`None` separator is valid and can be removed safely when only one item is printed.

```py
# snapshot: print-empty-string
print(sep=print(1))
# snapshot: print-empty-string
print(1, sep=None)


def p(sep):
    # snapshot: print-empty-string
    print(1, sep=sep)
```

```snapshot
error[FURB105]: Unnecessary separator passed to `print`
 --> src/mdtest_snippet.py:2:1
  |
2 | print(sep=print(1))
  | ^^^^^^^^^^^^^^^^^^^
help: Remove separator
  |
1 | # snapshot: print-empty-string
  - print(sep=print(1))
2 + print()
3 | # snapshot: print-empty-string
  |
note: This is an unsafe fix and may change runtime behavior


error[FURB105]: Unnecessary separator passed to `print`
 --> src/mdtest_snippet.py:4:1
  |
4 | print(1, sep=None)
  | ^^^^^^^^^^^^^^^^^^
help: Remove separator
  |
3 | # snapshot: print-empty-string
  - print(1, sep=None)
4 + print(1)
5 |
  |


error[FURB105]: Unnecessary separator passed to `print`
 --> src/mdtest_snippet.py:9:5
  |
9 |     print(1, sep=sep)
  |     ^^^^^^^^^^^^^^^^^
help: Remove separator
  |
8 |     # snapshot: print-empty-string
  -     print(1, sep=sep)
9 +     print(1)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Escaped separator

An escaped tab literal is also a redundant separator when no items are printed.

```py
# error: [print-empty-string] "Unnecessary separator passed to `print`"
print(sep="\t")
```

## Calls that remain unchanged

A nonempty separator between multiple printed arguments, a nonempty f-string, and other calls
without a redundant argument are left unchanged.

```py
print()
print("foo")
print("", "")
print("", "foo")
print("foo", "")
print("", "", sep=",")
print("", "foo", sep=",")
print("foo", "", sep=",")
print("foo", "", "bar", "", sep=",")
print("", "", **kwargs)
print(*args, sep=",")
print(f"foo")
```

## Comments inside the call

Removing a comment with the empty string makes the fix unsafe.

```py
# snapshot: print-empty-string
print(
    # text
    ""
)
```

```snapshot
error[FURB105]: Unnecessary empty string passed to `print`
 --> src/mdtest_snippet.py:2:1
  |
2 | / print(
3 | |     # text
4 | |     ""
5 | | )
  | |_^
help: Remove empty string
  |
1 | # snapshot: print-empty-string
  - print(
  -     # text
  -     ""
  - )
2 + print()
  |
note: This is an unsafe fix and may change runtime behavior
```
