# `redefined-for-or-with-target` (`PLW2901`)

```toml
[lint]
select = ["PLW2901"]
```

## Augmented assignment

Ignore in-place update of a mutable type.

```py
for i in []:
    i += [1]

for i in []:
    i = [1]  # snapshot: redefined-for-or-with-target

for i in []:
    i |= {"a": 1}

for i in []:
    i = {"b": 2}  # snapshot: redefined-for-or-with-target

for i in []:
    i |= {1}

for i in []:
    i &= {1}

for i in []:
    i ^= {1}

for i in []:
    i -= {1}

for i in []:
    i = {1}  # snapshot: redefined-for-or-with-target

for i in []:
    i += (1,)  # snapshot: redefined-for-or-with-target

for i in []:
    i += "a"  # snapshot: redefined-for-or-with-target
```

```snapshot
error[PLW2901]: `for` loop variable `i` overwritten by assignment target
 --> src/mdtest_snippet.py:5:5
  |
5 |     i = [1]  # snapshot: redefined-for-or-with-target
  |     ^


error[PLW2901]: `for` loop variable `i` overwritten by assignment target
  --> src/mdtest_snippet.py:11:5
   |
11 |     i = {"b": 2}  # snapshot: redefined-for-or-with-target
   |     ^


error[PLW2901]: `for` loop variable `i` overwritten by assignment target
  --> src/mdtest_snippet.py:26:5
   |
26 |     i = {1}  # snapshot: redefined-for-or-with-target
   |     ^


error[PLW2901]: `for` loop variable `i` overwritten by assignment target
  --> src/mdtest_snippet.py:29:5
   |
29 |     i += (1,)  # snapshot: redefined-for-or-with-target
   |     ^


error[PLW2901]: `for` loop variable `i` overwritten by assignment target
  --> src/mdtest_snippet.py:32:5
   |
32 |     i += "a"  # snapshot: redefined-for-or-with-target
   |     ^
```

## Overwritten loop and context-manager targets

```toml
target-version = "py315"
lint.select = ["PLW2901"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

Ruff reports a nested `for` loop that overwrites its outer loop’s target.

```py
import typing
from typing import cast

for i in []:
    # snapshot: redefined-for-or-with-target
    for i in []:
        pass
```

```snapshot
error[PLW2901]: Outer `for` loop variable `i` overwritten by inner `for` loop target
 --> src/mdtest_snippet.py:6:9
  |
6 |     for i in []:
  |         ^
```

A loop target can overwrite a `with` binding.

```py
with None as i:
    # snapshot: redefined-for-or-with-target
    for i in []:
        pass
```

```snapshot
error[PLW2901]: `with` statement variable `i` overwritten by `for` loop target
  --> src/mdtest_snippet.py:10:9
   |
10 |     for i in []:
   |         ^
```

A `with` target can overwrite a loop binding.

```py
for i in []:
    # snapshot: redefined-for-or-with-target
    with None as i:
        pass
```

```snapshot
error[PLW2901]: `for` loop variable `i` overwritten by `with` statement target
  --> src/mdtest_snippet.py:14:18
   |
14 |     with None as i:
   |                  ^
```

Nested `with` statements can overwrite the same binding.

```py
with None as i:
    # snapshot: redefined-for-or-with-target
    with None as i:
        pass
```

```snapshot
error[PLW2901]: Outer `with` statement variable `i` overwritten by inner `with` statement target
  --> src/mdtest_snippet.py:18:18
   |
18 |     with None as i:
   |                  ^
```

Using a different target is accepted.

```py
for i in []:
    for j in []:
        pass

with None as i:
    with None as j:
        pass
```

The same check applies when the outer context manager is asynchronous; a different target remains
valid.

```py
async with None as i:
    # error: 18 [redefined-for-or-with-target] "Outer `with` statement variable `i` overwritten by inner `with` statement target"
    with None as i:
        pass

async with None as i:
    with None as j:
        pass
```

An asynchronous outer loop is checked too.

```py
async for i in []:
    # error: 9 [redefined-for-or-with-target] "Outer `for` loop variable `i` overwritten by inner `for` loop target"
    for i in []:
        pass
```

The lookup follows enclosing loops through several nesting levels, and reports each overwritten
target.

```py
for i in []:
    for j in []:
        # error: 13 [redefined-for-or-with-target] "Outer `for` loop variable `i` overwritten by inner `for` loop target"
        for i in []:
            pass

for i in []:
    for j in []:
        # error: 13 [redefined-for-or-with-target] "Outer `for` loop variable `i` overwritten by inner `for` loop target"
        for i in []:
            # error: 17 [redefined-for-or-with-target] "Outer `for` loop variable `j` overwritten by inner `for` loop target"
            for j in []:
                pass
```

Assignments, augmented assignments, and annotated assignments with a value can overwrite a loop
target. Casts and annotations without a value are accepted.

```py
for i in []:
    # ignore typing cast
    i = cast(int, i)
    i = typing.cast(int, i)
    # snapshot: redefined-for-or-with-target
    i = 5

for i in []:
    # snapshot: redefined-for-or-with-target
    i += 5

for i in []:
    # snapshot: redefined-for-or-with-target
    i: int = 5

for i in []:
    i: int
```

```snapshot
error[PLW2901]: `for` loop variable `i` overwritten by assignment target
  --> src/mdtest_snippet.py:57:5
   |
57 |     i = 5
   |     ^


error[PLW2901]: `for` loop variable `i` overwritten by assignment target
  --> src/mdtest_snippet.py:61:5
   |
61 |     i += 5
   |     ^


error[PLW2901]: `for` loop variable `i` overwritten by assignment target
  --> src/mdtest_snippet.py:65:5
   |
65 |     i: int = 5
   |     ^
```

Both asynchronous outer and inner loops are included.

```py
async for i in []:
    # error: 9 [redefined-for-or-with-target] "Outer `for` loop variable `i` overwritten by inner `for` loop target"
    for i in []:
        pass

for i in []:
    # snapshot: redefined-for-or-with-target
    async for i in []:
        pass
```

```snapshot
error[PLW2901]: Outer `for` loop variable `i` overwritten by inner `for` loop target
  --> src/mdtest_snippet.py:76:15
   |
76 |     async for i in []:
   |               ^
```

Destructuring targets are checked individually, including multiple overwritten names in a single
inner loop.

```py
for i, j in enumerate([]):
    # error: 9 [redefined-for-or-with-target] "Outer `for` loop variable `i` overwritten by inner `for` loop target"
    for i in []:
        pass

for i in []:
    # error: 9 [redefined-for-or-with-target] "Outer `for` loop variable `i` overwritten by inner `for` loop target"
    for i, j in enumerate([]):
        pass

for i, (j, k) in []:
    # snapshot: redefined-for-or-with-target
    # snapshot: redefined-for-or-with-target
    for i, j in enumerate([]):
        pass
```

```snapshot
error[PLW2901]: Outer `for` loop variable `i` overwritten by inner `for` loop target
  --> src/mdtest_snippet.py:91:9
   |
91 |     for i, j in enumerate([]):
   |         ^


error[PLW2901]: Outer `for` loop variable `j` overwritten by inner `for` loop target
  --> src/mdtest_snippet.py:91:12
   |
91 |     for i, j in enumerate([]):
   |            ^
```

A loop’s `else` suite is outside the loop body, and dummy target names are ignored.

```py
for i in []:
    pass
else:
    for i in []:
        pass

for _ in []:
    for _ in []:
        pass
```

A starred destructuring target can be overwritten too.

```py
for i, *j in []:
    # snapshot: redefined-for-or-with-target
    for j in []:
        pass
```

```snapshot
error[PLW2901]: Outer `for` loop variable `j` overwritten by inner `for` loop target
   --> src/mdtest_snippet.py:104:9
    |
104 |     for j in []:
    |         ^
```

A function or class body starts a new scope. Within that scope, its own loop targets are still
checked.

```py
for i in []:

    def f():
        i = 2


for i in []:

    class A:
        i = 2


for i in []:

    def f():
        for i in []:
            # snapshot: redefined-for-or-with-target
            i = 2


for i in []:

    class A:
        for i in []:
            # error: 17 [redefined-for-or-with-target] "Outer `for` loop variable `i` overwritten by inner `for` loop target"
            for i in []:
                pass
```

```snapshot
error[PLW2901]: `for` loop variable `i` overwritten by assignment target
   --> src/mdtest_snippet.py:123:13
    |
123 |             i = 2
    |             ^
```

Using a name inside a different subscript or attribute target does not overwrite the name itself.

```py
for i in []:
    a[i] = 2
    i[a] = 2

for i in []:
    a.i = 2
    i.a = 2
```

An identical subscript target is reported, while a different index is accepted.

```py
for a[0] in []:
    # snapshot: redefined-for-or-with-target
    a[0] = 2
    a[1] = 2
```

```snapshot
error[PLW2901]: `for` loop variable `a[0]` overwritten by assignment target
   --> src/mdtest_snippet.py:142:5
    |
142 |     a[0] = 2
    |     ^^^^
```

The diagnostic retains the spelling of a subscript target.

<!-- fmt:off -->

```py
for a['i'] in []:
    # snapshot: redefined-for-or-with-target
    a['i'] = 2
    a['j'] = 2
```

<!-- fmt:on -->

```snapshot
error[PLW2901]: `for` loop variable `a['i']` overwritten by assignment target
   --> src/mdtest_snippet.py:146:5
    |
146 |     a['i'] = 2
    |     ^^^^^^
```

Attribute targets are compared structurally, including nested attributes.

```py
for a.i in []:
    # snapshot: redefined-for-or-with-target
    a.i = 2
    a.j = 2

for a.i.j in []:
    # snapshot: redefined-for-or-with-target
    a.i.j = 2
    a.j.i = 2
```

```snapshot
error[PLW2901]: `for` loop variable `a.i` overwritten by assignment target
   --> src/mdtest_snippet.py:150:5
    |
150 |     a.i = 2
    |     ^^^


error[PLW2901]: `for` loop variable `a.i.j` overwritten by assignment target
   --> src/mdtest_snippet.py:155:5
    |
155 |     a.i.j = 2
    |     ^^^^^
```

Spacing inside an attribute access does not change which target is overwritten.

<!-- fmt:off -->

```py
for a.i in []:
    # snapshot: redefined-for-or-with-target
    a. i = 2
for a. i in []:
    # snapshot: redefined-for-or-with-target
    a.i = 2

```

```snapshot
error[PLW2901]: `for` loop variable `a.i` overwritten by assignment target
   --> src/mdtest_snippet.py:159:5
    |
159 |     a. i = 2
    |     ^^^^


error[PLW2901]: `for` loop variable `a.i` overwritten by assignment target
   --> src/mdtest_snippet.py:162:5
    |
162 |     a.i = 2
    |     ^^^
```

<!-- fmt:on -->
