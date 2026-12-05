# `global-statement` (`PLW0603`)

```toml
target-version = "py315"
lint.select = ["PLW0603"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Updating module bindings

The examples adapt Pylint’s [globals
fixture](https://github.com/PyCQA/pylint/blob/b70d2abd7fabe9bfd735a30b593b9cd5eaa36194/tests/functional/g/globals.py).
These names start as module bindings.

```py
CONSTANT = 1


def FUNC():
    pass


class CLASS:
    pass
```

Ruff reports a `global` declaration when a function updates the selected module binding.

```py
def fix_constant(value):
    """All this is ok, but try not to use `global` ;)"""
    # snapshot: global-statement
    global CONSTANT
    print(CONSTANT)
    CONSTANT = value
```

```snapshot
error[PLW0603]: Using the global statement to update `CONSTANT` is discouraged
  --> src/mdtest_snippet.py:13:12
   |
13 |     global CONSTANT
   |            ^^^^^^^^
```

Import and `from` import statements can update the declared global binding.

```py
def global_with_import():
    """Should only warn for global-statement when using `Import` node"""
    # snapshot: global-statement
    global sys
    import sys


def global_with_import_from():
    """Should only warn for global-statement when using `ImportFrom` node"""
    # snapshot: global-statement
    global namedtuple
    from collections import namedtuple
```

```snapshot
error[PLW0603]: Using the global statement to update `sys` is discouraged
  --> src/mdtest_snippet.py:19:12
   |
19 |     global sys
   |            ^^^


error[PLW0603]: Using the global statement to update `namedtuple` is discouraged
  --> src/mdtest_snippet.py:26:12
   |
26 |     global namedtuple
   |            ^^^^^^^^^^
```

Deleting a declared global or updating it with an augmented assignment is reported too.

```py
def global_del():
    """Deleting the global name prevents `global-variable-not-assigned`"""
    # error: 12 [global-statement] "Using the global statement to update `CONSTANT` is discouraged"
    global CONSTANT
    print(CONSTANT)
    del CONSTANT


def global_operator_assign():
    """Operator assigns should only throw a global statement error"""
    # error: 12 [global-statement] "Using the global statement to update `CONSTANT` is discouraged"
    global CONSTANT
    print(CONSTANT)
    CONSTANT += 1
```

A function definition can replace a declared global, including a previously defined function.

```py
def global_function_assign():
    """Function assigns should only throw a global statement error"""
    # error: 12 [global-statement] "Using the global statement to update `CONSTANT` is discouraged"
    global CONSTANT

    def CONSTANT():
        pass

    CONSTANT()


def override_func():
    """Overriding a function should only throw a global statement error"""
    # snapshot: global-statement
    global FUNC

    def FUNC():
        pass

    FUNC()
```

```snapshot
error[PLW0603]: Using the global statement to update `FUNC` is discouraged
  --> src/mdtest_snippet.py:56:12
   |
56 |     global FUNC
   |            ^^^^
```

A class definition can similarly replace a declared global class.

```py
def override_class():
    """Overriding a class should only throw a global statement error"""
    # snapshot: global-statement
    global CLASS

    class CLASS:
        pass

    CLASS()
```

```snapshot
error[PLW0603]: Using the global statement to update `CLASS` is discouraged
  --> src/mdtest_snippet.py:65:12
   |
65 |     global CLASS
   |            ^^^^^
```

Each update is reported, so two assignments produce two diagnostics at the same declaration.

```py
def multiple_assignment():
    """Should warn on every assignment."""
    # snapshot: global-statement
    # error: 12 [global-statement] "Using the global statement to update `CONSTANT` is discouraged"
    global CONSTANT
    CONSTANT = 1
    CONSTANT = 2
```

```snapshot
error[PLW0603]: Using the global statement to update `CONSTANT` is discouraged
  --> src/mdtest_snippet.py:75:12
   |
75 |     global CONSTANT
   |            ^^^^^^^^
```

A declaration without an update is accepted by this rule.

```py
def no_assignment():
    """Shouldn't warn"""
    global CONSTANT
```
