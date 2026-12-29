# `parameter-annotated-with-no-return` (`PYI050`)

```toml
target-version = "py315"
lint.select = ["PYI050"]
```

## Parameter annotations

`Never` describes a parameter that accepts no values. `NoReturn` is reported in parameter
annotations, including qualified imports, positional-only parameters, and keyword-only parameters.

```pyi
from typing import NoReturn, Never
import typing_extensions

def foo(arg): ...
def foo_int(arg: int): ...
def foo_no_return(arg: NoReturn): ...  # snapshot: parameter-annotated-with-no-return
```

```snapshot
error[PYI050]: Prefer `typing.Never` over `NoReturn` for argument annotations
 --> src/mdtest_snippet.pyi:6:24
  |
6 | def foo_no_return(arg: NoReturn): ...  # snapshot: parameter-annotated-with-no-return
  |                        ^^^^^^^^
```

```pyi
def foo_no_return_typing_extensions(
    arg: typing_extensions.NoReturn,  # snapshot: parameter-annotated-with-no-return
): ...
```

```snapshot
error[PYI050]: Prefer `typing.Never` over `NoReturn` for argument annotations
 --> src/mdtest_snippet.pyi:8:10
  |
8 |     arg: typing_extensions.NoReturn,  # snapshot: parameter-annotated-with-no-return
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```pyi
# error: [parameter-annotated-with-no-return]
def foo_no_return_kwarg(arg: int, *, arg2: NoReturn): ...

# error: [parameter-annotated-with-no-return]
def foo_no_return_pos_only(arg: int, /, arg2: NoReturn): ...
def foo_never(arg: Never): ...
```

Variadic positional and keyword annotations are checked independently.

```pyi
def foo_args(*args: NoReturn): ...  # snapshot: parameter-annotated-with-no-return
def foo_kwargs(**kwargs: NoReturn): ...  # error: [parameter-annotated-with-no-return]

# error: 28 [parameter-annotated-with-no-return]
# error: 48 [parameter-annotated-with-no-return]
def foo_args_kwargs(*args: NoReturn, **kwargs: NoReturn): ...
def foo_int_args(*args: int): ...
def foo_int_kwargs(**kwargs: int): ...
def foo_int_args_kwargs(*args: int, **kwargs: int): ...

# error: [parameter-annotated-with-no-return]
def foo_int_args_no_return(*args: int, **kwargs: NoReturn): ...

# error: [parameter-annotated-with-no-return]
def foo_int_kwargs_no_return(*args: NoReturn, **kwargs: int): ...
def foo_args_never(*args: Never): ...
def foo_kwargs_never(**kwargs: Never): ...
def foo_args_kwargs_never(*args: Never, **kwargs: Never): ...
```

```snapshot
error[PYI050]: Prefer `typing.Never` over `NoReturn` for argument annotations
  --> src/mdtest_snippet.pyi:16:21
   |
16 | def foo_args(*args: NoReturn): ...  # snapshot: parameter-annotated-with-no-return
   |                     ^^^^^^^^
```

Quoted `NoReturn` is reported, while quoted `Never` is accepted.

```pyi
def stringized(arg: "NoReturn"): ...  # snapshot: parameter-annotated-with-no-return
def stringized_good(arg: "Never"): ...
```

```snapshot
error[PYI050]: Prefer `typing.Never` over `NoReturn` for argument annotations
  --> src/mdtest_snippet.pyi:34:21
   |
34 | def stringized(arg: "NoReturn"): ...  # snapshot: parameter-annotated-with-no-return
   |                     ^^^^^^^^^^
```
