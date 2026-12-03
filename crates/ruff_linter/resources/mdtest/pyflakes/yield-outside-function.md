# `yield-outside-function` (`F704`)

```toml
target-version = "py315"
lint.select = ["F704"]
```

## Expression scopes

A `yield` inside a function is accepted.

```py
def f() -> int:
    yield 1
```

A class body does not provide a function scope for `yield`.

```py
class Foo:
    yield 2  # snapshot: yield-outside-function
```

```snapshot
error[F704]: `yield` statement outside of a function
 --> src/mdtest_snippet.py:4:5
  |
4 |     yield 2  # snapshot: yield-outside-function
  |     ^^^^^^^
```

At module scope, Ruff reports `yield`, `yield from`, and `await` expressions.

```py
yield 3  # error: [yield-outside-function] "`yield` statement outside of a function"
yield from 3  # snapshot: yield-outside-function
await f()  # snapshot: yield-outside-function
```

```snapshot
error[F704]: `yield from` statement outside of a function
 --> src/mdtest_snippet.py:6:1
  |
6 | yield from 3  # snapshot: yield-outside-function
  | ^^^^^^^^^^^^


error[F704]: `await` statement outside of a function
 --> src/mdtest_snippet.py:7:1
  |
7 | await f()  # snapshot: yield-outside-function
  | ^^^^^^^^^
```

The invalid yields in these local type aliases occur inside a function, so F704 does not report
them. The ordinary function yield is accepted.

```py
def _():
    # Invalid yield scopes; but not outside a function
    type X[T: (yield 1)] = int
    type Y = (yield 2)

    # Valid yield scope
    yield 3
```

An `await` in the element of a generator expression is accepted for both asynchronous and
synchronous generators.

```py
(await cor async for cor in f())  # ok
(await cor for cor in f())  # ok
```

An `await` in the element or key of a comprehension is reported, for list, set, and dictionary
comprehensions alike.

```py
[await cor async for cor in f()]  # snapshot: yield-outside-function
# error: [yield-outside-function] "`await` statement outside of a function"
{await cor async for cor in f()}
# error: [yield-outside-function] "`await` statement outside of a function"
{await cor: 1 async for cor in f()}
# error: [yield-outside-function] "`await` statement outside of a function"
[await cor for cor in f()]
# error: [yield-outside-function] "`await` statement outside of a function"
{await cor for cor in f()}
# error: [yield-outside-function] "`await` statement outside of a function"
{await cor: 1 for cor in f()}
```

```snapshot
error[F704]: `await` statement outside of a function
  --> src/mdtest_snippet.py:17:2
   |
17 | [await cor async for cor in f()]  # snapshot: yield-outside-function
   |  ^^^^^^^^^
```

The iterator of a generator expression is evaluated in its enclosing scope. An `await` in that
iterator, including inside a nested comprehension, is reported.

```py
(cor async for cor in await f())  # snapshot: yield-outside-function
(await cor async for cor in [await c for c in f()])  # snapshot: yield-outside-function
```

```snapshot
error[F704]: `await` statement outside of a function
  --> src/mdtest_snippet.py:28:23
   |
28 | (cor async for cor in await f())  # snapshot: yield-outside-function
   |                       ^^^^^^^^^


error[F704]: `await` statement outside of a function
  --> src/mdtest_snippet.py:29:30
   |
29 | (await cor async for cor in [await c for c in f()])  # snapshot: yield-outside-function
   |                              ^^^^^^^
```

A comprehension inside the generator element is evaluated in the generator scope and is
accepted.

```py
([await c for c in cor] async for cor in f())  # ok
```
