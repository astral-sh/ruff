# `unnecessary-lambda` (`PLW0108`)

```toml
target-version = "py315"
lint.select = ["PLW0108"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Forwarding calls through lambdas

A lambda that simply forwards its parameters to a callable may be replaced by that callable. Ruff
marks the fix unsafe; trailing comments remain.

```py
# snapshot: unnecessary-lambda
_ = lambda: print()  # [unnecessary-lambda]
# snapshot: unnecessary-lambda
_ = lambda x, y: min(x, y)  # [unnecessary-lambda]
```

```snapshot
error[PLW0108]: Lambda may be unnecessary; consider inlining inner function
 --> src/mdtest_snippet.py:2:5
  |
2 | _ = lambda: print()  # [unnecessary-lambda]
  |     ^^^^^^^^^^^^^^^
help: Inline function call
  |
1 | # snapshot: unnecessary-lambda
  - _ = lambda: print()  # [unnecessary-lambda]
2 + _ = print  # [unnecessary-lambda]
3 | # snapshot: unnecessary-lambda
  |
note: This is an unsafe fix and may change runtime behavior

error[PLW0108]: Lambda may be unnecessary; consider inlining inner function
 --> src/mdtest_snippet.py:4:5
  |
4 | _ = lambda x, y: min(x, y)  # [unnecessary-lambda]
  |     ^^^^^^^^^^^^^^^^^^^^^^
help: Inline function call
  |
3 | # snapshot: unnecessary-lambda
  - _ = lambda x, y: min(x, y)  # [unnecessary-lambda]
4 + _ = min  # [unnecessary-lambda]
5 | # snapshot: unnecessary-lambda
  |
note: This is an unsafe fix and may change runtime behavior
```

The forwarding check handles positional and keyword variadics, alone or alongside ordinary
parameters.

```py
# snapshot: unnecessary-lambda
_ = lambda *args: f(*args)  # [unnecessary-lambda]
# snapshot: unnecessary-lambda
_ = lambda **kwargs: f(**kwargs)  # [unnecessary-lambda]
# snapshot: unnecessary-lambda
_ = lambda *args, **kwargs: f(*args, **kwargs)  # [unnecessary-lambda]
# snapshot: unnecessary-lambda
_ = lambda x, y, z, *args, **kwargs: f(x, y, z, *args, **kwargs)  # [unnecessary-lambda]
```

```snapshot
error[PLW0108]: Lambda may be unnecessary; consider inlining inner function
 --> src/mdtest_snippet.py:6:5
  |
6 | _ = lambda *args: f(*args)  # [unnecessary-lambda]
  |     ^^^^^^^^^^^^^^^^^^^^^^
help: Inline function call
  |
5 | # snapshot: unnecessary-lambda
  - _ = lambda *args: f(*args)  # [unnecessary-lambda]
6 + _ = f  # [unnecessary-lambda]
7 | # snapshot: unnecessary-lambda
  |
note: This is an unsafe fix and may change runtime behavior

error[PLW0108]: Lambda may be unnecessary; consider inlining inner function
 --> src/mdtest_snippet.py:8:5
  |
8 | _ = lambda **kwargs: f(**kwargs)  # [unnecessary-lambda]
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Inline function call
  |
7 | # snapshot: unnecessary-lambda
  - _ = lambda **kwargs: f(**kwargs)  # [unnecessary-lambda]
8 + _ = f  # [unnecessary-lambda]
9 | # snapshot: unnecessary-lambda
  |
note: This is an unsafe fix and may change runtime behavior

error[PLW0108]: Lambda may be unnecessary; consider inlining inner function
  --> src/mdtest_snippet.py:10:5
   |
10 | _ = lambda *args, **kwargs: f(*args, **kwargs)  # [unnecessary-lambda]
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Inline function call
   |
9  | # snapshot: unnecessary-lambda
   - _ = lambda *args, **kwargs: f(*args, **kwargs)  # [unnecessary-lambda]
10 + _ = f  # [unnecessary-lambda]
11 | # snapshot: unnecessary-lambda
   |
note: This is an unsafe fix and may change runtime behavior

error[PLW0108]: Lambda may be unnecessary; consider inlining inner function
  --> src/mdtest_snippet.py:12:5
   |
12 | _ = lambda x, y, z, *args, **kwargs: f(x, y, z, *args, **kwargs)  # [unnecessary-lambda]
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Inline function call
   |
11 | # snapshot: unnecessary-lambda
   - _ = lambda x, y, z, *args, **kwargs: f(x, y, z, *args, **kwargs)  # [unnecessary-lambda]
12 + _ = f  # [unnecessary-lambda]
13 | # snapshot: unnecessary-lambda
   |
note: This is an unsafe fix and may change runtime behavior
```

The replacement may itself be a call returning another callable.

```py
# snapshot: unnecessary-lambda
_ = lambda x: f(lambda x: x)(x)  # [unnecessary-lambda]
# error: 5 [unnecessary-lambda] "Lambda may be unnecessary; consider inlining inner function"
_ = lambda x, y: f(lambda x, y: x + y)(x, y)  # [unnecessary-lambda]
```

```snapshot
error[PLW0108]: Lambda may be unnecessary; consider inlining inner function
  --> src/mdtest_snippet.py:14:5
   |
14 | _ = lambda x: f(lambda x: x)(x)  # [unnecessary-lambda]
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Inline function call
   |
13 | # snapshot: unnecessary-lambda
   - _ = lambda x: f(lambda x: x)(x)  # [unnecessary-lambda]
14 + _ = f(lambda x: x)  # [unnecessary-lambda]
15 | # error: 5 [unnecessary-lambda] "Lambda may be unnecessary; consider inlining inner function"
   |
note: This is an unsafe fix and may change runtime behavior
```

A default parameter, a non-call body, or a chained method call is not reported.

```py
_ = lambda x=42: print(x)

_ = lambda x: x

_ = lambda: chained().call()
```

Variadic parameters must be forwarded exactly once under the matching name.

```py
_ = lambda **kwargs: f()
_ = lambda **kwargs: f(**kwargs, **kwargs)

_ = lambda **kwargs: f(**dict([("forty-two", 42)]))

_ = lambda **kwargs: f(**{1: 2})

_ = lambda *args: f()
_ = lambda *args: f(*args, *args)

_ = lambda *args: f(*list([3, 4]))
_ = lambda *args: f(*[3, 4])
```

Missing, reordered, shortened, or mismatched arguments are accepted by this check.

```py
_ = lambda x: f()
_ = lambda *x: f()
_ = lambda **x: f()

_ = lambda x, y: f(x)

_ = lambda x, y: f(y, x)

_ = lambda x: f(y)
```

Calls that depend on the lambda parameter as a callee, capture it in a nested lambda, or supply
additional keywords are not rewritten.

```py
_ = lambda x: x(x)
_ = lambda x, y: x(x, y)
_ = lambda x: z(lambda y: x + y)(x)

_ = lambda *args: f(*args, y=1)
_ = lambda *args: f(*args, y=x)
```

An assignment expression producing the callable can still be fixed; a more complex expression that
also rebinds the parameter is diagnosed without a fix
([#18675](https://github.com/astral-sh/ruff/issues/18675)).

```py
# snapshot: unnecessary-lambda
_ = lambda x: (string := str)(x)
# snapshot: unnecessary-lambda
_ = lambda x: ((x := 1) and str)(x)
```

```snapshot
error[PLW0108]: Lambda may be unnecessary; consider inlining inner function
  --> src/mdtest_snippet.py:50:5
   |
50 | _ = lambda x: (string := str)(x)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Inline function call
   |
49 | # snapshot: unnecessary-lambda
   - _ = lambda x: (string := str)(x)
50 + _ = (string := str)
51 | # snapshot: unnecessary-lambda
   |
note: This is an unsafe fix and may change runtime behavior

error[PLW0108]: Lambda may be unnecessary; consider inlining inner function
  --> src/mdtest_snippet.py:52:5
   |
52 | _ = lambda x: ((x := 1) and str)(x)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Inline function call
```
