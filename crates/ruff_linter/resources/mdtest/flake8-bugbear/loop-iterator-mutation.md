# `loop-iterator-mutation` (`B909`)

```toml
lint.preview = false
target-version = "py315"
lint.select = ["B909"]
```

## List mutations

Mutating methods and deletions of an iterated list are reported. Mutating another list, rebinding a name, and exiting the loop unconditionally are accepted.

```py
some_list = [1, 2, 3]
some_other_list = [1, 2, 3]
for elem in some_list:
    # errors
    # snapshot: loop-iterator-mutation
    some_list.remove(0)
    # snapshot: loop-iterator-mutation
    del some_list[2]
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.append(elem)
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.sort()
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.reverse()
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.clear()
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.extend([1, 2])
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.insert(1, 1)
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.pop(1)
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.pop()

    # conditional break should error
    if elem == 2:
        # error: 9 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
        some_list.remove(0)
        if elem == 3:
            break

    # non-errors
    some_other_list.remove(elem)
    del some_list
    del some_other_list
    found_idx = some_list.index(elem)
    some_list = 3

    # unconditional break should not error
    if elem == 2:
        some_list.remove(elem)
        break
```

```snapshot
error[B909]: Mutation to loop iterable `some_list` during iteration
 --> src/mdtest_snippet.py:6:5
  |
6 |     some_list.remove(0)
  |     ^^^^^^^^^^^^^^^^


error[B909]: Mutation to loop iterable `some_list` during iteration
 --> src/mdtest_snippet.py:8:5
  |
8 |     del some_list[2]
  |     ^^^^^^^^^^^^^^^^
```

## Dictionary and set methods

Methods that can change the contents of an iterated dictionary or set are reported; operations on the current item are accepted.

```py
mydicts = {"a": {"foo": 1, "bar": 2}}

for elem in mydicts:
    # errors
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `mydicts` during iteration"
    mydicts.popitem()
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `mydicts` during iteration"
    mydicts.setdefault("foo", 1)
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `mydicts` during iteration"
    mydicts.update({"foo": "bar"})

    # no errors
    elem.popitem()
    elem.setdefault("foo", 1)
    elem.update({"foo": "bar"})
```

```py
myset = {1, 2, 3}

for _ in myset:
    # errors
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `myset` during iteration"
    myset.update({4, 5})
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `myset` during iteration"
    myset.intersection_update({4, 5})
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `myset` during iteration"
    myset.difference_update({4, 5})
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `myset` during iteration"
    myset.symmetric_difference_update({4, 5})
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `myset` during iteration"
    myset.add(4)
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `myset` during iteration"
    myset.discard(3)

    # no errors
    del myset
```

## Attribute access

The iterable can also be an attribute. The diagnostic names the full attribute expression.

```py
class A:
    some_list: list

    def __init__(self, ls):
        self.some_list = list(ls)


a = A((1, 2, 3))
# ensure member accesses are handled as errors
for elem in a.some_list:
    # snapshot: loop-iterator-mutation
    a.some_list.remove(0)
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `a.some_list` during iteration"
    del a.some_list[2]
```

```snapshot
error[B909]: Mutation to loop iterable `a.some_list` during iteration
  --> src/mdtest_snippet.py:12:5
   |
12 |     a.some_list.remove(0)
   |     ^^^^^^^^^^^^^^^^^^
```

## Assignments

Augmented assignments, item assignments, and slice assignments can mutate the iterable.

```py
foo = [1, 2, 3]
bar = [4, 5, 6]
for _ in foo:
    # snapshot: loop-iterator-mutation
    foo *= 2
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `foo` during iteration"
    foo += bar
    # snapshot: loop-iterator-mutation
    foo[1] = 9
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `foo` during iteration"
    foo[1:2] = bar
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `foo` during iteration"
    foo[1:2:3] = bar

foo = {1, 2, 3}
bar = {4, 5, 6}
for _ in foo:  # should error
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `foo` during iteration"
    foo |= bar
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `foo` during iteration"
    foo &= bar
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `foo` during iteration"
    foo -= bar
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `foo` during iteration"
    foo ^= bar
```

```snapshot
error[B909]: Mutation to loop iterable `foo` during iteration
 --> src/mdtest_snippet.py:5:5
  |
5 |     foo *= 2
  |     ^^^^^^^^


error[B909]: Mutation to loop iterable `foo` during iteration
 --> src/mdtest_snippet.py:9:5
  |
9 |     foo[1] = 9
  |     ^^^^^^^^^^
```

## Unconditional and conditional exits

A mutation is accepted when an unconditional break prevents another iteration. Breaking only from an inner loop or one branch does not necessarily exit the outer loop.

```py
foo = {1, 2, 3}
bar = {4, 5, 6}
```

```py
for _ in foo:
    foo.remove(1)
    for _ in bar:
        bar.remove(1)
        break
    break

# should not error
for _ in foo:
    foo.remove(1)
    for _ in bar:
        ...
    break

# should not error - outer break makes the mutation safe
for _ in foo:
    foo.remove(1)
    if bar:
        bar.remove(1)
        break
    break

# should error
for _ in foo:
    if bar:
        pass
    else:
        # error: 9 [loop-iterator-mutation] "Mutation to loop iterable `foo` during iteration"
        foo.remove(1)
```

## Conditions and item targets

Ruff accepts a mutation in an `if` condition when the conditional body immediately breaks out of the loop, even though the false path continues. Assigning to the current item is accepted, including in an `enumerate` loop.

```py
some_list = [1, 2, 3]
```

```py
for elem in some_list:
    # snapshot: loop-iterator-mutation
    if some_list.pop() == 2:
        pass

# should not error
for elem in some_list:
    if some_list.pop() == 2:
        break

# should error
for elem in some_list:
    # error: 8 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    if some_list.pop() == 2:
        pass
    else:
        break

# should error
for elem in some_list:
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    del some_list[elem]
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.remove(elem)
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.discard(elem)

# should not error
for elem in some_list:
    some_list[elem] = 1

# should error
for i, elem in enumerate(some_list):
    # snapshot: loop-iterator-mutation
    some_list.pop(0)

# should not error (list)
for i, elem in enumerate(some_list):
    some_list[i] = 1

# should not error (dict)
for i, elem in enumerate(some_list):
    some_list[elem] = 1
```

```snapshot
error[B909]: Mutation to loop iterable `some_list` during iteration
 --> src/mdtest_snippet.py:4:8
  |
4 |     if some_list.pop() == 2:
  |        ^^^^^^^^^^^^^


error[B909]: Mutation to loop iterable `some_list` during iteration
  --> src/mdtest_snippet.py:36:5
   |
36 |     some_list.pop(0)
   |     ^^^^^^^^^^^^^
```

## Returns

Returning immediately after a mutation prevents another iteration, including when the mutation supplies the return value.

```py
some_list = [1, 2, 3]
```

```py
def func():
    for elem in some_list:
        if some_list.pop() == 2:
            return


# should not error - direct return with mutation (Issue #18399)
def fail_map(mapping):
    for key in mapping:
        return mapping.pop(key)


def success_map(mapping):
    for key in mapping:
        ret = mapping.pop(key)  # should not error
        return ret


def fail_list(seq):
    for val in seq:
        return seq.pop(4)
```

## Break and continue

A break after a non-exiting conditional is accepted. An unreachable break, or a break or continue in a nested loop, does not protect the outer iteration.

```py
some_list = [1, 2, 3]
```

```py
for item in some_list:
    some_list.append(item)
    if True:
        pass
    break

# should error - continue followed by unreachable break (issue #12402)
for item in some_list:
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.remove(item)
    continue
    break

# should error - nested `break` does not exit the outer loop
for item in some_list:
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.append(item)
    for _ in range(3):
        break

# should error - nested `continue` does not exit the outer loop
for item in some_list:
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.append(item)
    for _ in range(3):
        continue

# should error - nested `while`'s `break` only exits the inner loop
for item in some_list:
    # error: 5 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
    some_list.append(item)
    while True:
        break
```

## Nested loop else clauses

Ruff conservatively reports the outer mutation when an inner `break`, `return`, or `raise` can bypass the inner loop’s `else` clause. An unreachable `break` does not bypass that clause.

```py
def fail_nested_for_else(some_list, other):
    for item in some_list:
        # error: 9 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
        some_list.append(item)
        for y in other:
            if y:
                break
        else:
            return


# should error - nested `while`'s `break` can bypass `else: return`,
# so outer mutation may still be reached on re-iteration
def fail_nested_while_else(some_list):
    for item in some_list:
        # error: 9 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
        some_list.append(item)
        while True:
            break
        else:
            return
```

```py
def fail_nested_return_bypasses_else(outer, inner):
    for item in outer:
        # error: 9 [loop-iterator-mutation] "Mutation to loop iterable `outer` during iteration"
        outer.append(item)
        for y in inner:
            if y:
                return
        else:
            return


# should error - nested loop's body can `raise`, which also skips `else`
def fail_nested_raise_bypasses_else(outer, inner):
    for item in outer:
        # error: 9 [loop-iterator-mutation] "Mutation to loop iterable `outer` during iteration"
        outer.append(item)
        for y in inner:
            if y:
                raise ValueError
        else:
            return


# should not error - the `break` is unreachable, so `else` always runs and `return` exits
def pass_nested_continue_before_dead_break(outer, inner):
    for x in outer:
        outer.append(x)
        for y in inner:
            continue
            break
        else:
            return
```

## Exception handlers

A return in an exception handler does not guarantee that the `try`, `else`, or `finally` path exits. An unconditional return in `finally` does guarantee an exit.

```py
def fail_try_except(some_list):
    for item in some_list:
        try:
            # error: 13 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
            some_list.append(item)
        except Exception:
            return


# should error - `return` in `except` must not clear mutation in `else`
def fail_try_else(some_list):
    for item in some_list:
        try:
            pass
        except Exception:
            return
        else:
            # error: 13 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
            some_list.append(item)


# should error - `return` in `except` must not clear mutation in `finally`
def fail_try_finally(some_list):
    for item in some_list:
        try:
            pass
        except Exception:
            return
        finally:
            # error: 13 [loop-iterator-mutation] "Mutation to loop iterable `some_list` during iteration"
            some_list.append(item)


# should not error - `finally: return` unconditionally exits, so the `try`
# body's mutation never reaches another iteration
def pass_try_finally_return(items):
    for item in items:
        try:
            items.append(item)
        finally:
            return
```
