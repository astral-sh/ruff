# Return annotations when builtins are shadowed

```toml
target-version = "py315"
lint.select = ["ANN201", "ANN202", "ANN204", "ANN205", "ANN206"]
```

## Functions and methods

When `str` is shadowed, Ruff imports `builtins` and annotates inferred string returns as `builtins.str`. The fix is available for public and private functions, special methods, static methods, and class methods.

```py
from collections import UserString as str
from typing import override
```

```py
# snapshot: missing-return-annotation-for-public-function
def foo():
    return "!"
```

```snapshot
error[ANN201]: Missing return type annotation for public function `foo`
 --> src/mdtest_snippet.py:4:5
  |
4 | def foo():
  |     ^^^
help: Add return type annotation: `builtins.str`
  |
2 | from typing import override
3 + import builtins
4 | # snapshot: missing-return-annotation-for-public-function
  - def foo():
5 + def foo() -> builtins.str:
6 |     return "!"
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
# snapshot: missing-return-annotation-for-private-function
def _foo():
    return "!"
```

```snapshot
error[ANN202]: Missing return type annotation for private function `_foo`
 --> src/mdtest_snippet.py:7:5
  |
7 | def _foo():
  |     ^^^^
help: Add return type annotation: `builtins.str`
  |
2 | from typing import override
3 + import builtins
4 | # snapshot: missing-return-annotation-for-public-function
5 | def foo():
6 |     return "!"
7 | # snapshot: missing-return-annotation-for-private-function
  - def _foo():
8 + def _foo() -> builtins.str:
9 |     return "!"
  |
note: This is an unsafe fix and may change runtime behavior
```

```py
class C:
    @override
    # snapshot: missing-return-annotation-for-special-method
    def __str__(self):
        return "!"

    @staticmethod
    # snapshot: missing-return-annotation-for-static-method
    def foo():
        return "!"

    @classmethod
    # snapshot: missing-return-annotation-for-class-method
    def bar(cls):
        return "!"
```

```snapshot
error[ANN204]: Missing return type annotation for special method `__str__`
  --> src/mdtest_snippet.py:12:9
   |
12 |     def __str__(self):
   |         ^^^^^^^
help: Add return type annotation: `str`
   |
2  | from typing import override
3  + import builtins
4  | # snapshot: missing-return-annotation-for-public-function
--------------------------------------------------------------------------------
12 |     # snapshot: missing-return-annotation-for-special-method
   -     def __str__(self):
13 +     def __str__(self) -> builtins.str:
14 |         return "!"
   |
note: This is an unsafe fix and may change runtime behavior


error[ANN205]: Missing return type annotation for staticmethod `foo`
  --> src/mdtest_snippet.py:17:9
   |
17 |     def foo():
   |         ^^^
help: Add return type annotation: `builtins.str`
   |
2  | from typing import override
3  + import builtins
4  | # snapshot: missing-return-annotation-for-public-function
--------------------------------------------------------------------------------
17 |     # snapshot: missing-return-annotation-for-static-method
   -     def foo():
18 +     def foo() -> builtins.str:
19 |         return "!"
   |
note: This is an unsafe fix and may change runtime behavior


error[ANN206]: Missing return type annotation for classmethod `bar`
  --> src/mdtest_snippet.py:22:9
   |
22 |     def bar(cls):
   |         ^^^
help: Add return type annotation: `builtins.str`
   |
2  | from typing import override
3  + import builtins
4  | # snapshot: missing-return-annotation-for-public-function
--------------------------------------------------------------------------------
22 |     # snapshot: missing-return-annotation-for-class-method
   -     def bar(cls):
23 +     def bar(cls) -> builtins.str:
24 |         return "!"
   |
note: This is an unsafe fix and may change runtime behavior
```
