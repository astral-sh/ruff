# `type-none-comparison` (`FURB169`)

```toml
target-version = "py315"
lint.select = ["FURB169"]
```

## Compare the object with None

Comparing `type(value)` with `type(None)` can use `value is None` or `value is not None`. Either
comparison order and a comparison of `type(None)` with itself are handled.

```py
foo = None


# snapshot: type-none-comparison
type(foo) is type(None)

# snapshot: type-none-comparison
type(None) is type(foo)

# snapshot: type-none-comparison
type(None) is type(None)

# snapshot: type-none-comparison
type(foo) is not type(None)

# snapshot: type-none-comparison
type(None) is not type(foo)

# snapshot: type-none-comparison
type(None) is not type(None)
```

```snapshot
error[FURB169]: When checking against `None`, use `is` instead of comparison with `type(None)`
 --> src/mdtest_snippet.py:5:1
  |
5 | type(foo) is type(None)
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is None`
  |
4 | # snapshot: type-none-comparison
  - type(foo) is type(None)
5 + foo is None
6 |
  |


error[FURB169]: When checking against `None`, use `is` instead of comparison with `type(None)`
 --> src/mdtest_snippet.py:8:1
  |
8 | type(None) is type(foo)
  | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is None`
  |
7 | # snapshot: type-none-comparison
  - type(None) is type(foo)
8 + foo is None
9 |
  |


error[FURB169]: When checking against `None`, use `is` instead of comparison with `type(None)`
  --> src/mdtest_snippet.py:11:1
   |
11 | type(None) is type(None)
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is None`
   |
10 | # snapshot: type-none-comparison
   - type(None) is type(None)
11 + None is None
12 |
   |


error[FURB169]: When checking against `None`, use `is not` instead of comparison with `type(None)`
  --> src/mdtest_snippet.py:14:1
   |
14 | type(foo) is not type(None)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is not None`
   |
13 | # snapshot: type-none-comparison
   - type(foo) is not type(None)
14 + foo is not None
15 |
   |


error[FURB169]: When checking against `None`, use `is not` instead of comparison with `type(None)`
  --> src/mdtest_snippet.py:17:1
   |
17 | type(None) is not type(foo)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is not None`
   |
16 | # snapshot: type-none-comparison
   - type(None) is not type(foo)
17 + foo is not None
18 |
   |


error[FURB169]: When checking against `None`, use `is not` instead of comparison with `type(None)`
  --> src/mdtest_snippet.py:20:1
   |
20 | type(None) is not type(None)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is not None`
   |
19 | # snapshot: type-none-comparison
   - type(None) is not type(None)
20 + None is not None
21 | # snapshot: type-none-comparison
   |
```

Equality and inequality operators are normalized to the corresponding identity operator.

```py
# snapshot: type-none-comparison
type(foo) == type(None)

# snapshot: type-none-comparison
type(None) == type(foo)

# error: [type-none-comparison] "When checking against `None`, use `is` instead of comparison with `type(None)`"
type(None) == type(None)

# snapshot: type-none-comparison
type(foo) != type(None)

# snapshot: type-none-comparison
type(None) != type(foo)

# error: [type-none-comparison] "When checking against `None`, use `is not` instead of comparison with `type(None)`"
type(None) != type(None)
```

```snapshot
error[FURB169]: When checking against `None`, use `is` instead of comparison with `type(None)`
  --> src/mdtest_snippet.py:22:1
   |
22 | type(foo) == type(None)
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is None`
   |
21 | # snapshot: type-none-comparison
   - type(foo) == type(None)
22 + foo is None
23 |
   |


error[FURB169]: When checking against `None`, use `is` instead of comparison with `type(None)`
  --> src/mdtest_snippet.py:25:1
   |
25 | type(None) == type(foo)
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is None`
   |
24 | # snapshot: type-none-comparison
   - type(None) == type(foo)
25 + foo is None
26 |
   |


error[FURB169]: When checking against `None`, use `is not` instead of comparison with `type(None)`
  --> src/mdtest_snippet.py:31:1
   |
31 | type(foo) != type(None)
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is not None`
   |
30 | # snapshot: type-none-comparison
   - type(foo) != type(None)
31 + foo is not None
32 |
   |


error[FURB169]: When checking against `None`, use `is not` instead of comparison with `type(None)`
  --> src/mdtest_snippet.py:34:1
   |
34 | type(None) != type(foo)
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is not None`
   |
33 | # snapshot: type-none-comparison
   - type(None) != type(foo)
34 + foo is not None
35 |
   |
```

Attribute receivers, assignment expressions, and generator expressions are preserved. Removing a
comment from inside the original expression makes the fix unsafe.

<!-- fmt:off -->

```py
# snapshot: type-none-comparison
type(a.b) is type(None)

# snapshot: type-none-comparison
type(
    a(
        # Comment
    )
) != type(None)

# snapshot: type-none-comparison
type(
    a := 1
) == type(None)

# snapshot: type-none-comparison
type(
    a for a in range(0)
) is not type(None)

```

<!-- fmt:on -->

```snapshot
error[FURB169]: When checking against `None`, use `is` instead of comparison with `type(None)`
  --> src/mdtest_snippet.py:39:1
   |
39 | type(a.b) is type(None)
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `is None`
   |
38 | # snapshot: type-none-comparison
   - type(a.b) is type(None)
39 + a.b is None
40 |
   |


error[FURB169]: When checking against `None`, use `is not` instead of comparison with `type(None)`
  --> src/mdtest_snippet.py:42:1
   |
42 | / type(
43 | |     a(
44 | |         # Comment
45 | |     )
46 | | ) != type(None)
   | |_______________^
help: Replace with `is not None`
   |
41 | # snapshot: type-none-comparison
   - type(
   -     a(
   -         # Comment
   -     )
   - ) != type(None)
42 + a() is not None
43 |
   |
note: This is an unsafe fix and may change runtime behavior


error[FURB169]: When checking against `None`, use `is` instead of comparison with `type(None)`
  --> src/mdtest_snippet.py:49:1
   |
49 | / type(
50 | |     a := 1
51 | | ) == type(None)
   | |_______________^
help: Replace with `is None`
   |
48 | # snapshot: type-none-comparison
   - type(
   -     a := 1
   - ) == type(None)
49 + (a := 1) is None
50 |
   |


error[FURB169]: When checking against `None`, use `is not` instead of comparison with `type(None)`
  --> src/mdtest_snippet.py:54:1
   |
54 | / type(
55 | |     a for a in range(0)
56 | | ) is not type(None)
   | |___________________^
help: Replace with `is not None`
   |
53 | # snapshot: type-none-comparison
   - type(
   -     a for a in range(0)
   - ) is not type(None)
54 + (a for a in range(0)) is not None
55 |
   |
```

Direct comparisons with `None`, comparisons where only one side is a type call, and unsupported
comparison operators are not reported.

```py
foo is None

foo is not None

None is foo

None is not foo

None is None

None is not None

foo is type(None)

type(foo) is None

type(None) is None

foo is not type(None)

type(foo) is not None

type(None) is not None

foo == type(None)

type(foo) == None

type(None) == None

foo != type(None)

type(foo) != None

type(None) != None

type(foo) > type(None)
```
