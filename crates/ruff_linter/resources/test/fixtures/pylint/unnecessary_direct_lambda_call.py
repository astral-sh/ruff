"""Test unnecessary direct calls to lambda expressions."""
# pylint: disable=undefined-variable, line-too-long

y = (lambda x: x**2 + 2*x + 1)(a)  # [unnecessary-direct-lambda-call]
y = max((lambda x: x**2)(a), (lambda x: x+1)(a))  # [unnecessary-direct-lambda-call,unnecessary-direct-lambda-call]
y = (lambda test: [_ for _ in [1] if test])(a)  # [unnecessary-direct-lambda-call]

GLOBAL_VAR = 1


def func():
    x = 1
    return (lambda test: [_ for _ in [1] if test])(x)  # [unnecessary-direct-lambda-call]


class ClassScopeCaptures:
    x = 1
    items = [1, 2, 3]
    _re = object()

    # OK: class-scope bindings are not visible inside comprehensions or nested scopes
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

    # Errors: lambda can be safely inlined in class scope
    z1 = (lambda x: x + 1)(1)  # [unnecessary-direct-lambda-call]
    z2 = (lambda v: v + 1)(x)  # [unnecessary-direct-lambda-call]
    z3 = (lambda xs: [i for i in xs])(items)  # [unnecessary-direct-lambda-call]
    z4 = (lambda: [_ for _ in [1]])()  # [unnecessary-direct-lambda-call]
    z5 = (lambda v: [_ for _ in [1] if v])(1)  # [unnecessary-direct-lambda-call]
    z6 = (lambda v: [_ for _ in [1] if v])(GLOBAL_VAR)  # [unnecessary-direct-lambda-call]
    z7 = (lambda v: [v(i) for i in range(5)])(str)  # [unnecessary-direct-lambda-call]
    z8 = (lambda fn: [fn(i) for i in [1, 2]])(lambda v: v + 1)  # [unnecessary-direct-lambda-call]
    z9 = (lambda x: [x for x in [1, 2]])(x)  # [unnecessary-direct-lambda-call]
    z10 = (lambda v: (lambda v: v)(2))(x)  # [unnecessary-direct-lambda-call]
    z11 = [(lambda v: [j for j in [1] if v])(1) for _ in [1]]  # [unnecessary-direct-lambda-call]
