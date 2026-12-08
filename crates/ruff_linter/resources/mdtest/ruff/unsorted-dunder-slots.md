# `unsorted-dunder-slots` (`RUF023`)

```toml
target-version = "py315"
lint.select = ["RUF023"]
```

## Single-line slots

Ruff sorts class-level `__slots__` entries. The fix preserves a trailing comment and quote style,
and removes redundant parentheses and a one-line trailing comma.

<!-- fmt:off -->

```py
class Klass:
    # snapshot: unsorted-dunder-slots
    __slots__ = ["d", "c", "b", "a"]  # a comment that is untouched
    # snapshot: unsorted-dunder-slots
    __slots__ = ("d", "c", "b", "a")

    # snapshot: unsorted-dunder-slots
    __slots__: set = {'b', "c", ((('a')))}
    # snapshot: unsorted-dunder-slots
    __slots__: tuple = ("b", "c", "a",)

```

```snapshot
error[RUF023]: `Klass.__slots__` is not sorted
 --> src/mdtest_snippet.py:3:17
  |
3 |     __slots__ = ["d", "c", "b", "a"]  # a comment that is untouched
  |                 ^^^^^^^^^^^^^^^^^^^^
help: Apply a natural sort to `Klass.__slots__`
  |
2 |     # snapshot: unsorted-dunder-slots
  -     __slots__ = ["d", "c", "b", "a"]  # a comment that is untouched
3 +     __slots__ = ["a", "b", "c", "d"]  # a comment that is untouched
4 |     # snapshot: unsorted-dunder-slots
  |


error[RUF023]: `Klass.__slots__` is not sorted
 --> src/mdtest_snippet.py:5:17
  |
5 |     __slots__ = ("d", "c", "b", "a")
  |                 ^^^^^^^^^^^^^^^^^^^^
help: Apply a natural sort to `Klass.__slots__`
  |
4 |     # snapshot: unsorted-dunder-slots
  -     __slots__ = ("d", "c", "b", "a")
5 +     __slots__ = ("a", "b", "c", "d")
6 |
  |


error[RUF023]: `Klass.__slots__` is not sorted
 --> src/mdtest_snippet.py:8:22
  |
8 |     __slots__: set = {'b', "c", ((('a')))}
  |                      ^^^^^^^^^^^^^^^^^^^^^
help: Apply a natural sort to `Klass.__slots__`
  |
7 |     # snapshot: unsorted-dunder-slots
  -     __slots__: set = {'b', "c", ((('a')))}
8 +     __slots__: set = {'a', 'b', "c"}
9 |     # snapshot: unsorted-dunder-slots
  |


error[RUF023]: `Klass.__slots__` is not sorted
  --> src/mdtest_snippet.py:10:24
   |
10 |     __slots__: tuple = ("b", "c", "a",)
   |                        ^^^^^^^^^^^^^^^^
help: Apply a natural sort to `Klass.__slots__`
   |
9  |     # snapshot: unsorted-dunder-slots
   -     __slots__: tuple = ("b", "c", "a",)
10 +     __slots__: tuple = ("a", "b", "c")
   |
```

<!-- fmt:on -->

## Conditional and annotated slots

Conditional definitions, dictionaries, annotated definitions, and unparenthesized tuples are
checked. Entries use natural sorting.

```py
class Klass2:
    if bool():
        # snapshot: unsorted-dunder-slots
        __slots__ = {"x": "docs for x", "m": "docs for m", "a": "docs for a"}
    else:
        # snapshot: unsorted-dunder-slots
        __slots__ = "foo3", "foo2", "foo1"  # NB: an implicit tuple (without parens)

    # snapshot: unsorted-dunder-slots
    __slots__: list[str] = ["the", "three", "little", "pigs"]
    # snapshot: unsorted-dunder-slots
    __slots__ = ("parenthesized_item"), "in", ("an_unparenthesized_tuple")
    # snapshot: unsorted-dunder-slots
    __slots__ = {"aadvark237", "aadvark10092", "aadvark174", "aadvark532"}
```

```snapshot
error[RUF023]: `Klass2.__slots__` is not sorted
 --> src/mdtest_snippet.py:4:21
  |
4 |         __slots__ = {"x": "docs for x", "m": "docs for m", "a": "docs for a"}
  |                     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Apply a natural sort to `Klass2.__slots__`
  |
3 |         # snapshot: unsorted-dunder-slots
  -         __slots__ = {"x": "docs for x", "m": "docs for m", "a": "docs for a"}
4 +         __slots__ = {"a": "docs for a", "m": "docs for m", "x": "docs for x"}
5 |     else:
  |


error[RUF023]: `Klass2.__slots__` is not sorted
 --> src/mdtest_snippet.py:7:21
  |
7 |         __slots__ = "foo3", "foo2", "foo1"  # NB: an implicit tuple (without parens)
  |                     ^^^^^^^^^^^^^^^^^^^^^^
help: Apply a natural sort to `Klass2.__slots__`
  |
6 |         # snapshot: unsorted-dunder-slots
  -         __slots__ = "foo3", "foo2", "foo1"  # NB: an implicit tuple (without parens)
7 +         __slots__ = "foo1", "foo2", "foo3"  # NB: an implicit tuple (without parens)
8 |
  |


error[RUF023]: `Klass2.__slots__` is not sorted
  --> src/mdtest_snippet.py:10:28
   |
10 |     __slots__: list[str] = ["the", "three", "little", "pigs"]
   |                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Apply a natural sort to `Klass2.__slots__`
   |
9  |     # snapshot: unsorted-dunder-slots
   -     __slots__: list[str] = ["the", "three", "little", "pigs"]
10 +     __slots__: list[str] = ["little", "pigs", "the", "three"]
11 |     # snapshot: unsorted-dunder-slots
   |


error[RUF023]: `Klass2.__slots__` is not sorted
  --> src/mdtest_snippet.py:12:17
   |
12 |     __slots__ = ("parenthesized_item"), "in", ("an_unparenthesized_tuple")
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Apply a natural sort to `Klass2.__slots__`
   |
11 |     # snapshot: unsorted-dunder-slots
   -     __slots__ = ("parenthesized_item"), "in", ("an_unparenthesized_tuple")
12 +     __slots__ = "an_unparenthesized_tuple", "in", "parenthesized_item"
13 |     # snapshot: unsorted-dunder-slots
   |


error[RUF023]: `Klass2.__slots__` is not sorted
  --> src/mdtest_snippet.py:14:17
   |
14 |     __slots__ = {"aadvark237", "aadvark10092", "aadvark174", "aadvark532"}
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Apply a natural sort to `Klass2.__slots__`
   |
13 |     # snapshot: unsorted-dunder-slots
   -     __slots__ = {"aadvark237", "aadvark10092", "aadvark174", "aadvark532"}
14 +     __slots__ = {"aadvark174", "aadvark237", "aadvark532", "aadvark10092"}
   |
```

## Multiline slots

Comments attached to entries stay with those entries when a multiline tuple or list is sorted.

<!-- fmt:off -->

```py
class Klass3:
    # snapshot: unsorted-dunder-slots
    __slots__ = (
        "d0",
        "c0",  # a comment regarding 'c0'
        "b0",
        # a comment regarding 'a0':
        "a0"
    )
    # snapshot: unsorted-dunder-slots
    __slots__ = [
        "d",
        "c",  # a comment regarding 'c'
        "b",
        # a comment regarding 'a':
        "a"
    ]

```

```snapshot
error[RUF023]: `Klass3.__slots__` is not sorted
 --> src/mdtest_snippet.py:3:17
  |
3 |       __slots__ = (
  |  _________________^
4 | |         "d0",
5 | |         "c0",  # a comment regarding 'c0'
6 | |         "b0",
7 | |         # a comment regarding 'a0':
8 | |         "a0"
9 | |     )
  | |_____^
help: Apply a natural sort to `Klass3.__slots__`
  |
3 |     __slots__ = (
  -         "d0",
4 +         # a comment regarding 'a0':
5 +         "a0",
6 +         "b0",
7 |         "c0",  # a comment regarding 'c0'
  -         "b0",
  -         # a comment regarding 'a0':
  -         "a0"
8 +         "d0"
9 |     )
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF023]: `Klass3.__slots__` is not sorted
  --> src/mdtest_snippet.py:11:17
   |
11 |       __slots__ = [
   |  _________________^
12 | |         "d",
13 | |         "c",  # a comment regarding 'c'
14 | |         "b",
15 | |         # a comment regarding 'a':
16 | |         "a"
17 | |     ]
   | |_____^
help: Apply a natural sort to `Klass3.__slots__`
   |
11 |     __slots__ = [
   -         "d",
12 +         # a comment regarding 'a':
13 +         "a",
14 +         "b",
15 |         "c",  # a comment regarding 'c'
   -         "b",
   -         # a comment regarding 'a':
   -         "a"
16 +         "d"
17 |     ]
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Tuple trailing comma

A multiline tuple retains its trailing comma.

<!-- fmt:off -->

```py
class BezierBuilder:
    # snapshot: unsorted-dunder-slots
    __slots__ = ('xp', 'yp',
                 'canvas',)

```

```snapshot
error[RUF023]: `BezierBuilder.__slots__` is not sorted
 --> src/mdtest_snippet.py:3:17
  |
3 |       __slots__ = ('xp', 'yp',
  |  _________________^
4 | |                  'canvas',)
  | |___________________________^
help: Apply a natural sort to `BezierBuilder.__slots__`
  |
2 |     # snapshot: unsorted-dunder-slots
  -     __slots__ = ('xp', 'yp',
  -                  'canvas',)
3 +     __slots__ = (
4 +         'canvas',
5 +         'xp',
6 +         'yp',
7 +     )
  |
```

<!-- fmt:on -->

## Set trailing comma

A multiline set retains its trailing comma too.

<!-- fmt:off -->

```py
class BezierBuilder2:
    # snapshot: unsorted-dunder-slots
    __slots__ = {'xp', 'yp',
                 'canvas'      ,          }

```

```snapshot
error[RUF023]: `BezierBuilder2.__slots__` is not sorted
 --> src/mdtest_snippet.py:3:17
  |
3 |       __slots__ = {'xp', 'yp',
  |  _________________^
4 | |                  'canvas'      ,          }
  | |___________________________________________^
help: Apply a natural sort to `BezierBuilder2.__slots__`
  |
2 |     # snapshot: unsorted-dunder-slots
  -     __slots__ = {'xp', 'yp',
  -                  'canvas'      ,          }
3 +     __slots__ = {
4 +         'canvas',
5 +         'xp',
6 +         'yp'      ,          }
  |
```

<!-- fmt:on -->

## Separated comma comments

Comments separated from the final list entry and its comma are retained.

<!-- fmt:off -->

```py
class BezierBuilder3:
    # snapshot: unsorted-dunder-slots
    __slots__ = ['xp', 'yp',
                 'canvas'

                 # very strangely placed comment

                 ,

                 # another strangely placed comment
                 ]

```

```snapshot
error[RUF023]: `BezierBuilder3.__slots__` is not sorted
  --> src/mdtest_snippet.py:3:17
   |
 3 |       __slots__ = ['xp', 'yp',
   |  _________________^
 4 | |                  'canvas'
 5 | |
 6 | |                  # very strangely placed comment
 7 | |
 8 | |                  ,
 9 | |
10 | |                  # another strangely placed comment
11 | |                  ]
   | |__________________^
help: Apply a natural sort to `BezierBuilder3.__slots__`
  |
2 |     # snapshot: unsorted-dunder-slots
  -     __slots__ = ['xp', 'yp',
  -                  'canvas'
3 +     __slots__ = [
4 +         'canvas',
5 +         'xp',
6 +         'yp'
7 |
  |
```

<!-- fmt:on -->

## Comments between tuple entries

Comments between tuple entries and their commas are preserved. A multiline set without a trailing
comma remains without one.

<!-- fmt:off -->

```py
class BezierBuilder4:
    # snapshot: unsorted-dunder-slots
    __slots__ = (
        "foo"
        # strange comment 1
        ,
        # comment about bar
        "bar"
        # strange comment 2
        ,
    )

    # snapshot: unsorted-dunder-slots
    __slots__ = {"foo", "bar",
                 "baz", "bingo"
                 }


```

```snapshot
error[RUF023]: `BezierBuilder4.__slots__` is not sorted
  --> src/mdtest_snippet.py:3:17
   |
 3 |       __slots__ = (
   |  _________________^
 4 | |         "foo"
 5 | |         # strange comment 1
 6 | |         ,
 7 | |         # comment about bar
 8 | |         "bar"
 9 | |         # strange comment 2
10 | |         ,
11 | |     )
   | |_____^
help: Apply a natural sort to `BezierBuilder4.__slots__`
  |
3 |     __slots__ = (
  -         "foo"
4 |         # strange comment 1
  -         ,
5 |         # comment about bar
  -         "bar"
6 +         "bar",
7 +         "foo"
8 |         # strange comment 2
  |
note: This is an unsafe fix and may change runtime behavior


error[RUF023]: `BezierBuilder4.__slots__` is not sorted
  --> src/mdtest_snippet.py:14:17
   |
14 |       __slots__ = {"foo", "bar",
   |  _________________^
15 | |                  "baz", "bingo"
16 | |                  }
   | |__________________^
help: Apply a natural sort to `BezierBuilder4.__slots__`
   |
13 |     # snapshot: unsorted-dunder-slots
   -     __slots__ = {"foo", "bar",
   -                  "baz", "bingo"
   -                  }
14 +     __slots__ = {
15 +         "bar",
16 +         "baz",
17 +         "bingo",
18 +         "foo"
19 +     }
20 |
   |
```

<!-- fmt:on -->

## Slots used by another assignment

The fix is unsafe when the `__slots__` binding is used by `__match_args__`.

```py
class VeryDRY:
    # snapshot: unsorted-dunder-slots
    __slots__ = ("foo", "bar")
    __match_args__ = __slots__
```

```snapshot
error[RUF023]: `VeryDRY.__slots__` is not sorted
 --> src/mdtest_snippet.py:3:17
  |
3 |     __slots__ = ("foo", "bar")
  |                 ^^^^^^^^^^^^^^
help: Apply a natural sort to `VeryDRY.__slots__`
  |
2 |     # snapshot: unsorted-dunder-slots
  -     __slots__ = ("foo", "bar")
3 +     __slots__ = ("bar", "foo")
4 |     __match_args__ = __slots__
  |
note: This is an unsafe fix and may change runtime behavior
```

## Accepted slots definitions

Empty, single-item, sorted, and unpacked-dictionary definitions are accepted.

<!-- fmt:off -->

```py
class Klass6:
    __slots__ = ()
    __slots__ = []
    __slots__ = ("single_item",)
    __slots__ = (
        "single_item_multiline",
    )
    __slots__ = {"single_item",}
    __slots__ = {"single_item_no_trailing_comma": "docs for that"}
    __slots__ = [
        "single_item_multiline_no_trailing_comma"
    ]
    __slots__ = ("not_a_tuple_just_a_string")
    __slots__ = ["a", "b", "c", "d"]
    __slots__ += ["e", "f", "g"]
    __slots__ = ("a", "b", "c", "d")

    if bool():
        __slots__ += ("e", "f", "g")
    else:
        __slots__ += ["alpha", "omega"]

    __slots__ = {"not": "sorted", "but": "includes", **a_kwarg_splat}
```

<!-- fmt:on -->

Module-level `__slots__` assignments are not checked.

```py
__slots__ = ("b", "a", "e", "d")
__slots__ = ["b", "a", "e", "d"]
__slots__ = ["foo", "bar", "antipasti"]
```

Non-string elements and an effectively empty tuple are accepted.

```py
class Klass6:
    __slots__ = (9, 8, 7)
    __slots__ = (  # This is just an empty tuple,
        # but,
        # it's very well
    )  # documented
```

Duplicate entries and their comments retain their order.

```py
class Klass6:
    __slots__ = (
        "duplicate_element",  # comment1
        "duplicate_element",  # comment3
        "duplicate_element",  # comment2
        "duplicate_element",  # comment0
    )
```

An implicitly concatenated entry accompanied by a non-string element is accepted.

<!-- fmt:off -->

```py
class Klass6:
    __slots__ = "foo", "an" "implicitly_concatenated_second_item", not_a_string_literal
```

<!-- fmt:on -->

Nested non-string elements are accepted.

```py
class Klass6:
    __slots__ = [[]]
    __slots__ = [()]
    __slots__ = ((),)
    __slots__ = ([],)
    __slots__ = ("foo", [], "bar")
    __slots__ = ["foo", (), "bar"]
```

Parenthesized empty tuple and list expressions are also accepted.

<!-- fmt:off -->

```py
class Klass6:
    __slots__ = (
        ()
    )
    __slots__ = (
        []
    )
```

<!-- fmt:on -->

## Source-derived slot comments

Sorting rearranges the slots and comments. The rewrite is unsafe: a shared comment originally
describes `_drv`, `_root`, and `_tail_cached` together, but sorting separates those entries.

<!-- fmt:off -->

```py
class PurePath:
    # snapshot: unsorted-dunder-slots
    __slots__ = (
        # The `_raw_paths` slot stores unnormalized string paths. This is set
        # in the `__init__()` method.
        '_raw_paths',

        # The `_drv`, `_root` and `_tail_cached` slots store parsed and
        # normalized parts of the path. They are set when any of the `drive`,
        # `root` or `_tail` properties are accessed for the first time. The
        # three-part division corresponds to the result of
        # `os.path.splitroot()`, except that the tail is further split on path
        # separators (i.e. it is a list of strings), and that the root and
        # tail are normalized.
        '_drv', '_root', '_tail_cached',

        # The `_str` slot stores the string representation of the path,
        # computed from the drive, root and tail when `__str__()` is called
        # for the first time. It's used to implement `_str_normcase`
        '_str',

        # The `_str_normcase_cached` slot stores the string path with
        # normalized case. It is set when the `_str_normcase` property is
        # accessed for the first time. It's used to implement `__eq__()`
        # `__hash__()`, and `_parts_normcase`
        '_str_normcase_cached',

        # The `_parts_normcase_cached` slot stores the case-normalized
        # string path after splitting on path separators. It's set when the
        # `_parts_normcase` property is accessed for the first time. It's used
        # to implement comparison methods like `__lt__()`.
        '_parts_normcase_cached',

        # The `_hash` slot stores the hash of the case-normalized string
        # path. It's set when `__hash__()` is called for the first time.
        '_hash',
    )

```

```snapshot
error[RUF023]: `PurePath.__slots__` is not sorted
  --> src/mdtest_snippet.py:3:17
   |
 3 |       __slots__ = (
   |  _________________^
 4 | |         # The `_raw_paths` slot stores unnormalized string paths. This is set
 5 | |         # in the `__init__()` method.
 6 | |         '_raw_paths',
 7 | |
 8 | |         # The `_drv`, `_root` and `_tail_cached` slots store parsed and
 9 | |         # normalized parts of the path. They are set when any of the `drive`,
10 | |         # `root` or `_tail` properties are accessed for the first time. The
11 | |         # three-part division corresponds to the result of
12 | |         # `os.path.splitroot()`, except that the tail is further split on path
13 | |         # separators (i.e. it is a list of strings), and that the root and
14 | |         # tail are normalized.
15 | |         '_drv', '_root', '_tail_cached',
16 | |
17 | |         # The `_str` slot stores the string representation of the path,
18 | |         # computed from the drive, root and tail when `__str__()` is called
19 | |         # for the first time. It's used to implement `_str_normcase`
20 | |         '_str',
21 | |
22 | |         # The `_str_normcase_cached` slot stores the string path with
23 | |         # normalized case. It is set when the `_str_normcase` property is
24 | |         # accessed for the first time. It's used to implement `__eq__()`
25 | |         # `__hash__()`, and `_parts_normcase`
26 | |         '_str_normcase_cached',
27 | |
28 | |         # The `_parts_normcase_cached` slot stores the case-normalized
29 | |         # string path after splitting on path separators. It's set when the
30 | |         # `_parts_normcase` property is accessed for the first time. It's used
31 | |         # to implement comparison methods like `__lt__()`.
32 | |         '_parts_normcase_cached',
33 | |
34 | |         # The `_hash` slot stores the hash of the case-normalized string
35 | |         # path. It's set when `__hash__()` is called for the first time.
36 | |         '_hash',
37 | |     )
   | |_____^
help: Apply a natural sort to `PurePath.__slots__`
   |
3  |     __slots__ = (
   -         # The `_raw_paths` slot stores unnormalized string paths. This is set
   -         # in the `__init__()` method.
   -         '_raw_paths',
   -
4  |         # The `_drv`, `_root` and `_tail_cached` slots store parsed and
--------------------------------------------------------------------------------
10 |         # tail are normalized.
   -         '_drv', '_root', '_tail_cached',
   -
11 +         '_drv',
12 +         # The `_hash` slot stores the hash of the case-normalized string
13 +         # path. It's set when `__hash__()` is called for the first time.
14 +         '_hash',
15 +         # The `_parts_normcase_cached` slot stores the case-normalized
16 +         # string path after splitting on path separators. It's set when the
17 +         # `_parts_normcase` property is accessed for the first time. It's used
18 +         # to implement comparison methods like `__lt__()`.
19 +         '_parts_normcase_cached',
20 +         # The `_raw_paths` slot stores unnormalized string paths. This is set
21 +         # in the `__init__()` method.
22 +         '_raw_paths',
23 +         '_root',
24 |         # The `_str` slot stores the string representation of the path,
25 |         # computed from the drive, root and tail when `__str__()` is called
26 |         # for the first time. It's used to implement `_str_normcase`
27 |         '_str',
   -
28 |         # The `_str_normcase_cached` slot stores the string path with
--------------------------------------------------------------------------------
32 |         '_str_normcase_cached',
   -
   -         # The `_parts_normcase_cached` slot stores the case-normalized
   -         # string path after splitting on path separators. It's set when the
   -         # `_parts_normcase` property is accessed for the first time. It's used
   -         # to implement comparison methods like `__lt__()`.
   -         '_parts_normcase_cached',
   -
   -         # The `_hash` slot stores the hash of the case-normalized string
   -         # path. It's set when `__hash__()` is called for the first time.
   -         '_hash',
33 +         '_tail_cached',
34 |     )
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Slot descriptor comments

The comments on these descriptor slots move with the corresponding names.

<!-- fmt:off -->

```py
class ArgumentDescriptor(object):
    # snapshot: unsorted-dunder-slots
    __slots__ = (
        # name of descriptor record, also a module global name; a string
        'name',

        # length of argument, in bytes; an int; UP_TO_NEWLINE and
        # TAKEN_FROM_ARGUMENT{1,4,8} are negative values for variable-length
        # cases
        'n',

        # a function taking a file-like object, reading this kind of argument
        # from the object at the current position, advancing the current
        # position by n bytes, and returning the value of the argument
        'reader',

        # human-readable docs for this arg descriptor; a string
        'doc',
    )

```

```snapshot
error[RUF023]: `ArgumentDescriptor.__slots__` is not sorted
  --> src/mdtest_snippet.py:3:17
   |
 3 |       __slots__ = (
   |  _________________^
 4 | |         # name of descriptor record, also a module global name; a string
 5 | |         'name',
 6 | |
 7 | |         # length of argument, in bytes; an int; UP_TO_NEWLINE and
 8 | |         # TAKEN_FROM_ARGUMENT{1,4,8} are negative values for variable-length
 9 | |         # cases
10 | |         'n',
11 | |
12 | |         # a function taking a file-like object, reading this kind of argument
13 | |         # from the object at the current position, advancing the current
14 | |         # position by n bytes, and returning the value of the argument
15 | |         'reader',
16 | |
17 | |         # human-readable docs for this arg descriptor; a string
18 | |         'doc',
19 | |     )
   | |_____^
help: Apply a natural sort to `ArgumentDescriptor.__slots__`
   |
3  |     __slots__ = (
   -         # name of descriptor record, also a module global name; a string
   -         'name',
   -
4  +         # human-readable docs for this arg descriptor; a string
5  +         'doc',
6  |         # length of argument, in bytes; an int; UP_TO_NEWLINE and
7  |         # TAKEN_FROM_ARGUMENT{1,4,8} are negative values for variable-length
8  |         # cases
9  |         'n',
   -
10 +         # name of descriptor record, also a module global name; a string
11 +         'name',
12 |         # a function taking a file-like object, reading this kind of argument
13 |         # from the object at the current position, advancing the current
14 |         # position by n bytes, and returning the value of the argument
15 |         'reader',
   -
   -         # human-readable docs for this arg descriptor; a string
   -         'doc',
16 |     )
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Multiline slot dictionaries

A multiline slot dictionary is reported without a fix.

<!-- fmt:off -->

```py
class SlotUser:
    # snapshot: unsorted-dunder-slots
    __slots__ = {'power': 'measured in kilowatts',
                 'distance': 'measured in kilometers'}

```

```snapshot
error[RUF023]: `SlotUser.__slots__` is not sorted
 --> src/mdtest_snippet.py:3:17
  |
3 |       __slots__ = {'power': 'measured in kilowatts',
  |  _________________^
4 | |                  'distance': 'measured in kilometers'}
  | |______________________________________________________^
help: Apply a natural sort to `SlotUser.__slots__`
```

<!-- fmt:on -->

## Parenthesized and concatenated slot items

Parenthesized items, nested parentheses, and implicitly concatenated strings are reported without a fix.

<!-- fmt:off -->

```py
class Klass5:
    # snapshot: unsorted-dunder-slots
    __slots__ = (
        "look",
        (
            "a_veeeeeeeeeeeeeeeeeeery_long_parenthesized_item"
        ),
    )
    # snapshot: unsorted-dunder-slots
    __slots__ = (
        "b",
        ((
            "c"
        )),
        "a"
    )
    # snapshot: unsorted-dunder-slots
    __slots__ = ("don't" "care" "about", "__slots__" "with", "concatenated" "strings")

```

```snapshot
error[RUF023]: `Klass5.__slots__` is not sorted
 --> src/mdtest_snippet.py:3:17
  |
3 |       __slots__ = (
  |  _________________^
4 | |         "look",
5 | |         (
6 | |             "a_veeeeeeeeeeeeeeeeeeery_long_parenthesized_item"
7 | |         ),
8 | |     )
  | |_____^
help: Apply a natural sort to `Klass5.__slots__`


error[RUF023]: `Klass5.__slots__` is not sorted
  --> src/mdtest_snippet.py:10:17
   |
10 |       __slots__ = (
   |  _________________^
11 | |         "b",
12 | |         ((
13 | |             "c"
14 | |         )),
15 | |         "a"
16 | |     )
   | |_____^
help: Apply a natural sort to `Klass5.__slots__`


error[RUF023]: `Klass5.__slots__` is not sorted
  --> src/mdtest_snippet.py:18:17
   |
18 |     __slots__ = ("don't" "care" "about", "__slots__" "with", "concatenated" "strings")
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Apply a natural sort to `Klass5.__slots__`
```

<!-- fmt:on -->

## Irregularly formatted slots

The unsafe fix sorts irregularly indented tuple and list entries while retaining their comments.

<!-- fmt:off -->

```py
class Klass4:
    # comment0
    # snapshot: unsorted-dunder-slots
    __slots__ = ("d", "a",  # comment1
            # comment2
            "f", "b",
                                            "strangely",  # comment3
                # comment4
        "formatted",
        # comment5
    )  # comment6
    # comment7

    # snapshot: unsorted-dunder-slots
    __slots__ = [  # comment0
        # comment1
        # comment2
        "dx", "cx", "bx", "ax"  # comment3
        # comment4
        # comment5
        # comment6
    ]  # comment7
```

```snapshot
error[RUF023]: `Klass4.__slots__` is not sorted
  --> src/mdtest_snippet.py:4:17
   |
 4 |       __slots__ = ("d", "a",  # comment1
   |  _________________^
 5 | |             # comment2
 6 | |             "f", "b",
 7 | |                                             "strangely",  # comment3
 8 | |                 # comment4
 9 | |         "formatted",
10 | |         # comment5
11 | |     )  # comment6
   | |_____^
help: Apply a natural sort to `Klass4.__slots__`
   |
3  |     # snapshot: unsorted-dunder-slots
   -     __slots__ = ("d", "a",  # comment1
   -             # comment2
   -             "f", "b",
   -                                             "strangely",  # comment3
   -                 # comment4
4  +     __slots__ = (
5  +         "a",
6  +         "b",
7  +         "d",  # comment1
8  +         # comment2
9  +         "f",
10 +         # comment4
11 |         "formatted",
12 +         "strangely",  # comment3
13 |         # comment5
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF023]: `Klass4.__slots__` is not sorted
  --> src/mdtest_snippet.py:15:17
   |
15 |       __slots__ = [  # comment0
   |  _________________^
16 | |         # comment1
17 | |         # comment2
18 | |         "dx", "cx", "bx", "ax"  # comment3
19 | |         # comment4
20 | |         # comment5
21 | |         # comment6
22 | |     ]  # comment7
   | |_____^
help: Apply a natural sort to `Klass4.__slots__`
   |
15 |     __slots__ = [  # comment0
16 +         "ax",
17 +         "bx",
18 +         "cx",
19 |         # comment1
20 |         # comment2
   -         "dx", "cx", "bx", "ax"  # comment3
21 +         "dx"  # comment3
22 |         # comment4
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->
