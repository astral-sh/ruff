# `function-uses-loop-variable` (`B023`)

```toml
target-version = "py315"
lint.select = ["B023"]
```

## Late-bound loop variables

A function defined in a loop can read the value of a variable from a later iteration. Ruff reports
captured names that are assigned by the loop body as well as the iteration target. Function
parameters, explicit default-value captures and names that the loop does not assign are not
reported.

```py
functions = []
z = 0

for x in range(3):
    y = x + 1
    # Subject to late-binding problems
    # snapshot: function-uses-loop-variable
    functions.append(lambda: x)
    # snapshot: function-uses-loop-variable
    functions.append(lambda: y)  # not just the loop var

    def f_bad_1():
        # snapshot: function-uses-loop-variable
        return x

    # Actually OK
    functions.append(lambda x: x * 2)
    functions.append(lambda x=x: x)
    functions.append(lambda: z)  # OK because not assigned in the loop

    def f_ok_1(x):
        return x * 2
```

```snapshot
error[B023]: Function definition does not bind loop variable `x`
 --> src/mdtest_snippet.py:8:30
  |
8 |     functions.append(lambda: x)
  |                              ^

error[B023]: Function definition does not bind loop variable `y`
  --> src/mdtest_snippet.py:10:30
   |
10 |     functions.append(lambda: y)  # not just the loop var
   |                              ^

error[B023]: Function definition does not bind loop variable `x`
  --> src/mdtest_snippet.py:14:16
   |
14 |         return x
   |                ^
```

Comprehensions and asynchronous loops introduce the same late-binding risk.

```py
def check_inside_functions_too():
    # snapshot: function-uses-loop-variable
    ls = [lambda: x for x in range(2)]
    # error: [function-uses-loop-variable] "Function definition does not bind loop variable `x`"
    st = {lambda: x for x in range(2)}
    # error: [function-uses-loop-variable] "Function definition does not bind loop variable `x`"
    gn = (lambda: x for x in range(2))
    # snapshot: function-uses-loop-variable
    dt = {x: lambda: x for x in range(2)}


async def pointless_async_iterable():
    yield 1


async def container_for_problems():
    async for x in pointless_async_iterable():
        # snapshot: function-uses-loop-variable
        functions.append(lambda: x)

    # snapshot: function-uses-loop-variable
    [lambda: x async for x in pointless_async_iterable()]
```

```snapshot
error[B023]: Function definition does not bind loop variable `x`
  --> src/mdtest_snippet.py:25:19
   |
25 |     ls = [lambda: x for x in range(2)]
   |                   ^

error[B023]: Function definition does not bind loop variable `x`
  --> src/mdtest_snippet.py:31:22
   |
31 |     dt = {x: lambda: x for x in range(2)}
   |                      ^

error[B023]: Function definition does not bind loop variable `x`
  --> src/mdtest_snippet.py:41:34
   |
41 |         functions.append(lambda: x)
   |                                  ^

error[B023]: Function definition does not bind loop variable `x`
  --> src/mdtest_snippet.py:44:14
   |
44 |     [lambda: x async for x in pointless_async_iterable()]
   |              ^
```

Assignments, augmented assignments and annotations inside a `while` loop can all supply captured
variables. A name defined later in the iteration is still late bound.

```py
a = 10
b = 0
while True:
    a = a_ = a - 1
    b += 1
    # snapshot: function-uses-loop-variable
    functions.append(lambda: a)
    # snapshot: function-uses-loop-variable
    functions.append(lambda: a_)
    # snapshot: function-uses-loop-variable
    functions.append(lambda: b)
    # snapshot: function-uses-loop-variable
    functions.append(lambda: c)  # error, but not a name error due to late binding
    c: bool = a > 3
    if not c:
        break
```

```snapshot
error[B023]: Function definition does not bind loop variable `a`
  --> src/mdtest_snippet.py:51:30
   |
51 |     functions.append(lambda: a)
   |                              ^

error[B023]: Function definition does not bind loop variable `a_`
  --> src/mdtest_snippet.py:53:30
   |
53 |     functions.append(lambda: a_)
   |                              ^^

error[B023]: Function definition does not bind loop variable `b`
  --> src/mdtest_snippet.py:55:30
   |
55 |     functions.append(lambda: b)
   |                              ^

error[B023]: Function definition does not bind loop variable `c`
  --> src/mdtest_snippet.py:57:30
   |
57 |     functions.append(lambda: c)  # error, but not a name error due to late binding
   |                              ^
```

Nested loops report each captured name once. A comprehension inside a nested function can capture
the outer variable without treating its own iteration variable as an outer capture.

```py
# Nested loops should not duplicate reports
for j in range(2):
    for k in range(3):
        # snapshot: function-uses-loop-variable
        # snapshot: function-uses-loop-variable
        lambda: j * k


for j, k, l in [(1, 2, 3)]:

    def f():
        j = None  # OK because it's an assignment
        # snapshot: function-uses-loop-variable
        [l for k in range(2)]  # error for l, not for k

        assert a and functions

    a.attribute = 1  # modifying an attribute doesn't make it a loop variable
    functions[0] = lambda: None  # same for an element
```

```snapshot
error[B023]: Function definition does not bind loop variable `j`
  --> src/mdtest_snippet.py:66:17
   |
66 |         lambda: j * k
   |                 ^

error[B023]: Function definition does not bind loop variable `k`
  --> src/mdtest_snippet.py:66:21
   |
66 |         lambda: j * k
   |                     ^

error[B023]: Function definition does not bind loop variable `l`
  --> src/mdtest_snippet.py:74:10
   |
74 |         [l for k in range(2)]  # error for l, not for k
   |          ^
```

Default arguments bind their values immediately. An f-string inside a late-bound lambda still
reads the captured variable; names assigned inside the function instead belong to that function.

```py
for var in range(2):

    def explicit_capture(captured=var):
        return captured


for i in range(3):
    # snapshot: function-uses-loop-variable
    lambda: f"{i}"


# `query` is defined in the function, so also defining it in the loop should be OK.
for name in ["a", "b"]:
    query = name

    def myfunc(x):
        query = x
        query_post = x
        _ = query
        _ = query_post

    query_post = name  # in case iteration order matters
```

```snapshot
error[B023]: Function definition does not bind loop variable `i`
  --> src/mdtest_snippet.py:88:16
   |
88 |     lambda: f"{i}"
   |                ^
```

Independent comprehension scopes do not make unrelated names into late-bound captures.

```py
# Bug here because two dict comprehensions reference `name`, one of which is inside
# the lambda.  This should be totally fine, of course.
_ = {
    k: v
    for k, v in reduce(
        lambda data, event: merge_mappings(
            [data, {name: f(caches, data, event) for name, f in xx}]
        ),
        events,
        {name: getattr(group, name) for name in yy},
    ).items()
    if k in backfill_fields
}
```

A lambda placed in a collection is not immediately consumed simply because the collection reaches
`min`, `sorted`, `filter` or `reduce`.

A directly supplied key function or a lambda immediately consumed by a terminal operation is not
reported.

```py
# OK to define lambdas if they're immediately consumed, typically as the `key=`
# argument or in a consumed `filter()` (even if a comprehension is better style)
for x in range(2):
    # It's not a complete get-out-of-linting-free construct - these should fail:
    # snapshot: function-uses-loop-variable
    min([None, lambda: x], key=repr)
    # error: [function-uses-loop-variable] "Function definition does not bind loop variable `x`"
    sorted([None, lambda: x], key=repr)
    # snapshot: function-uses-loop-variable
    any(filter(bool, [None, lambda: x]))
    # error: [function-uses-loop-variable] "Function definition does not bind loop variable `x`"
    list(filter(bool, [None, lambda: x]))
    # error: [function-uses-loop-variable] "Function definition does not bind loop variable `x`"
    all(reduce(bool, [None, lambda: x]))

    # But all these should be OK:
    min(range(3), key=lambda y: x * y)
    max(range(3), key=lambda y: x * y)
    sorted(range(3), key=lambda y: x * y)

    any(map(lambda y: x < y, range(3)))
    all(map(lambda y: x < y, range(3)))
    set(map(lambda y: x < y, range(3)))
    list(map(lambda y: x < y, range(3)))
    tuple(map(lambda y: x < y, range(3)))
    sorted(map(lambda y: x < y, range(3)))
    frozenset(map(lambda y: x < y, range(3)))

    any(filter(lambda y: x < y, range(3)))
    all(filter(lambda y: x < y, range(3)))
    set(filter(lambda y: x < y, range(3)))
    list(filter(lambda y: x < y, range(3)))
    tuple(filter(lambda y: x < y, range(3)))
    sorted(filter(lambda y: x < y, range(3)))
    frozenset(filter(lambda y: x < y, range(3)))

    any(reduce(lambda y: x | y, range(3)))
    all(reduce(lambda y: x | y, range(3)))
    set(reduce(lambda y: x | y, range(3)))
    list(reduce(lambda y: x | y, range(3)))
    tuple(reduce(lambda y: x | y, range(3)))
    sorted(reduce(lambda y: x | y, range(3)))
    frozenset(reduce(lambda y: x | y, range(3)))

    import functools

    any(functools.reduce(lambda y: x | y, range(3)))
    all(functools.reduce(lambda y: x | y, range(3)))
    set(functools.reduce(lambda y: x | y, range(3)))
    list(functools.reduce(lambda y: x | y, range(3)))
    tuple(functools.reduce(lambda y: x | y, range(3)))
    sorted(functools.reduce(lambda y: x | y, range(3)))
    frozenset(functools.reduce(lambda y: x | y, range(3)))
```

```snapshot
error[B023]: Function definition does not bind loop variable `x`
   --> src/mdtest_snippet.py:120:24
    |
120 |     min([None, lambda: x], key=repr)
    |                        ^

error[B023]: Function definition does not bind loop variable `x`
   --> src/mdtest_snippet.py:124:37
    |
124 |     any(filter(bool, [None, lambda: x]))
    |                                     ^
```

Returning a lambda directly exits the loop before another iteration; wrapping it in a list still
receives the warning here, as does a comprehension-created lambda in the returned list.

```py
# OK because the lambda which references a loop variable is defined in a `return`
# statement, and after we return the loop variable can't be redefined.
# In principle we could do something fancy with `break`, but it's not worth it.
def iter_f(names):
    for name in names:
        if exists(name):
            return lambda: name if exists(name) else None

        if foo(name):
            # snapshot: function-uses-loop-variable
            return [lambda: name]  # known false alarm

        if False:
            # snapshot: function-uses-loop-variable
            return [lambda: i for i in range(3)]
```

```snapshot
error[B023]: Function definition does not bind loop variable `name`
   --> src/mdtest_snippet.py:178:29
    |
178 |             return [lambda: name]  # known false alarm
    |                             ^^^^

error[B023]: Function definition does not bind loop variable `i`
   --> src/mdtest_snippet.py:182:29
    |
182 |             return [lambda: i for i in range(3)]
    |                             ^
```

Nested functions can capture a value already bound by a default argument. An immediately invoked
lambda does not escape the current iteration.

```py
for val in range(3):

    def make_func(val=val):
        def tmp():
            return print(val)

        return tmp

    funcs.append(make_func())


# OK because the lambda is immediately invoked (IIFE pattern).
# The closure is consumed right away, so late-binding is not a concern.
for i in range(3):
    (lambda: i)()
    (lambda x=i: x)()
    print((lambda: i)())
    result = (lambda i=i: i * 2)()
```

## Functions called in the same iteration

A function that is only called in the iteration that defines it can't observe values from a later
iteration.

```py
def direct_call(size):
    result = []
    for i in range(size):
        square = i**2

        def append_to_result():
            result.append(square)

        append_to_result()
    return result


def nested_and_recursive_calls(size):
    for i in range(size):

        def countdown(n):
            return i + countdown(n - 1) if n else 0

        if i:
            print(countdown(2))


def while_loop():
    n = 0
    while n < 3:
        n += 1

        def current():
            return n

        print(current())
```

Any other use of the function could defer the call.

```py
def returned():
    for i in range(3):

        def f():
            return i  # error: [function-uses-loop-variable]

        f()
    return f


def stored(functions):
    for i in range(3):

        def f():
            return i  # error: [function-uses-loop-variable]

        f()
        functions.append(f)


def called_from_lambda(functions):
    for i in range(3):

        def f():
            return i  # error: [function-uses-loop-variable]

        functions.append(lambda: f())


def decorated(register):
    for i in range(3):

        @register
        def f():
            return i  # error: [function-uses-loop-variable]

        f()


def unused():
    for i in range(3):

        def f():
            return i  # error: [function-uses-loop-variable]
```

A call outside the statements that follow the definition can use a function from an earlier
iteration.

```py
def after_the_loop():
    for i in range(3):

        def f():
            return i  # error: [function-uses-loop-variable]

        print(f())

    f()


def conditionally_defined():
    for i in range(3):
        if i == 0:

            def f():
                return i  # error: [function-uses-loop-variable]

        f()


def called_before_redefinition():
    f = None
    for i in range(3):
        if f:
            f()

        def f():
            return i  # error: [function-uses-loop-variable]

        f()


def stored_before_deletion(functions):
    def f(): ...

    for i in range(3):
        functions.append(f)
        del f

        def f():
            return i  # error: [function-uses-loop-variable]

        f()
```

Calling the function isn't enough if part of its body runs later.

```py
def returns_closure(functions):
    for i in range(3):

        def f():
            return lambda: i  # error: [function-uses-loop-variable]

        functions.append(f())


def generator(iterators):
    for i in range(3):

        def f():
            yield i  # error: [function-uses-loop-variable]

        iterators.append(f())


def generator_expression(iterators):
    for i in range(3):

        def f():
            return (i for _ in range(2))  # error: [function-uses-loop-variable]

        iterators.append(f())


async def coroutine(coroutines):
    for i in range(3):

        async def f():
            return i  # error: [function-uses-loop-variable]

        coroutines.append(f())
```
