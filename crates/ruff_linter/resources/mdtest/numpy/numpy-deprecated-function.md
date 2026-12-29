# `numpy-deprecated-function` (`NPY003`)

```toml
target-version = "py315"
lint.select = ["NPY003"]
```

## Qualified calls

Deprecated NumPy functions are replaced with their supported equivalents on the same module.

```py
def func():
    import numpy as np

    # snapshot: numpy-deprecated-function
    np.round_(np.random.rand(5, 5), 2)
```

```snapshot
error[NPY003]: `np.round_` is deprecated; use `np.round` instead
 --> src/mdtest_snippet.py:5:5
  |
5 |     np.round_(np.random.rand(5, 5), 2)
  |     ^^^^^^^^^
help: Replace with `np.round`
  |
4 |     # snapshot: numpy-deprecated-function
  -     np.round_(np.random.rand(5, 5), 2)
5 +     np.round(np.random.rand(5, 5), 2)
6 | def func():
  |
```

```py
def func():
    import numpy as np

    # snapshot: numpy-deprecated-function
    np.product(np.random.rand(5, 5))
```

```snapshot
error[NPY003]: `np.product` is deprecated; use `np.prod` instead
  --> src/mdtest_snippet.py:10:5
   |
10 |     np.product(np.random.rand(5, 5))
   |     ^^^^^^^^^^
help: Replace with `np.prod`
   |
9  |     # snapshot: numpy-deprecated-function
   -     np.product(np.random.rand(5, 5))
10 +     np.prod(np.random.rand(5, 5))
11 | def func():
   |
```

```py
def func():
    import numpy as np

    # snapshot: numpy-deprecated-function
    np.cumproduct(np.random.rand(5, 5))
```

```snapshot
error[NPY003]: `np.cumproduct` is deprecated; use `np.cumprod` instead
  --> src/mdtest_snippet.py:15:5
   |
15 |     np.cumproduct(np.random.rand(5, 5))
   |     ^^^^^^^^^^^^^
help: Replace with `np.cumprod`
   |
14 |     # snapshot: numpy-deprecated-function
   -     np.cumproduct(np.random.rand(5, 5))
15 +     np.cumprod(np.random.rand(5, 5))
16 | def func():
   |
```

```py
def func():
    import numpy as np

    # snapshot: numpy-deprecated-function
    np.sometrue(np.random.rand(5, 5))
```

```snapshot
error[NPY003]: `np.sometrue` is deprecated; use `np.any` instead
  --> src/mdtest_snippet.py:20:5
   |
20 |     np.sometrue(np.random.rand(5, 5))
   |     ^^^^^^^^^^^
help: Replace with `np.any`
   |
19 |     # snapshot: numpy-deprecated-function
   -     np.sometrue(np.random.rand(5, 5))
20 +     np.any(np.random.rand(5, 5))
21 | def func():
   |
```

```py
def func():
    import numpy as np

    # snapshot: numpy-deprecated-function
    np.alltrue(np.random.rand(5, 5))
```

```snapshot
error[NPY003]: `np.alltrue` is deprecated; use `np.all` instead
  --> src/mdtest_snippet.py:25:5
   |
25 |     np.alltrue(np.random.rand(5, 5))
   |     ^^^^^^^^^^
help: Replace with `np.all`
   |
24 |     # snapshot: numpy-deprecated-function
   -     np.alltrue(np.random.rand(5, 5))
25 +     np.all(np.random.rand(5, 5))
   |
```

## Direct imports

When the deprecated function is imported directly, the fix adds an import for its replacement and updates the call.

```py
def func():
    from numpy import round_, product, cumproduct, sometrue, alltrue

    # snapshot: numpy-deprecated-function
    round_(np.random.rand(5, 5), 2)
```

```snapshot
error[NPY003]: `np.round_` is deprecated; use `np.round` instead
 --> src/mdtest_snippet.py:5:5
  |
5 |     round_(np.random.rand(5, 5), 2)
  |     ^^^^^^
help: Replace with `np.round`
  |
1 + from numpy import round
2 | def func():
3 |     from numpy import round_, product, cumproduct, sometrue, alltrue
4 |
5 |     # snapshot: numpy-deprecated-function
  -     round_(np.random.rand(5, 5), 2)
6 +     round(np.random.rand(5, 5), 2)
7 | def func():
  |
```

```py
def func():
    from numpy import round_, product, cumproduct, sometrue, alltrue

    # snapshot: numpy-deprecated-function
    product(np.random.rand(5, 5))
```

```snapshot
error[NPY003]: `np.product` is deprecated; use `np.prod` instead
  --> src/mdtest_snippet.py:10:5
   |
10 |     product(np.random.rand(5, 5))
   |     ^^^^^^^
help: Replace with `np.prod`
   |
1  + from numpy import prod
2  | def func():
--------------------------------------------------------------------------------
10 |     # snapshot: numpy-deprecated-function
   -     product(np.random.rand(5, 5))
11 +     prod(np.random.rand(5, 5))
12 | def func():
   |
```

```py
def func():
    from numpy import round_, product, cumproduct, sometrue, alltrue

    # snapshot: numpy-deprecated-function
    cumproduct(np.random.rand(5, 5))
```

```snapshot
error[NPY003]: `np.cumproduct` is deprecated; use `np.cumprod` instead
  --> src/mdtest_snippet.py:15:5
   |
15 |     cumproduct(np.random.rand(5, 5))
   |     ^^^^^^^^^^
help: Replace with `np.cumprod`
   |
1  + from numpy import cumprod
2  | def func():
--------------------------------------------------------------------------------
15 |     # snapshot: numpy-deprecated-function
   -     cumproduct(np.random.rand(5, 5))
16 +     cumprod(np.random.rand(5, 5))
17 | def func():
   |
```

```py
def func():
    from numpy import round_, product, cumproduct, sometrue, alltrue

    # snapshot: numpy-deprecated-function
    sometrue(np.random.rand(5, 5))
```

```snapshot
error[NPY003]: `np.sometrue` is deprecated; use `np.any` instead
  --> src/mdtest_snippet.py:20:5
   |
20 |     sometrue(np.random.rand(5, 5))
   |     ^^^^^^^^
help: Replace with `np.any`
   |
1  + from numpy import any
2  | def func():
--------------------------------------------------------------------------------
20 |     # snapshot: numpy-deprecated-function
   -     sometrue(np.random.rand(5, 5))
21 +     any(np.random.rand(5, 5))
22 | def func():
   |
```

```py
def func():
    from numpy import round_, product, cumproduct, sometrue, alltrue

    # snapshot: numpy-deprecated-function
    alltrue(np.random.rand(5, 5))
```

```snapshot
error[NPY003]: `np.alltrue` is deprecated; use `np.all` instead
  --> src/mdtest_snippet.py:25:5
   |
25 |     alltrue(np.random.rand(5, 5))
   |     ^^^^^^^
help: Replace with `np.all`
   |
1  + from numpy import all
2  | def func():
--------------------------------------------------------------------------------
25 |     # snapshot: numpy-deprecated-function
   -     alltrue(np.random.rand(5, 5))
26 +     all(np.random.rand(5, 5))
   |
```
