# `unnecessary-direct-lambda-call` (`PLC3002`)

```toml
target-version = "py315"
lint.select = ["PLC3002"]
```

## Immediately called lambdas

Ruff reports a lambda expression called directly, including one nested inside another call.

<!-- fmt:off -->

```py
y = (lambda x: x**2 + 2*x + 1)(a)  # snapshot: unnecessary-direct-lambda-call
# snapshot: unnecessary-direct-lambda-call
# error: 30 [unnecessary-direct-lambda-call] "Lambda expression called directly. Execute the expression inline instead."
y = max((lambda x: x**2)(a), (lambda x: x+1)(a))
```

```snapshot
error[PLC3002]: Lambda expression called directly. Execute the expression inline instead.
 --> src/mdtest_snippet.py:1:5
  |
1 | y = (lambda x: x**2 + 2*x + 1)(a)  # snapshot: unnecessary-direct-lambda-call
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[PLC3002]: Lambda expression called directly. Execute the expression inline instead.
 --> src/mdtest_snippet.py:4:9
  |
4 | y = max((lambda x: x**2)(a), (lambda x: x+1)(a))
  |         ^^^^^^^^^^^^^^^^^^^
```

<!-- fmt:on -->

## Module- and function-scope comprehensions

Outside class scope, bindings are directly visible inside comprehensions, so an immediately called
lambda is still unnecessary.

```py
GLOBAL_VAR = 1

y = (lambda test: [_ for _ in [1] if test])(a)  # error: [unnecessary-direct-lambda-call]


def func():
    x = 1
    return (lambda test: [_ for _ in [1] if test])(x)  # error: [unnecessary-direct-lambda-call]
```

## Class-scope lambda captures

Class-scope bindings are not visible inside comprehensions or nested scopes, so capturing them via
an immediately called lambda is not flagged.

```py
class ClassScopeCaptures:
    x = 1
    items = [1, 2, 3]
    _re = object()

    y1 = (lambda test: [_ for _ in [1] if test])(x)
    y2 = (lambda m: [kv for kv in language.choices if m(kv[0])])(_re.match)
    y3 = (lambda m: [kv for kv in language.choices if m(kv[0])])(unresolved_re.match)
    y4 = (lambda v: {v for _ in [1]})(x)
    y5 = (lambda v: {k: v for k in [1]})(x)
    y6 = (lambda v: (v for _ in [1]))(x)
    y7 = (lambda v: (lambda: v))(x)
    y8 = (lambda v: [_ for _ in [1] for _ in [v]])(x)
    y9 = (lambda v: [i for i in [j for j in [1] if v]])(x)
    y10 = (lambda test=x: [_ for _ in [1] if test])()
    y11 = (lambda test: [_ for _ in [1] if test])(test=x)
    y12 = (lambda *args: [_ for _ in [1] if args])(*items)
    y13 = (lambda **kwargs: [_ for _ in [1] if kwargs])(**{"k": x})
    y14 = [i for i in (lambda v: [j for j in [1] if v])(x)]
```

When the lambda in class scope does not need to capture a class-scope binding for a nested scope,
it can still be safely inlined and is flagged.

```py
GLOBAL_VAR = 1


class ClassScopeInlineable:
    x = 1
    items = [1, 2, 3]

    z1 = (lambda x: x + 1)(1)  # error: [unnecessary-direct-lambda-call]
    z2 = (lambda v: v + 1)(x)  # error: [unnecessary-direct-lambda-call]
    z3 = (lambda xs: [i for i in xs])(items)  # error: [unnecessary-direct-lambda-call]
    z4 = (lambda: [_ for _ in [1]])()  # error: [unnecessary-direct-lambda-call]
    z5 = (lambda v: [_ for _ in [1] if v])(1)  # error: [unnecessary-direct-lambda-call]
    z6 = (lambda v: [_ for _ in [1] if v])(GLOBAL_VAR)  # error: [unnecessary-direct-lambda-call]
    z7 = (lambda v: [v(i) for i in range(5)])(str)  # error: [unnecessary-direct-lambda-call]
    z8 = (lambda fn: [fn(i) for i in [1, 2]])(lambda v: v + 1)  # error: [unnecessary-direct-lambda-call]
    z9 = (lambda x: [x for x in [1, 2]])(x)  # error: [unnecessary-direct-lambda-call]
    # error: [unnecessary-direct-lambda-call]
    # error: [unnecessary-direct-lambda-call]
    z10 = (lambda v: (lambda v: v)(2))(x)
    z11 = [(lambda v: [j for j in [1] if v])(1) for _ in [1]]  # error: [unnecessary-direct-lambda-call]
```
