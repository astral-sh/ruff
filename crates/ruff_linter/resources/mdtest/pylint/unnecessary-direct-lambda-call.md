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
