# `reuse-of-groupby-generator` (`B031`)

```toml
target-version = "py315"
lint.select = ["B031"]
```

## Reusing a group iterator

The group iterator returned by `itertools.groupby` is consumed as it is read. Passing it
repeatedly, or passing it inside a nested loop, can leave later consumers with no items.

```py
import itertools
from itertools import groupby

shoppers = ["Jane", "Joe", "Sarah"]
items = [
    ("lettuce", "greens"),
    ("tomatoes", "greens"),
    ("cucumber", "greens"),
    ("chicken breast", "meats & fish"),
    ("salmon", "meats & fish"),
    ("ice cream", "frozen items"),
]

carts = {shopper: [] for shopper in shoppers}


def collect_shop_items(shopper, items):
    # Imagine this an expensive database query or calculation that is
    # advantageous to batch.
    carts[shopper] += items
```

```py
# Invoking the `groupby` function directly
for _section, section_items in groupby(items, key=lambda p: p[1]):
    for shopper in shoppers:
        shopper = shopper.title()
        # snapshot: reuse-of-groupby-generator
        collect_shop_items(shopper, section_items)
    # We're outside the nested loop and used the group again.
    # snapshot: reuse-of-groupby-generator
    collect_shop_items(shopper, section_items)

for _section, section_items in groupby(items, key=lambda p: p[1]):
    collect_shop_items("Jane", section_items)
    # snapshot: reuse-of-groupby-generator
    collect_shop_items("Joe", section_items)
```

```snapshot
error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
  --> src/mdtest_snippet.py:26:37
   |
26 |         collect_shop_items(shopper, section_items)
   |                                     ^^^^^^^^^^^^^


error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
  --> src/mdtest_snippet.py:29:33
   |
29 |     collect_shop_items(shopper, section_items)
   |                                 ^^^^^^^^^^^^^


error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
  --> src/mdtest_snippet.py:34:31
   |
34 |     collect_shop_items("Joe", section_items)
   |                               ^^^^^^^^^^^^^
```

Reuse can occur in a `while` loop or in a comprehension. Iterating over the group once is allowed,
but beginning a second iteration is reported.

```py
# Make sure to detect in other loop constructs as well - `while` loop
for _section, section_items in groupby(items, key=lambda p: p[1]):
    countdown = 3
    while countdown > 0:
        # error: [reuse-of-groupby-generator] "Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage"
        collect_shop_items(shopper, section_items)
        countdown -= 1

# Make sure to detect in other loop constructs as well - `list` comprehension
collection = []
for _section, section_items in groupby(items, key=lambda p: p[1]):
    # snapshot: reuse-of-groupby-generator
    collection.append([list(section_items) for _ in range(3)])

unique_items = set()
another_set = set()
for _section, section_items in groupby(items, key=lambda p: p[1]):
    # For nested loops, it should not flag the usage of the name
    for item in section_items:
        unique_items.add(item)

    # But it should be detected when used again
    # snapshot: reuse-of-groupby-generator
    for item in section_items:
        another_set.add(item)
```

```snapshot
error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
  --> src/mdtest_snippet.py:47:29
   |
47 |     collection.append([list(section_items) for _ in range(3)])
   |                             ^^^^^^^^^^^^^


error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
  --> src/mdtest_snippet.py:58:17
   |
58 |     for item in section_items:
   |                 ^^^^^^^^^^^^^
```

Rebinding the group name replaces the tracked iterator. A single use is not a reuse.

```py
for _section, section_items in groupby(items, key=lambda p: p[1]):
    # Variable has been overridden, skip checking
    section_items = list(unique_items)
    collect_shop_items("Jane", section_items)
    collect_shop_items("Jane", section_items)

for _section, section_items in groupby(items, key=lambda p: p[1]):
    # Variable has been overridden, skip checking
    # Not a realistic situation, just for testing purpose
    (section_items := list(unique_items))
    collect_shop_items("Jane", section_items)
    collect_shop_items("Jane", section_items)

for _section, section_items in groupby(items, key=lambda p: p[1]):
    # This is ok
    collect_shop_items("Jane", section_items)
```

Qualified `itertools.groupby` calls are tracked too, including use inside comprehensions.
Shadowing the group name with a comprehension target prevents the outer group from being read
there.

```py
# Invocation via the `itertools` module
for _section, section_items in itertools.groupby(items, key=lambda p: p[1]):
    for shopper in shoppers:
        # error: [reuse-of-groupby-generator] "Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage"
        collect_shop_items(shopper, section_items)

for _section, section_items in itertools.groupby(items, key=lambda p: p[1]):
    # snapshot: reuse-of-groupby-generator
    _ = [collect_shop_items(shopper, section_items) for shopper in shoppers]

for _section, section_items in itertools.groupby(items, key=lambda p: p[1]):
    # The variable is overridden, skip checking.
    _ = [_ for section_items in range(3)]
    _ = [collect_shop_items(shopper, section_items) for shopper in shoppers]

for _section, section_items in itertools.groupby(items, key=lambda p: p[1]):
    _ = [item for item in section_items]

for _section, section_items in itertools.groupby(items, key=lambda p: p[1]):
    # The iterator is being used for the second time.
    # snapshot: reuse-of-groupby-generator
    _ = [(item1, item2) for item1 in section_items for item2 in section_items]
```

```snapshot
error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
  --> src/mdtest_snippet.py:84:38
   |
84 |     _ = [collect_shop_items(shopper, section_items) for shopper in shoppers]
   |                                      ^^^^^^^^^^^^^


error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
  --> src/mdtest_snippet.py:97:65
   |
97 |     _ = [(item1, item2) for item1 in section_items for item2 in section_items]
   |                                                                 ^^^^^^^^^^^^^
```

Mutually exclusive branches may each consume the group once. A second consumption along one
branch, or after a conditional that may already have consumed it, is reported.

```py
for _section, section_items in itertools.groupby(items, key=lambda p: p[1]):
    if _section == "greens":
        collect_shop_items(shopper, section_items)
    else:
        collect_shop_items(shopper, section_items)
        # snapshot: reuse-of-groupby-generator
        collect_shop_items(shopper, section_items)

for _section, section_items in itertools.groupby(items, key=lambda p: p[1]):
    # Mutually exclusive branches shouldn't trigger the warning
    if _section == "greens":
        collect_shop_items(shopper, section_items)
        if _section == "greens":
            # error: [reuse-of-groupby-generator] "Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage"
            collect_shop_items(shopper, section_items)
        elif _section == "frozen items":
            # error: [reuse-of-groupby-generator] "Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage"
            collect_shop_items(shopper, section_items)
        else:
            # error: [reuse-of-groupby-generator] "Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage"
            collect_shop_items(shopper, section_items)
        # error: [reuse-of-groupby-generator] "Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage"
        collect_shop_items(shopper, section_items)
    elif _section == "frozen items":
        # Mix `match` and `if` statements
        match shopper:
            case "Jane":
                collect_shop_items(shopper, section_items)
                if _section == "fourth":
                    # snapshot: reuse-of-groupby-generator
                    collect_shop_items(shopper, section_items)
            case _:
                collect_shop_items(shopper, section_items)
    else:
        collect_shop_items(shopper, section_items)
    # Now, it should detect
    # error: [reuse-of-groupby-generator] "Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage"
    collect_shop_items(shopper, section_items)
```

```snapshot
error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
   --> src/mdtest_snippet.py:104:37
    |
104 |         collect_shop_items(shopper, section_items)
    |                                     ^^^^^^^^^^^^^


error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
   --> src/mdtest_snippet.py:128:49
    |
128 |                     collect_shop_items(shopper, section_items)
    |                                                 ^^^^^^^^^^^^^
```

The same path-sensitive check applies to nested `match` statements and consumption after the
match.

```py
for _section, section_items in itertools.groupby(items, key=lambda p: p[1]):
    # Mutually exclusive branches shouldn't trigger the warning
    match _section:
        case "greens":
            collect_shop_items(shopper, section_items)
            match shopper:
                case "Jane":
                    # snapshot: reuse-of-groupby-generator
                    collect_shop_items(shopper, section_items)
                case _:
                    # error: [reuse-of-groupby-generator] "Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage"
                    collect_shop_items(shopper, section_items)
        case "frozen items":
            collect_shop_items(shopper, section_items)
            # error: [reuse-of-groupby-generator] "Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage"
            collect_shop_items(shopper, section_items)
        case _:
            collect_shop_items(shopper, section_items)
    # Now, it should detect
    # snapshot: reuse-of-groupby-generator
    collect_shop_items(shopper, section_items)
```

```snapshot
error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
   --> src/mdtest_snippet.py:144:49
    |
144 |                     collect_shop_items(shopper, section_items)
    |                                                 ^^^^^^^^^^^^^


error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
   --> src/mdtest_snippet.py:156:33
    |
156 |     collect_shop_items(shopper, section_items)
    |                                 ^^^^^^^^^^^^^
```

Indexing the groupby result without unpacking its group remains unreported here. Independent
conditional branches and more complicated unpacking patterns are also handled without a warning or
crash.

```py
for group in groupby(items, key=lambda p: p[1]):
    # This is bad, but not detected currently
    collect_shop_items("Jane", group[1])
    collect_shop_items("Joe", group[1])


# https://github.com/astral-sh/ruff/issues/4050
for _section, section_items in itertools.groupby(items, key=lambda p: p[1]):
    if _section == "greens":
        for item in section_items:
            collect_shop_items(shopper, item)
    elif _section == "frozen items":
        _ = [item for item in section_items]
    else:
        collect_shop_items(shopper, section_items)

#  Make sure we ignore - but don't fail on more complicated invocations
for _key, (_value1, _value2) in groupby(
    [("a", (1, 2)), ("b", (3, 4)), ("a", (5, 6))], key=lambda p: p[1]
):
    collect_shop_items("Jane", group[1])
    collect_shop_items("Joe", group[1])

#  Make sure we ignore - but don't fail on more complicated invocations
for (_key1, _key2), (_value1, _value2) in groupby(
    [(("a", "a"), (1, 2)), (("b", "b"), (3, 4)), (("a", "a"), (5, 6))],
    key=lambda p: p[1],
):
    collect_shop_items("Jane", group[1])
    collect_shop_items("Joe", group[1])
```

A `continue`, `break` or `return` ends the path before its later use. Reusing the iterator before
returning, or along a different branch that can reach the later use, is still reported.

```py
# Shouldn't trigger the warning when there is a continue, break statement.
for _section, section_items in groupby(items, key=lambda p: p[1]):
    if _section == "greens":
        collect_shop_items(shopper, section_items)
        continue
    elif _section == "frozen items":
        collect_shop_items(shopper, section_items)
        break
    collect_shop_items(shopper, section_items)


# Shouldn't trigger the warning when there is a return statement.
def foo():
    for _section, section_items in groupby(items, key=lambda p: p[1]):
        if _section == "greens":
            collect_shop_items(shopper, section_items)
            return
        elif _section == "frozen items":
            return section_items
        collect_shop_items(shopper, section_items)


# Should trigger the warning for duplicate access, even if is a return statement after.
def foo():
    from itertools import groupby

    for _section, section_items in groupby(items, key=lambda p: p[1]):
        if _section == "greens":
            collect_shop_items(shopper, section_items)
            # snapshot: reuse-of-groupby-generator
            collect_shop_items(shopper, section_items)
            return


# Should trigger the warning for duplicate access, even if is a return in another branch.
def foo():
    from itertools import groupby

    for _section, section_items in groupby(items, key=lambda p: p[1]):
        if _section == "greens":
            collect_shop_items(shopper, section_items)
            return
        elif _section == "frozen items":
            collect_shop_items(shopper, section_items)
            # error: [reuse-of-groupby-generator] "Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage"
            collect_shop_items(shopper, section_items)


# Should trigger, since only one branch has a return statement.
def foo():
    from itertools import groupby

    for _section, section_items in groupby(items, key=lambda p: p[1]):
        if _section == "greens":
            collect_shop_items(shopper, section_items)
            return
        elif _section == "frozen items":
            collect_shop_items(shopper, section_items)
        # error: [reuse-of-groupby-generator] "Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage"
        collect_shop_items(shopper, section_items)
```

```snapshot
error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
   --> src/mdtest_snippet.py:217:41
    |
217 |             collect_shop_items(shopper, section_items)
    |                                         ^^^^^^^^^^^^^
```

A match subject and an `if` condition are evaluated before their branches. Consuming the iterator
there and again in a case or branch is a reuse; consuming its materialized result instead is not.

```py
# https://github.com/astral-sh/ruff/issues/26624
# Usage of the group inside a `match` subject shouldn't panic.
for _section, section_items in itertools.groupby(items, key=lambda p: p[1]):
    match list(section_items):
        case []:
            collect_shop_items(shopper, [])
        case items_list:
            collect_shop_items(shopper, items_list)

for _section, section_items in itertools.groupby(items, key=lambda p: p[1]):
    match list(section_items):
        case []:
            # snapshot: reuse-of-groupby-generator
            collect_shop_items(shopper, section_items)
        case _:
            # error: [reuse-of-groupby-generator] "Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage"
            collect_shop_items(shopper, section_items)

for _section, section_items in itertools.groupby(items, key=lambda p: p[1]):
    # snapshot: reuse-of-groupby-generator
    match (list(section_items), list(section_items)):
        case _:
            pass

# The `if` test is evaluated unconditionally, so using the group there and
# again in one of the (mutually exclusive) branches is still a reuse.
for _section, section_items in itertools.groupby(items, key=lambda p: p[1]):
    if len(list(section_items)) > 1:
        pass
    else:
        # snapshot: reuse-of-groupby-generator
        collect_shop_items(shopper, section_items)
```

```snapshot
error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
   --> src/mdtest_snippet.py:260:41
    |
260 |             collect_shop_items(shopper, section_items)
    |                                         ^^^^^^^^^^^^^


error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
   --> src/mdtest_snippet.py:267:38
    |
267 |     match (list(section_items), list(section_items)):
    |                                      ^^^^^^^^^^^^^


error[B031]: Using the generator returned from `itertools.groupby()` more than once will do nothing on the second usage
   --> src/mdtest_snippet.py:278:37
    |
278 |         collect_shop_items(shopper, section_items)
    |                                     ^^^^^^^^^^^^^
```

The file ends by rebinding `groupby` to an unrelated function. The following calls use `items`,
not the returned group.

```py
# Let's redefine the `groupby` function to make sure we pick up the correct one.
# NOTE: This should always be at the end of the file.
def groupby(data, key=None):
    pass


for name, group in groupby(items):
    collect_shop_items("Jane", items)
    # This shouldn't be flagged as the `groupby` function is different
    collect_shop_items("Joe", items)
```
