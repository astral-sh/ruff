# Missing argument for ParamSpec

For `ParamSpec` callables, both `*args` and `**kwargs` are required since the underlying callable's
signature is unknown. We add a sub-diagnostic explaining why these parameters are required.

```toml
[environment]
python-version = "3.12"
```

```py
from typing import Callable

def decorator[**P](func: Callable[P, int]) -> Callable[P, None]:
    def wrapper(*args: P.args, **kwargs: P.kwargs) -> None:
        func()  # snapshot: missing-argument
        func(*args)  # snapshot: missing-argument
        func(**kwargs)  # snapshot: missing-argument
    return wrapper
```

```snapshot
error[missing-argument]: No arguments provided for required parameters `*args`, `**kwargs`
 --> src/mdtest_snippet.py:5:9
  |
5 |         func()  # snapshot: missing-argument
  |         ^^^^^^
info: These arguments are required because `ParamSpec` `P` could represent any set of parameters at runtime


error[missing-argument]: No argument provided for required parameter `**kwargs`
 --> src/mdtest_snippet.py:6:9
  |
6 |         func(*args)  # snapshot: missing-argument
  |         ^^^^^^^^^^^
info: These arguments are required because `ParamSpec` `P` could represent any set of parameters at runtime


error[missing-argument]: No argument provided for required parameter `*args`
 --> src/mdtest_snippet.py:7:9
  |
7 |         func(**kwargs)  # snapshot: missing-argument
  |         ^^^^^^^^^^^^^^
info: These arguments are required because `ParamSpec` `P` could represent any set of parameters at runtime
```
