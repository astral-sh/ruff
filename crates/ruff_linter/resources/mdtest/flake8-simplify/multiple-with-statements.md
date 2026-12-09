# `multiple-with-statements` (`SIM117`)

```toml
target-version = "py315"
lint.select = ["SIM117"]
```

## Nested context managers

Nested `with` statements can be combined into one statement. A comment between the headers
prevents the fix; a comment inside the body is preserved by the safe fix.

```py
# snapshot: multiple-with-statements
with A() as a:
    with B() as b:
        print("hello")

# snapshot: multiple-with-statements
with A():
    with B():
        with C():
            print("hello")

# snapshot: multiple-with-statements
with A() as a:
    # Unfixable due to placement of this comment.
    with B() as b:
        print("hello")

# snapshot: multiple-with-statements
with A() as a:
    with B() as b:
        # Fixable due to placement of this comment.
        print("hello")
```

```snapshot
error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
 --> src/mdtest_snippet.py:2:1
  |
2 | / with A() as a:
3 | |     with B() as b:
  | |__________________^
help: Combine `with` statements
  |
1 | # snapshot: multiple-with-statements
  - with A() as a:
  -     with B() as b:
  -         print("hello")
2 + with A() as a, B() as b:
3 +     print("hello")
4 |
  |


error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
 --> src/mdtest_snippet.py:7:1
  |
7 | / with A():
8 | |     with B():
  | |_____________^
help: Combine `with` statements
   |
6  | # snapshot: multiple-with-statements
   - with A():
   -     with B():
   -         with C():
   -             print("hello")
7  + with A(), B():
8  +     with C():
9  +         print("hello")
10 |
   |


error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
  --> src/mdtest_snippet.py:13:1
   |
13 | / with A() as a:
14 | |     # Unfixable due to placement of this comment.
15 | |     with B() as b:
   | |__________________^
help: Combine `with` statements


error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
  --> src/mdtest_snippet.py:19:1
   |
19 | / with A() as a:
20 | |     with B() as b:
   | |__________________^
help: Combine `with` statements
   |
18 | # snapshot: multiple-with-statements
   - with A() as a:
   -     with B() as b:
   -         # Fixable due to placement of this comment.
   -         print("hello")
19 + with A() as a, B() as b:
20 +     # Fixable due to placement of this comment.
21 +     print("hello")
22 | # OK
   |
```

Additional statements in the outer body prevent combining the two context managers.

```py
# OK
with A() as a:
    a()
    with B() as b:
        print("hello")

# OK
with A() as a:
    with B() as b:
        print("hello")
    a()
```

Sync and async context managers cannot be combined with each other. Two nested `async with`
statements can be combined safely.

```py
# OK, can't merge async with and with.
async with A() as a:
    with B() as b:
        print("hello")

# OK, can't merge async with and with.
with A() as a:
    async with B() as b:
        print("hello")

# snapshot: multiple-with-statements
async with A() as a:
    async with B() as b:
        print("hello")
```

```snapshot
error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
  --> src/mdtest_snippet.py:45:1
   |
45 | / async with A() as a:
46 | |     async with B() as b:
   | |________________________^
help: Combine `with` statements
   |
44 | # snapshot: multiple-with-statements
   - async with A() as a:
   -     async with B() as b:
   -         print("hello")
45 + async with A() as a, B() as b:
46 +     print("hello")
   |
```

## Parenthesized context managers and length

Either or both original context-manager lists may already be parenthesized.

```py
# snapshot: multiple-with-statements
with (
    A() as a,
    B() as b,
):
    with C() as c:
        print("hello")

# snapshot: multiple-with-statements
with A() as a:
    with (
        B() as b,
        C() as c,
    ):
        print("hello")

# snapshot: multiple-with-statements
with (
    A() as a,
    B() as b,
):
    with (
        C() as c,
        D() as d,
    ):
        print("hello")
```

```snapshot
error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
 --> src/mdtest_snippet.py:2:1
  |
2 | / with (
3 | |     A() as a,
4 | |     B() as b,
5 | | ):
6 | |     with C() as c:
  | |__________________^
help: Combine `with` statements
  |
3 |     A() as a,
  -     B() as b,
4 +     B() as b,C() as c
5 | ):
  -     with C() as c:
  -         print("hello")
6 +     print("hello")
7 |
  |


error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
  --> src/mdtest_snippet.py:10:1
   |
10 | / with A() as a:
11 | |     with (
12 | |         B() as b,
13 | |         C() as c,
14 | |     ):
   | |______^
help: Combine `with` statements
   |
9  | # snapshot: multiple-with-statements
   - with A() as a:
   -     with (
   -         B() as b,
   -         C() as c,
   -     ):
   -         print("hello")
10 + with (
11 +     A() as a, B() as b,
12 +     C() as c,
13 + ):
14 +     print("hello")
15 |
   |


error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
  --> src/mdtest_snippet.py:18:1
   |
18 | / with (
19 | |     A() as a,
20 | |     B() as b,
21 | | ):
22 | |     with (
23 | |         C() as c,
24 | |         D() as d,
25 | |     ):
   | |______^
help: Combine `with` statements
   |
19 |     A() as a,
   -     B() as b,
20 +     B() as b,C() as c,
21 +     D() as d,
22 | ):
   -     with (
   -         C() as c,
   -         D() as d,
   -     ):
   -         print("hello")
23 +     print("hello")
24 | # snapshot: multiple-with-statements
   |
```

The replacement length handles non-ASCII characters; a result beyond the limit is reported without
a fix.

```py
# snapshot: multiple-with-statements
with A("01ß9💣2ℝ8901ß9💣2ℝ8901ß9💣2ℝ89") as a:
    with B("01ß9💣2ℝ8901ß9💣2ℝ8901ß9💣2ℝ89") as b:
        print("hello")

# snapshot: multiple-with-statements
with A("01ß9💣2ℝ8901ß9💣2ℝ8901ß9💣2ℝ890") as a:
    with B("01ß9💣2ℝ8901ß9💣2ℝ8901ß9💣2ℝ89") as b:
        print("hello")
```

```snapshot
error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
  --> src/mdtest_snippet.py:28:1
   |
28 | / with A("01ß9💣2ℝ8901ß9💣2ℝ8901ß9💣2ℝ89") as a:
29 | |     with B("01ß9💣2ℝ8901ß9💣2ℝ8901ß9💣2ℝ89") as b:
   | |__________________________________________________^
help: Combine `with` statements
   |
27 | # snapshot: multiple-with-statements
   - with A("01ß9💣2ℝ8901ß9💣2ℝ8901ß9💣2ℝ89") as a:
   -     with B("01ß9💣2ℝ8901ß9💣2ℝ8901ß9💣2ℝ89") as b:
   -         print("hello")
28 + with A("01ß9💣2ℝ8901ß9💣2ℝ8901ß9💣2ℝ89") as a, B("01ß9💣2ℝ8901ß9💣2ℝ8901ß9💣2ℝ89") as b:
29 +     print("hello")
30 |
   |


error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
  --> src/mdtest_snippet.py:33:1
   |
33 | / with A("01ß9💣2ℝ8901ß9💣2ℝ8901ß9💣2ℝ890") as a:
34 | |     with B("01ß9💣2ℝ8901ß9💣2ℝ8901ß9💣2ℝ89") as b:
   | |__________________________________________________^
help: Combine `with` statements
```

## Async function and mixed parent kinds

An async function can combine nested async context managers
([#3025](https://github.com/astral-sh/ruff/issues/3025)).

```py
async def main():
    async with A() as a:  # snapshot: multiple-with-statements
        async with B() as b:
            print("async-inside!")

    return 0
```

```snapshot
error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
 --> src/mdtest_snippet.py:2:5
  |
2 | /     async with A() as a:  # snapshot: multiple-with-statements
3 | |         async with B() as b:
  | |____________________________^
help: Combine `with` statements
```

Alternating sync and async context managers are not merged across the differing statement kinds.

```py
# OK. Can't merge across different kinds of with statements.
with a as a2:
    async with b as b2:
        with c as c2:
            async with d as d2:
                f(a2, b2, c2, d2)

# OK. Can't merge across different kinds of with statements.
async with b as b2:
    with c as c2:
        async with d as d2:
            f(b2, c2, d2)
```

The combined body preserves newer Python syntax, including type parameters and nested f-strings.

<!-- fmt:off -->

```py
# snapshot: multiple-with-statements
with A() as a:
    with B() as b:
        type ListOrSet[T] = list[T] | set[T]

        class ClassA[T: str]:
            def method1(self) -> T:
                ...

        f" something { my_dict["key"] } something else "

        f"foo {f"bar {x}"} baz"

```

<!-- fmt:on -->

```snapshot
error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
  --> src/mdtest_snippet.py:20:1
   |
20 | / with A() as a:
21 | |     with B() as b:
   | |__________________^
help: Combine `with` statements
   |
19 | # snapshot: multiple-with-statements
   - with A() as a:
   -     with B() as b:
   -         type ListOrSet[T] = list[T] | set[T]
20 + with A() as a, B() as b:
21 +     type ListOrSet[T] = list[T] | set[T]
22 |
   -         class ClassA[T: str]:
   -             def method1(self) -> T:
   -                 ...
23 +     class ClassA[T: str]:
24 +         def method1(self) -> T:
25 +             ...
26 |
   -         f" something { my_dict["key"] } something else "
27 +     f" something { my_dict["key"] } something else "
28 |
   -         f"foo {f"bar {x}"} baz"
29 +     f"foo {f"bar {x}"} baz"
   |
```

## Timeout scopes and nested parents

Timeout and cancellation scopes may remain as separate nested context managers.

```py
# Allow cascading for some statements.
import anyio
import asyncio
import trio

async with asyncio.timeout(1):
    async with A() as a:
        pass

async with A():
    async with asyncio.timeout(1):
        pass

async with asyncio.timeout(1):
    async with asyncio.timeout_at(1):
        async with anyio.CancelScope():
            async with anyio.fail_after(1):
                async with anyio.move_on_after(1):
                    async with trio.fail_after(1):
                        async with trio.fail_at(1):
                            async with trio.move_on_after(1):
                                async with trio.move_on_at(1):
                                    pass
```

A timeout manager already combined with another manager does not suppress the diagnostic.

```py
# snapshot: multiple-with-statements
async with asyncio.timeout(1), A():
    async with B():
        pass
```

```snapshot
error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
  --> src/mdtest_snippet.py:25:1
   |
25 | / async with asyncio.timeout(1), A():
26 | |     async with B():
   | |___________________^
help: Combine `with` statements
   |
24 | # snapshot: multiple-with-statements
   - async with asyncio.timeout(1), A():
   -     async with B():
   -         pass
25 + async with asyncio.timeout(1), A(), B():
26 +     pass
27 | with A() as a:
   |
```

A matching nested pair is still combined under a parent of the other kind, or under an exempt
timeout parent ([#27800](https://github.com/astral-sh/ruff/issues/27800)).

```py
with A() as a:
    # snapshot: multiple-with-statements
    async with B() as b:
        async with C() as c:
            print(a, b, c)

async with A() as a:
    # snapshot: multiple-with-statements
    with B() as b:
        with C() as c:
            print(a, b, c)

async with asyncio.timeout(1):
    # snapshot: multiple-with-statements
    async with A() as a:
        async with B() as b:
            print(a, b)
```

```snapshot
error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
  --> src/mdtest_snippet.py:30:5
   |
30 | /     async with B() as b:
31 | |         async with C() as c:
   | |____________________________^
help: Combine `with` statements
   |
29 |     # snapshot: multiple-with-statements
   -     async with B() as b:
   -         async with C() as c:
   -             print(a, b, c)
30 +     async with B() as b, C() as c:
31 +         print(a, b, c)
32 |
   |


error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
  --> src/mdtest_snippet.py:36:5
   |
36 | /     with B() as b:
37 | |         with C() as c:
   | |______________________^
help: Combine `with` statements
   |
35 |     # snapshot: multiple-with-statements
   -     with B() as b:
   -         with C() as c:
   -             print(a, b, c)
36 +     with B() as b, C() as c:
37 +         print(a, b, c)
38 |
   |


error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
  --> src/mdtest_snippet.py:42:5
   |
42 | /     async with A() as a:
43 | |         async with B() as b:
   | |____________________________^
help: Combine `with` statements
   |
41 |     # snapshot: multiple-with-statements
   -     async with A() as a:
   -         async with B() as b:
   -             print(a, b)
42 +     async with A() as a, B() as b:
43 +         print(a, b)
   |
```

## Significant indentation and explicit continuations

Combining nested context managers preserves multiline string contents and explicitly continued
expressions even when their physical indentation differs from the surrounding block.

<!-- fmt:off -->

```py
while True:
    # snapshot: multiple-with-statements
    with A() as a:
        with B() as b:
            """this
is valid"""

            """the indentation on
            this line is significant"""

            "this is" \
"allowed too"

            ("so is"
"this for some reason")

```

<!-- fmt:on -->

```snapshot
error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
 --> src/mdtest_snippet.py:3:5
  |
3 | /     with A() as a:
4 | |         with B() as b:
  | |______________________^
help: Combine `with` statements
   |
2  |     # snapshot: multiple-with-statements
   -     with A() as a:
   -         with B() as b:
   -             """this
3  +     with A() as a, B() as b:
4  +         """this
5  | is valid"""
6  |
   -             """the indentation on
7  +         """the indentation on
8  |             this line is significant"""
9  |
   -             "this is" \
10 +         "this is" \
11 | "allowed too"
12 |
   -             ("so is"
13 +         ("so is"
14 | "this for some reason")
   |
```

## Nested synchronous and asynchronous pairs

The outer synchronous pair and the inner asynchronous pair can each be combined independently.

```py
async def f():
    # snapshot: multiple-with-statements
    with A():
        with B():
            # snapshot: multiple-with-statements
            async with C():
                async with D():
                    pass
```

```snapshot
error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
 --> src/mdtest_snippet.py:3:5
  |
3 | /     with A():
4 | |         with B():
  | |_________________^
help: Combine `with` statements
  |
2 |     # snapshot: multiple-with-statements
  -     with A():
  -         with B():
  -             # snapshot: multiple-with-statements
  -             async with C():
  -                 async with D():
  -                     pass
3 +     with A(), B():
4 +         # snapshot: multiple-with-statements
5 +         async with C():
6 +             async with D():
7 +                 pass
  |


error[SIM117]: Use a single `with` statement with multiple contexts instead of nested `with` statements
 --> src/mdtest_snippet.py:6:13
  |
6 | /             async with C():
7 | |                 async with D():
  | |_______________________________^
help: Combine `with` statements
  |
5 |             # snapshot: multiple-with-statements
  -             async with C():
  -                 async with D():
  -                     pass
6 +             async with C(), D():
7 +                 pass
  |
```
