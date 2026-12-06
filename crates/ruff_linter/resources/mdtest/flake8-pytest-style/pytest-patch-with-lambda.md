# `pytest-patch-with-lambda` (`PT008`)

```toml
target-version = "py315"
lint.select = ["PT008"]
```

## Constant patch values

A lambda that returns a constant can be replaced by the patch API’s `return_value` argument. Ruff
recognizes both `mocker` and `module_mocker`, for `patch` and `patch.object`.

Other replacement values, explicit `return_value`, and lambdas that use one of their arguments are
not reported.

```py
mocker.patch("module.name", not_lambda)
module_mocker.patch("module.name", not_lambda)
mocker.patch.object(obj, "attr", not_lambda)
module_mocker.patch.object(obj, "attr", not_lambda)

mocker.patch("module.name", return_value=None)
module_mocker.patch("module.name", return_value=None)
mocker.patch.object(obj, "attr", return_value=None)
module_mocker.patch.object(obj, "attr", return_value=None)

mocker.patch("module.name", lambda x, y: x)
module_mocker.patch("module.name", lambda x, y: x)
mocker.patch.object(obj, "attr", lambda x, y: x)
module_mocker.patch.object(obj, "attr", lambda x, y: x)

mocker.patch("module.name", lambda *args: args)
module_mocker.patch("module.name", lambda *args: args)
mocker.patch.object(obj, "attr", lambda *args: args)
module_mocker.patch.object(obj, "attr", lambda *args: args)

mocker.patch("module.name", lambda **kwargs: kwargs)
module_mocker.patch("module.name", lambda **kwargs: kwargs)
mocker.patch.object(obj, "attr", lambda **kwargs: kwargs)
module_mocker.patch.object(obj, "attr", lambda **kwargs: kwargs)

mocker.patch("module.name", lambda x, /, y: x)
module_mocker.patch("module.name", lambda x, /, y: x)
mocker.patch.object(obj, "attr", lambda x, /, y: x)
module_mocker.patch.object(obj, "attr", lambda x, /, y: x)
```

A parameterless lambda returning `None` is reported for each patch receiver.

```py
# snapshot: pytest-patch-with-lambda
mocker.patch("module.name", lambda: None)
# snapshot: pytest-patch-with-lambda
module_mocker.patch("module.name", lambda: None)
# snapshot: pytest-patch-with-lambda
mocker.patch.object(obj, "attr", lambda: None)
# snapshot: pytest-patch-with-lambda
module_mocker.patch.object(obj, "attr", lambda: None)
```

```snapshot
error[PT008]: Use `return_value=` instead of patching with `lambda`
  --> src/mdtest_snippet.py:31:1
   |
31 | mocker.patch("module.name", lambda: None)
   | ^^^^^^^^^^^^


error[PT008]: Use `return_value=` instead of patching with `lambda`
  --> src/mdtest_snippet.py:33:1
   |
33 | module_mocker.patch("module.name", lambda: None)
   | ^^^^^^^^^^^^^^^^^^^


error[PT008]: Use `return_value=` instead of patching with `lambda`
  --> src/mdtest_snippet.py:35:1
   |
35 | mocker.patch.object(obj, "attr", lambda: None)
   | ^^^^^^^^^^^^^^^^^^^


error[PT008]: Use `return_value=` instead of patching with `lambda`
  --> src/mdtest_snippet.py:37:1
   |
37 | module_mocker.patch.object(obj, "attr", lambda: None)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The same check applies when the lambda accepts ordinary or variadic arguments but does not use
them in its return value.

```py
# error: [pytest-patch-with-lambda] "Use `return_value=` instead of patching with `lambda`"
mocker.patch("module.name", lambda x, y: None)
# error: [pytest-patch-with-lambda] "Use `return_value=` instead of patching with `lambda`"
module_mocker.patch("module.name", lambda x, y: None)
# error: [pytest-patch-with-lambda] "Use `return_value=` instead of patching with `lambda`"
mocker.patch.object(obj, "attr", lambda x, y: None)
# error: [pytest-patch-with-lambda] "Use `return_value=` instead of patching with `lambda`"
module_mocker.patch.object(obj, "attr", lambda x, y: None)

# error: [pytest-patch-with-lambda] "Use `return_value=` instead of patching with `lambda`"
mocker.patch("module.name", lambda *args, **kwargs: None)
# error: [pytest-patch-with-lambda] "Use `return_value=` instead of patching with `lambda`"
module_mocker.patch("module.name", lambda *args, **kwargs: None)
# error: [pytest-patch-with-lambda] "Use `return_value=` instead of patching with `lambda`"
mocker.patch.object(obj, "attr", lambda *args, **kwargs: None)
# error: [pytest-patch-with-lambda] "Use `return_value=` instead of patching with `lambda`"
module_mocker.patch.object(obj, "attr", lambda *args, **kwargs: None)
```
