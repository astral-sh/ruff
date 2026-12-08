# `reimplemented-builtin` (`SIM110`)

```toml
target-version = "py315"
lint.select = ["SIM110"]
```

## Boolean loops

A loop that returns `True` at the first matching item and `False` otherwise can be replaced with
`any`. Reversed Boolean returns can use `all`; both fixes are unsafe.

```py
def f():
    # snapshot: reimplemented-builtin
    for x in iterable:
        if check(x):
            return True
    return False


def f():
    for x in iterable:
        if check(x):
            return True
    return True
```

```snapshot
error[SIM110]: Use `return any(check(x) for x in iterable)` instead of `for` loop
 --> src/mdtest_snippet.py:3:5
  |
3 | /     for x in iterable:
4 | |         if check(x):
5 | |             return True
6 | |     return False
  | |________________^
help: Replace with `return any(check(x) for x in iterable)`
  |
2 |     # snapshot: reimplemented-builtin
  -     for x in iterable:
  -         if check(x):
  -             return True
  -     return False
3 +     return any(check(x) for x in iterable)
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```

A loop that raises after iteration is not rewritten. Reversed returns use a negated condition
unless the existing condition can be inverted directly.

```py
def f():
    for el in [1, 2, 3]:
        if is_true(el):
            return True
    raise Exception


def f():
    # snapshot: reimplemented-builtin
    for x in iterable:
        if check(x):
            return False
    return True


def f():
    # snapshot: reimplemented-builtin
    for x in iterable:
        if not x.is_empty():
            return False
    return True
```

```snapshot
error[SIM110]: Use `return all(not check(x) for x in iterable)` instead of `for` loop
  --> src/mdtest_snippet.py:23:5
   |
23 | /     for x in iterable:
24 | |         if check(x):
25 | |             return False
26 | |     return True
   | |_______________^
help: Replace with `return all(not check(x) for x in iterable)`
   |
22 |     # snapshot: reimplemented-builtin
   -     for x in iterable:
   -         if check(x):
   -             return False
   -     return True
23 +     return all(not check(x) for x in iterable)
24 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM110]: Use `return all(x.is_empty() for x in iterable)` instead of `for` loop
  --> src/mdtest_snippet.py:31:5
   |
31 | /     for x in iterable:
32 | |         if not x.is_empty():
33 | |             return False
34 | |     return True
   | |_______________^
help: Replace with `return all(x.is_empty() for x in iterable)`
   |
30 |     # snapshot: reimplemented-builtin
   -     for x in iterable:
   -         if not x.is_empty():
   -             return False
   -     return True
31 +     return all(x.is_empty() for x in iterable)
32 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

Identical returns and non-Boolean return values do not match.

```py
def f():
    for x in iterable:
        if check(x):
            return False
    return False


def f():
    for x in iterable:
        if check(x):
            return "foo"
    return "bar"
```

## Loop else clauses

An `else` clause on the loop can provide the return after iteration. The fix removes unreachable
returns after that clause as well.

```py
def f():
    # snapshot: reimplemented-builtin
    for x in iterable:
        if check(x):
            return True
    else:
        return False


def f():
    # snapshot: reimplemented-builtin
    for x in iterable:
        if check(x):
            return False
    else:
        return True


def f():
    # snapshot: reimplemented-builtin
    for x in iterable:
        if check(x):
            return True
    else:
        return False
    return True


def f():
    # snapshot: reimplemented-builtin
    for x in iterable:
        if check(x):
            return False
    else:
        return True
    return False
```

```snapshot
error[SIM110]: Use `return any(check(x) for x in iterable)` instead of `for` loop
 --> src/mdtest_snippet.py:3:5
  |
3 | /     for x in iterable:
4 | |         if check(x):
5 | |             return True
6 | |     else:
7 | |         return False
  | |____________________^
help: Replace with `return any(check(x) for x in iterable)`
  |
2 |     # snapshot: reimplemented-builtin
  -     for x in iterable:
  -         if check(x):
  -             return True
  -     else:
  -         return False
3 +     return any(check(x) for x in iterable)
4 |
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM110]: Use `return all(not check(x) for x in iterable)` instead of `for` loop
  --> src/mdtest_snippet.py:12:5
   |
12 | /     for x in iterable:
13 | |         if check(x):
14 | |             return False
15 | |     else:
16 | |         return True
   | |___________________^
help: Replace with `return all(not check(x) for x in iterable)`
   |
11 |     # snapshot: reimplemented-builtin
   -     for x in iterable:
   -         if check(x):
   -             return False
   -     else:
   -         return True
12 +     return all(not check(x) for x in iterable)
13 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM110]: Use `return any(check(x) for x in iterable)` instead of `for` loop
  --> src/mdtest_snippet.py:21:5
   |
21 | /     for x in iterable:
22 | |         if check(x):
23 | |             return True
24 | |     else:
25 | |         return False
   | |____________________^
help: Replace with `return any(check(x) for x in iterable)`
   |
20 |     # snapshot: reimplemented-builtin
   -     for x in iterable:
   -         if check(x):
   -             return True
   -     else:
   -         return False
21 +     return any(check(x) for x in iterable)
22 |     return True
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM110]: Use `return all(not check(x) for x in iterable)` instead of `for` loop
  --> src/mdtest_snippet.py:31:5
   |
31 | /     for x in iterable:
32 | |         if check(x):
33 | |             return False
34 | |     else:
35 | |         return True
   | |___________________^
help: Replace with `return all(not check(x) for x in iterable)`
   |
30 |     # snapshot: reimplemented-builtin
   -     for x in iterable:
   -         if check(x):
   -             return False
   -     else:
   -         return True
31 +     return all(not check(x) for x in iterable)
32 |     return False
   |
note: This is an unsafe fix and may change runtime behavior
```

Multiple branches inside the loop prevent the rewrite.

```py
def f():
    for x in iterable:
        if check(x):
            return True
        elif x.is_empty():
            return True
    return False


def f():
    for x in iterable:
        if check(x):
            return True
        else:
            return True
    return False


def f():
    for x in iterable:
        if check(x):
            return True
        elif x.is_empty():
            return True
    else:
        return True
    return False
```

## Shadowed builtins and loop targets

A locally defined `any` or `all` suppresses the fix while retaining the diagnostic.

```py
def f():
    def any(exp):
        pass

    # snapshot: reimplemented-builtin
    for x in iterable:
        if check(x):
            return True
    return False


def f():
    def all(exp):
        pass

    # snapshot: reimplemented-builtin
    for x in iterable:
        if check(x):
            return False
    return True
```

```snapshot
error[SIM110]: Use `return any(check(x) for x in iterable)` instead of `for` loop
 --> src/mdtest_snippet.py:6:5
  |
6 | /     for x in iterable:
7 | |         if check(x):
8 | |             return True
9 | |     return False
  | |________________^
help: Replace with `return any(check(x) for x in iterable)`


error[SIM110]: Use `return all(not check(x) for x in iterable)` instead of `for` loop
  --> src/mdtest_snippet.py:17:5
   |
17 | /     for x in iterable:
18 | |         if check(x):
19 | |             return False
20 | |     return True
   | |_______________^
help: Replace with `return all(not check(x) for x in iterable)`
```

A previous binding of the loop target does not prevent the unsafe fix.

```py
def f():
    x = 1

    # snapshot: reimplemented-builtin
    for x in iterable:
        if check(x):
            return True
    return False


def f():
    x = 1

    # snapshot: reimplemented-builtin
    for x in iterable:
        if check(x):
            return False
    return True
```

```snapshot
error[SIM110]: Use `return any(check(x) for x in iterable)` instead of `for` loop
  --> src/mdtest_snippet.py:25:5
   |
25 | /     for x in iterable:
26 | |         if check(x):
27 | |             return True
28 | |     return False
   | |________________^
help: Replace with `return any(check(x) for x in iterable)`
   |
24 |     # snapshot: reimplemented-builtin
   -     for x in iterable:
   -         if check(x):
   -             return True
   -     return False
25 +     return any(check(x) for x in iterable)
26 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM110]: Use `return all(not check(x) for x in iterable)` instead of `for` loop
  --> src/mdtest_snippet.py:35:5
   |
35 | /     for x in iterable:
36 | |         if check(x):
37 | |             return False
38 | |     return True
   | |_______________^
help: Replace with `return all(not check(x) for x in iterable)`
   |
34 |     # snapshot: reimplemented-builtin
   -     for x in iterable:
   -         if check(x):
   -             return False
   -     return True
35 +     return all(not check(x) for x in iterable)
   |
note: This is an unsafe fix and may change runtime behavior
```

## Length and asynchronous any loops

The replacement length is measured correctly for non-ASCII text. A suggestion that would be too
long is omitted.

```py
def f():
    # snapshot: reimplemented-builtin
    for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ":
        if x.isdigit():
            return True
    return False


def f():
    # OK (too long)
    for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9":
        if x.isdigit():
            return True
    return False
```

```snapshot
error[SIM110]: Use `return any(x.isdigit() for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ")` instead of `for` loop
 --> src/mdtest_snippet.py:3:5
  |
3 | /     for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ":
4 | |         if x.isdigit():
5 | |             return True
6 | |     return False
  | |________________^
help: Replace with `return any(x.isdigit() for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ")`
  |
2 |     # snapshot: reimplemented-builtin
  -     for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ":
  -         if x.isdigit():
  -             return True
  -     return False
3 +     return any(x.isdigit() for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ")
4 |
  |
note: This is an unsafe fix and may change runtime behavior
```

An awaited condition cannot be moved inside a generator expression. A normal condition in an async
function or an awaited iterable can still be rewritten.

```py
async def f():
    # OK
    for x in iterable:
        if await check(x):
            return True
    return False


async def f():
    # snapshot: reimplemented-builtin
    for x in iterable:
        if check(x):
            return True
    return False


async def f():
    # snapshot: reimplemented-builtin
    for x in await iterable:
        if check(x):
            return True
    return False
```

```snapshot
error[SIM110]: Use `return any(check(x) for x in iterable)` instead of `for` loop
  --> src/mdtest_snippet.py:25:5
   |
25 | /     for x in iterable:
26 | |         if check(x):
27 | |             return True
28 | |     return False
   | |________________^
help: Replace with `return any(check(x) for x in iterable)`
   |
24 |     # snapshot: reimplemented-builtin
   -     for x in iterable:
   -         if check(x):
   -             return True
   -     return False
25 +     return any(check(x) for x in iterable)
26 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM110]: Use `return any(check(x) for x in await iterable)` instead of `for` loop
  --> src/mdtest_snippet.py:33:5
   |
33 | /     for x in await iterable:
34 | |         if check(x):
35 | |             return True
36 | |     return False
   | |________________^
help: Replace with `return any(check(x) for x in await iterable)`
   |
32 |     # snapshot: reimplemented-builtin
   -     for x in await iterable:
   -         if check(x):
   -             return True
   -     return False
33 +     return any(check(x) for x in await iterable)
34 | def f():
   |
note: This is an unsafe fix and may change runtime behavior
```

A yielded condition cannot be moved into a generator expression.

```py
def f():
    # OK (can't turn this into any() because the yield would end up inside a genexp)
    for x in iterable:
        if (yield check(x)):
            return True
    return False


def f():
    # OK (same)
    for x in iterable:
        if (yield from check(x)):
            return True
    return False
```

## Inverted all conditions

Membership and ordering comparisons are inverted in the generated `all` condition. The length
limit is also applied to this form.

```py
def f():
    # snapshot: reimplemented-builtin
    for x in iterable:
        if x not in y:
            return False
    return True


def f():
    # snapshot: reimplemented-builtin
    for x in iterable:
        if x > y:
            return False
    return True


def f():
    # snapshot: reimplemented-builtin
    for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9":
        if x.isdigit():
            return False
    return True


def f():
    # OK (too long)
    for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß90":
        if x.isdigit():
            return False
    return True
```

```snapshot
error[SIM110]: Use `return all(x in y for x in iterable)` instead of `for` loop
 --> src/mdtest_snippet.py:3:5
  |
3 | /     for x in iterable:
4 | |         if x not in y:
5 | |             return False
6 | |     return True
  | |_______________^
help: Replace with `return all(x in y for x in iterable)`
  |
2 |     # snapshot: reimplemented-builtin
  -     for x in iterable:
  -         if x not in y:
  -             return False
  -     return True
3 +     return all(x in y for x in iterable)
4 |
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM110]: Use `return all(x <= y for x in iterable)` instead of `for` loop
  --> src/mdtest_snippet.py:11:5
   |
11 | /     for x in iterable:
12 | |         if x > y:
13 | |             return False
14 | |     return True
   | |_______________^
help: Replace with `return all(x <= y for x in iterable)`
   |
10 |     # snapshot: reimplemented-builtin
   -     for x in iterable:
   -         if x > y:
   -             return False
   -     return True
11 +     return all(x <= y for x in iterable)
12 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM110]: Use `return all(not x.isdigit() for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9")` instead of `for` loop
  --> src/mdtest_snippet.py:19:5
   |
19 | /     for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9":
20 | |         if x.isdigit():
21 | |             return False
22 | |     return True
   | |_______________^
help: Replace with `return all(not x.isdigit() for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9")`
   |
18 |     # snapshot: reimplemented-builtin
   -     for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9":
   -         if x.isdigit():
   -             return False
   -     return True
19 +     return all(not x.isdigit() for x in "012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9💣2ℝ9012ß9")
20 |
   |
note: This is an unsafe fix and may change runtime behavior
```
