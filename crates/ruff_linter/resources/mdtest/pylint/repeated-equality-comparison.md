# `repeated-equality-comparison` (`PLR1714`)

```toml
target-version = "py315"
lint.select = ["PLR1714"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Merging repeated comparisons

Repeated equality tests joined by `or` can become an `in` test. Inequality tests joined by `and` can
become `not in`. Ruff marks these fixes unsafe.

```py
# snapshot: repeated-equality-comparison
foo == "a" or foo == "b"

# snapshot: repeated-equality-comparison
foo != "a" and foo != "b"

# snapshot: repeated-equality-comparison
foo == "a" or foo == "b" or foo == "c"

# snapshot: repeated-equality-comparison
foo != "a" and foo != "b" and foo != "c"
```

```snapshot
error[PLR1714]: Consider merging multiple comparisons: `foo in {"a", "b"}`.
 --> src/mdtest_snippet.py:2:1
  |
2 | foo == "a" or foo == "b"
  | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
  |
1 | # snapshot: repeated-equality-comparison
  - foo == "a" or foo == "b"
2 + foo in {"a", "b"}
3 |
  |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo not in {"a", "b"}`.
 --> src/mdtest_snippet.py:5:1
  |
5 | foo != "a" and foo != "b"
  | ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
  |
4 | # snapshot: repeated-equality-comparison
  - foo != "a" and foo != "b"
5 + foo not in {"a", "b"}
6 |
  |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo in {"a", "b", "c"}`.
 --> src/mdtest_snippet.py:8:1
  |
8 | foo == "a" or foo == "b" or foo == "c"
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
  |
7 | # snapshot: repeated-equality-comparison
  - foo == "a" or foo == "b" or foo == "c"
8 + foo in {"a", "b", "c"}
9 |
  |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo not in {"a", "b", "c"}`.
  --> src/mdtest_snippet.py:11:1
   |
11 | foo != "a" and foo != "b" and foo != "c"
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
10 | # snapshot: repeated-equality-comparison
   - foo != "a" and foo != "b" and foo != "c"
11 + foo not in {"a", "b", "c"}
12 | # snapshot: repeated-equality-comparison
   |
note: This is an unsafe fix and may change runtime behavior
```

Comparisons in either operand order are recognized. When compared values may not be hashable, Ruff
uses a tuple and suggests a set if appropriate.

```py
# snapshot: repeated-equality-comparison
foo == a or foo == "b" or foo == 3  # Mixed types.

# snapshot: repeated-equality-comparison
"a" == foo or "b" == foo or "c" == foo

# snapshot: repeated-equality-comparison
"a" != foo and "b" != foo and "c" != foo

# snapshot: repeated-equality-comparison
"a" == foo or foo == "b" or "c" == foo

# snapshot: repeated-equality-comparison
foo == bar or baz == foo or qux == foo
```

```snapshot
error[PLR1714]: Consider merging multiple comparisons: `foo in (a, "b", 3)`. Use a `set` if the elements are hashable.
  --> src/mdtest_snippet.py:13:1
   |
13 | foo == a or foo == "b" or foo == 3  # Mixed types.
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
12 | # snapshot: repeated-equality-comparison
   - foo == a or foo == "b" or foo == 3  # Mixed types.
13 + foo in (a, "b", 3)  # Mixed types.
14 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo in {"a", "b", "c"}`.
  --> src/mdtest_snippet.py:16:1
   |
16 | "a" == foo or "b" == foo or "c" == foo
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
15 | # snapshot: repeated-equality-comparison
   - "a" == foo or "b" == foo or "c" == foo
16 + foo in {"a", "b", "c"}
17 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo not in {"a", "b", "c"}`.
  --> src/mdtest_snippet.py:19:1
   |
19 | "a" != foo and "b" != foo and "c" != foo
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
18 | # snapshot: repeated-equality-comparison
   - "a" != foo and "b" != foo and "c" != foo
19 + foo not in {"a", "b", "c"}
20 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo in {"a", "b", "c"}`.
  --> src/mdtest_snippet.py:22:1
   |
22 | "a" == foo or foo == "b" or "c" == foo
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
21 | # snapshot: repeated-equality-comparison
   - "a" == foo or foo == "b" or "c" == foo
22 + foo in {"a", "b", "c"}
23 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo in (bar, baz, qux)`. Use a `set` if the elements are hashable.
  --> src/mdtest_snippet.py:25:1
   |
25 | foo == bar or baz == foo or qux == foo
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
24 | # snapshot: repeated-equality-comparison
   - foo == bar or baz == foo or qux == foo
25 + foo in (bar, baz, qux)
26 | # snapshot: repeated-equality-comparison
   |
note: This is an unsafe fix and may change runtime behavior
```

Ruff can identify different repeated targets in the same expression and can merge comparisons of the
same attribute.

```py
# snapshot: repeated-equality-comparison
foo == "a" or "b" == foo or foo == "c"

# snapshot: repeated-equality-comparison
foo != "a" and "b" != foo and foo != "c"

# snapshot: repeated-equality-comparison
# snapshot: repeated-equality-comparison
foo == "a" or foo == "b" or "c" == bar or "d" == bar  # Multiple targets

# snapshot: repeated-equality-comparison
foo.bar == "a" or foo.bar == "b"  # Attributes.
```

```snapshot
error[PLR1714]: Consider merging multiple comparisons: `foo in {"a", "b", "c"}`.
  --> src/mdtest_snippet.py:27:1
   |
27 | foo == "a" or "b" == foo or foo == "c"
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
26 | # snapshot: repeated-equality-comparison
   - foo == "a" or "b" == foo or foo == "c"
27 + foo in {"a", "b", "c"}
28 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo not in {"a", "b", "c"}`.
  --> src/mdtest_snippet.py:30:1
   |
30 | foo != "a" and "b" != foo and foo != "c"
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
29 | # snapshot: repeated-equality-comparison
   - foo != "a" and "b" != foo and foo != "c"
30 + foo not in {"a", "b", "c"}
31 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `bar in {"c", "d"}`.
  --> src/mdtest_snippet.py:34:1
   |
34 | foo == "a" or foo == "b" or "c" == bar or "d" == bar  # Multiple targets
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
33 | # snapshot: repeated-equality-comparison
   - foo == "a" or foo == "b" or "c" == bar or "d" == bar  # Multiple targets
34 + foo == "a" or foo == "b" or bar in {"c", "d"}  # Multiple targets
35 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo in {"a", "b"}`.
  --> src/mdtest_snippet.py:34:1
   |
34 | foo == "a" or foo == "b" or "c" == bar or "d" == bar  # Multiple targets
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
33 | # snapshot: repeated-equality-comparison
   - foo == "a" or foo == "b" or "c" == bar or "d" == bar  # Multiple targets
34 + foo in {"a", "b"} or "c" == bar or "d" == bar  # Multiple targets
35 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo.bar in {"a", "b"}`.
  --> src/mdtest_snippet.py:37:1
   |
37 | foo.bar == "a" or foo.bar == "b"  # Attributes.
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
36 | # snapshot: repeated-equality-comparison
   - foo.bar == "a" or foo.bar == "b"  # Attributes.
37 + foo.bar in {"a", "b"}  # Attributes.
38 | foo == "a" and foo == "b" and foo == "c"  # `and` mixed with `==`.
   |
note: This is an unsafe fix and may change runtime behavior
```

Mixed operators, calls, subscripts, chained comparisons, self-comparisons, and existing membership
tests are not merged.

```py
foo == "a" and foo == "b" and foo == "c"  # `and` mixed with `==`.

foo != "a" or foo != "b" or foo != "c"  # `or` mixed with `!=`.

foo == a or foo == b() or foo == c  # Call expression.

foo != a or foo() != b or foo != c  # Call expression.

foo in {"a", "b", "c"}  # Uses membership test already.

foo not in {"a", "b", "c"}  # Uses membership test already.

foo == "a"  # Single comparison.

foo != "a"  # Single comparison.

foo == "a" == "b" or foo == "c"  # Multiple comparisons.

foo == bar == "b" or foo == "c"  # Multiple comparisons.

foo == foo or foo == bar  # Self-comparison.

foo[0] == "a" or foo[0] == "b"  # Subscripts.

foo() == "a" or foo() == "b"  # Calls.
```

Comparisons of `sys.platform` are not merged. With nested or mixed boolean operators, only the
compatible subexpressions are reported.

```py
import sys

sys.platform == "win32" or sys.platform == "emscripten"  # sys attributes

foo == "a" or "c" == bar or foo == "b" or "d" == bar  # Multiple targets

# snapshot: repeated-equality-comparison
foo == "a" or ("c" == bar or "d" == bar) or foo == "b"  # Multiple targets

# snapshot: repeated-equality-comparison
# snapshot: repeated-equality-comparison
foo == "a" or foo == "b" or "c" != bar and "d" != bar  # Multiple targets

# snapshot: repeated-equality-comparison
foo == "a" or ("c" != bar and "d" != bar) or foo == "b"  # Multiple targets

foo == "a" and "c" != bar or foo == "b" and "d" != bar  # Multiple targets
```

```snapshot
error[PLR1714]: Consider merging multiple comparisons: `bar in {"c", "d"}`.
  --> src/mdtest_snippet.py:70:16
   |
70 | foo == "a" or ("c" == bar or "d" == bar) or foo == "b"  # Multiple targets
   |                ^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
69 | # snapshot: repeated-equality-comparison
   - foo == "a" or ("c" == bar or "d" == bar) or foo == "b"  # Multiple targets
70 + foo == "a" or (bar in {"c", "d"}) or foo == "b"  # Multiple targets
71 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo in {"a", "b"}`.
  --> src/mdtest_snippet.py:74:1
   |
74 | foo == "a" or foo == "b" or "c" != bar and "d" != bar  # Multiple targets
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
73 | # snapshot: repeated-equality-comparison
   - foo == "a" or foo == "b" or "c" != bar and "d" != bar  # Multiple targets
74 + foo in {"a", "b"} or "c" != bar and "d" != bar  # Multiple targets
75 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `bar not in {"c", "d"}`.
  --> src/mdtest_snippet.py:74:29
   |
74 | foo == "a" or foo == "b" or "c" != bar and "d" != bar  # Multiple targets
   |                             ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
73 | # snapshot: repeated-equality-comparison
   - foo == "a" or foo == "b" or "c" != bar and "d" != bar  # Multiple targets
74 + foo == "a" or foo == "b" or bar not in {"c", "d"}  # Multiple targets
75 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `bar not in {"c", "d"}`.
  --> src/mdtest_snippet.py:77:16
   |
77 | foo == "a" or ("c" != bar and "d" != bar) or foo == "b"  # Multiple targets
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
76 | # snapshot: repeated-equality-comparison
   - foo == "a" or ("c" != bar and "d" != bar) or foo == "b"  # Multiple targets
77 + foo == "a" or (bar not in {"c", "d"}) or foo == "b"  # Multiple targets
78 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Distinct literal spellings remain in the suggested set even when Python compares their values equal.
A wholly repeated comparison is not reported, but a longer sequence with another distinct value can
be merged.

```py
# snapshot: repeated-equality-comparison
foo == 1 or foo == True  # Different types, same hashed value

# snapshot: repeated-equality-comparison
foo == 1 or foo == 1.0  # Different types, same hashed value

# snapshot: repeated-equality-comparison
foo == False or foo == 0  # Different types, same hashed value

# snapshot: repeated-equality-comparison
foo == 0.0 or foo == 0j  # Different types, same hashed value

foo == "bar" or foo == "bar"  # All members identical

# snapshot: repeated-equality-comparison
foo == "bar" or foo == "bar" or foo == "buzz"  # All but one members identical
```

```snapshot
error[PLR1714]: Consider merging multiple comparisons: `foo in {1, True}`.
  --> src/mdtest_snippet.py:81:1
   |
81 | foo == 1 or foo == True  # Different types, same hashed value
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
80 | # snapshot: repeated-equality-comparison
   - foo == 1 or foo == True  # Different types, same hashed value
81 + foo in {1, True}  # Different types, same hashed value
82 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo in {1, 1.0}`.
  --> src/mdtest_snippet.py:84:1
   |
84 | foo == 1 or foo == 1.0  # Different types, same hashed value
   | ^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
83 | # snapshot: repeated-equality-comparison
   - foo == 1 or foo == 1.0  # Different types, same hashed value
84 + foo in {1, 1.0}  # Different types, same hashed value
85 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo in {False, 0}`.
  --> src/mdtest_snippet.py:87:1
   |
87 | foo == False or foo == 0  # Different types, same hashed value
   | ^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
86 | # snapshot: repeated-equality-comparison
   - foo == False or foo == 0  # Different types, same hashed value
87 + foo in {False, 0}  # Different types, same hashed value
88 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo in {0.0, 0j}`.
  --> src/mdtest_snippet.py:90:1
   |
90 | foo == 0.0 or foo == 0j  # Different types, same hashed value
   | ^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
89 | # snapshot: repeated-equality-comparison
   - foo == 0.0 or foo == 0j  # Different types, same hashed value
90 + foo in {0.0, 0j}  # Different types, same hashed value
91 |
   |
note: This is an unsafe fix and may change runtime behavior


error[PLR1714]: Consider merging multiple comparisons: `foo in {"bar", "bar", "buzz"}`.
  --> src/mdtest_snippet.py:95:1
   |
95 | foo == "bar" or foo == "bar" or foo == "buzz"  # All but one members identical
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Merge multiple comparisons
   |
94 | # snapshot: repeated-equality-comparison
   - foo == "bar" or foo == "bar" or foo == "buzz"  # All but one members identical
95 + foo in {"bar", "bar", "buzz"}  # All but one members identical
   |
note: This is an unsafe fix and may change runtime behavior
```
