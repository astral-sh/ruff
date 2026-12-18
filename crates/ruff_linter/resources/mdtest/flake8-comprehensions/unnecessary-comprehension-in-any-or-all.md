# `unnecessary-comprehension-in-any-or-all` (`C419`)

```toml
target-version = "py315"
lint.select = ["C419"]
```

## Short-circuiting calls

A list comprehension passed to `any` or `all` can be replaced with a generator.

```py
# snapshot: unnecessary-comprehension-in-any-or-all
any([x.id for x in bar])
# snapshot: unnecessary-comprehension-in-any-or-all
all([x.id for x in bar])
```

```snapshot
error[C419]: Unnecessary list comprehension
 --> src/mdtest_snippet.py:2:5
  |
2 | any([x.id for x in bar])
  |     ^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary comprehension
  |
1 | # snapshot: unnecessary-comprehension-in-any-or-all
  - any([x.id for x in bar])
2 + any(x.id for x in bar)
3 | # snapshot: unnecessary-comprehension-in-any-or-all
  |
note: This is an unsafe fix and may change runtime behavior


error[C419]: Unnecessary list comprehension
 --> src/mdtest_snippet.py:4:5
  |
4 | all([x.id for x in bar])
  |     ^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary comprehension
  |
3 | # snapshot: unnecessary-comprehension-in-any-or-all
  - all([x.id for x in bar])
4 + all(x.id for x in bar)
5 | # snapshot: unnecessary-comprehension-in-any-or-all
  |
note: This is an unsafe fix and may change runtime behavior
```

The same replacement applies to a set comprehension when duplicate values cannot affect the result.

```py
# snapshot: unnecessary-comprehension-in-any-or-all
any({x.id for x in bar})
```

```snapshot
error[C419]: Unnecessary set comprehension
 --> src/mdtest_snippet.py:6:5
  |
6 | any({x.id for x in bar})
  |     ^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary comprehension
  |
5 | # snapshot: unnecessary-comprehension-in-any-or-all
  - any({x.id for x in bar})
6 + any(x.id for x in bar)
7 | # snapshot: unnecessary-comprehension-in-any-or-all
  |
note: This is an unsafe fix and may change runtime behavior
```

`all` is also invariant under duplicate inputs.

```py
# snapshot: unnecessary-comprehension-in-any-or-all
all({x.id for x in bar})
```

```snapshot
error[C419]: Unnecessary set comprehension
 --> src/mdtest_snippet.py:8:5
  |
8 | all({x.id for x in bar})
  |     ^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary comprehension
  |
7 | # snapshot: unnecessary-comprehension-in-any-or-all
  - all({x.id for x in bar})
8 + all(x.id for x in bar)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Unpacking comprehensions

Python 3.15 unpacking list and set comprehensions are recognized.

```py
xs = [[1], [2]]

# snapshot: unnecessary-comprehension-in-any-or-all
all([*x for x in xs])
# snapshot: unnecessary-comprehension-in-any-or-all
any({*x for x in xs})
```

```snapshot
error[C419]: Unnecessary list comprehension
 --> src/mdtest_snippet.py:4:5
  |
4 | all([*x for x in xs])
  |     ^^^^^^^^^^^^^^^^
help: Remove unnecessary comprehension
  |
3 | # snapshot: unnecessary-comprehension-in-any-or-all
  - all([*x for x in xs])
4 + all(*x for x in xs)
5 | # snapshot: unnecessary-comprehension-in-any-or-all
  |
note: This is an unsafe fix and may change runtime behavior


error[C419]: Unnecessary set comprehension
 --> src/mdtest_snippet.py:6:5
  |
6 | any({*x for x in xs})
  |     ^^^^^^^^^^^^^^^^
help: Remove unnecessary comprehension
  |
5 | # snapshot: unnecessary-comprehension-in-any-or-all
  - any({*x for x in xs})
6 + any(*x for x in xs)
  |
note: This is an unsafe fix and may change runtime behavior
```

## Shadowed builtins

A shadowed `all` does not refer to the builtin and is accepted.

```py
# no lint if shadowed
def all(x):
    pass


all([x.id for x in bar])
```

## Comments in calls

Comments around the call and comprehension are preserved when the list brackets are removed.

```py
any(  # first comment
    [x.id for x in bar],  # snapshot: unnecessary-comprehension-in-any-or-all # second comment
)  # third comment
```

```snapshot
error[C419]: Unnecessary list comprehension
 --> src/mdtest_snippet.py:2:5
  |
2 |     [x.id for x in bar],  # snapshot: unnecessary-comprehension-in-any-or-all # second comment
  |     ^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary comprehension
  |
1 | any(  # first comment
  -     [x.id for x in bar],  # snapshot: unnecessary-comprehension-in-any-or-all # second comment
2 +     x.id for x in bar  # snapshot: unnecessary-comprehension-in-any-or-all # second comment
3 | )  # third comment
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
all(  # first comment
    [x.id for x in bar],  # snapshot: unnecessary-comprehension-in-any-or-all # second comment
)  # third comment
```

```snapshot
error[C419]: Unnecessary list comprehension
 --> src/mdtest_snippet.py:5:5
  |
5 |     [x.id for x in bar],  # snapshot: unnecessary-comprehension-in-any-or-all # second comment
  |     ^^^^^^^^^^^^^^^^^^^
help: Remove unnecessary comprehension
  |
4 | all(  # first comment
  -     [x.id for x in bar],  # snapshot: unnecessary-comprehension-in-any-or-all # second comment
5 +     x.id for x in bar  # snapshot: unnecessary-comprehension-in-any-or-all # second comment
6 | )  # third comment
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
any(
    [  # snapshot: unnecessary-comprehension-in-any-or-all # lbracket comment
        # second line comment
        i.bit_count()
        # random middle comment
        for i in range(5)  # rbracket comment
    ]  # rpar comment
    # trailing comment
)
```

```snapshot
error[C419]: Unnecessary list comprehension
  --> src/mdtest_snippet.py:8:5
   |
 8 | /     [  # snapshot: unnecessary-comprehension-in-any-or-all # lbracket comment
 9 | |         # second line comment
10 | |         i.bit_count()
11 | |         # random middle comment
12 | |         for i in range(5)  # rbracket comment
13 | |     ]  # rpar comment
   | |_____^
help: Remove unnecessary comprehension
   |
7  | any(
   -     [  # snapshot: unnecessary-comprehension-in-any-or-all # lbracket comment
   -         # second line comment
   -         i.bit_count()
8  +     # snapshot: unnecessary-comprehension-in-any-or-all # lbracket comment
9  +     # second line comment
10 +     i.bit_count()
11 |         # random middle comment
   -         for i in range(5)  # rbracket comment
   -     ]  # rpar comment
12 +         for i in range(5)  # rbracket comment  # rpar comment
13 |     # trailing comment
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:off -->

```py
# snapshot: unnecessary-comprehension-in-any-or-all
any([  # lbracket comment
        # second line comment
        i.bit_count() for i in range(5)  # rbracket comment
    ]  # rpar comment
)
```

```snapshot
error[C419]: Unnecessary list comprehension
  --> src/mdtest_snippet.py:17:5
   |
17 |   any([  # lbracket comment
   |  _____^
18 | |         # second line comment
19 | |         i.bit_count() for i in range(5)  # rbracket comment
20 | |     ]  # rpar comment
   | |_____^
help: Remove unnecessary comprehension
   |
16 | # snapshot: unnecessary-comprehension-in-any-or-all
   - any([  # lbracket comment
   -         # second line comment
   -         i.bit_count() for i in range(5)  # rbracket comment
   -     ]  # rpar comment
17 + any(
18 + # lbracket comment
19 + # second line comment
20 + i.bit_count() for i in range(5)  # rbracket comment  # rpar comment
21 | )
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

## Accepted calls

Generator expressions are already lazy.

```py
all(x.id for x in bar)
any(x.id for x in bar)
all((x.id for x in bar))
```

## Async comprehensions

Comprehensions that contain `await` or iterate asynchronously are accepted ([#12891](https://github.com/astral-sh/ruff/issues/12891)).

```py
async def f() -> bool:
    return all([await use_greeting(greeting) for greeting in await greetings()])


from collections.abc import AsyncGenerator


async def test() -> None:
    async def async_gen() -> AsyncGenerator[bool, None]:
        yield True

    assert all([v async for v in async_gen()])  # OK
```
