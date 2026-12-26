# Imports used in nested annotations (`TC002`, `TC004`)

```toml
target-version = "py315"
lint.select = ["TC002", "TC004"]
src = []
lint.flake8-type-checking.quote-annotations = true
```

Python 3.15 defers evaluation of annotations. We can move imports used only in annotations
behind `TYPE_CHECKING` without rewriting the annotations themselves.

## Forward references and literal values

We can move the import of `AbstractBaseUser` behind `TYPE_CHECKING` without rewriting any of
the forward references, whether they use single quotes, double quotes or both.

```py
def f():
    # snapshot: typing-only-third-party-import
    from django.contrib.auth.models import AbstractBaseUser

    def test_remove_inner_quotes_double(self, user: AbstractBaseUser["int"]):
        pass
```

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models.AbstractBaseUser` into a type-checking block
 --> src/mdtest_snippet.py:3:44
  |
3 |     from django.contrib.auth.models import AbstractBaseUser
  |                                            ^^^^^^^^^^^^^^^^
help: Move into type-checking block
  |
1 + from typing import TYPE_CHECKING
2 +
3 + if TYPE_CHECKING:
4 +     from django.contrib.auth.models import AbstractBaseUser
5 | def f():
6 |     # snapshot: typing-only-third-party-import
  -     from django.contrib.auth.models import AbstractBaseUser
7 |
  |
note: This is an unsafe fix and may change runtime behavior
```

A single-quoted forward reference keeps its original quotes when we move the import.

<!-- fmt:off -->

```py
def f():
    # snapshot: typing-only-third-party-import
    from django.contrib.auth.models import AbstractBaseUser

    def test_remove_inner_quotes_single(self, user: AbstractBaseUser['int']):
        pass
```

<!-- fmt:on -->

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models.AbstractBaseUser` into a type-checking block
 --> src/mdtest_snippet.py:9:44
  |
9 |     from django.contrib.auth.models import AbstractBaseUser
  |                                            ^^^^^^^^^^^^^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from django.contrib.auth.models import AbstractBaseUser
5  | def f():
--------------------------------------------------------------------------------
12 |     # snapshot: typing-only-third-party-import
   -     from django.contrib.auth.models import AbstractBaseUser
13 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The two type arguments can use different delimiters. The fix leaves both spellings intact.

<!-- fmt:off -->

```py
def f():
    # snapshot: typing-only-third-party-import
    from django.contrib.auth.models import AbstractBaseUser

    def test_remove_inner_quotes_mixed(self, user: AbstractBaseUser['int', "str"]):
        pass
```

<!-- fmt:on -->

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models.AbstractBaseUser` into a type-checking block
  --> src/mdtest_snippet.py:15:44
   |
15 |     from django.contrib.auth.models import AbstractBaseUser
   |                                            ^^^^^^^^^^^^^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from django.contrib.auth.models import AbstractBaseUser
5  | def f():
--------------------------------------------------------------------------------
18 |     # snapshot: typing-only-third-party-import
   -     from django.contrib.auth.models import AbstractBaseUser
19 |
   |
note: This is an unsafe fix and may change runtime behavior
```

In `Annotated["int", "1", 2]`, `"int"` refers to a type and the remaining arguments are
metadata. In `Literal["user", "admin"]`, both strings are values.

```py
def f():
    from typing import Annotated, Literal

    # snapshot: typing-only-third-party-import
    from django.contrib.auth.models import AbstractBaseUser

    def test_literal_annotation_args_contain_quotes(
        self,
        type1: AbstractBaseUser[Literal["user", "admin"], Annotated["int", "1", 2]],
    ):
        pass
```

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models.AbstractBaseUser` into a type-checking block
  --> src/mdtest_snippet.py:23:44
   |
23 |     from django.contrib.auth.models import AbstractBaseUser
   |                                            ^^^^^^^^^^^^^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from django.contrib.auth.models import AbstractBaseUser
5  | def f():
--------------------------------------------------------------------------------
26 |     # snapshot: typing-only-third-party-import
   -     from django.contrib.auth.models import AbstractBaseUser
27 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The same spelling can denote a forward reference on one side of a union and a literal value
on the other.

```py
def f():
    from typing import Literal

    # snapshot: typing-only-third-party-import
    from django.contrib.auth.models import AbstractBaseUser

    def test_union_contain_inner_quotes(
        self, type1: AbstractBaseUser["int" | Literal["int"]]
    ):
        pass
```

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models.AbstractBaseUser` into a type-checking block
  --> src/mdtest_snippet.py:34:44
   |
34 |     from django.contrib.auth.models import AbstractBaseUser
   |                                            ^^^^^^^^^^^^^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from django.contrib.auth.models import AbstractBaseUser
5  | def f():
--------------------------------------------------------------------------------
37 |     # snapshot: typing-only-third-party-import
   -     from django.contrib.auth.models import AbstractBaseUser
38 |
   |
note: This is an unsafe fix and may change runtime behavior
```

A single `Literal` can mix quote styles. Moving the import leaves both delimiters intact.

<!-- fmt:off -->

```py
def f():
    from typing import Literal

    # snapshot: typing-only-third-party-import
    from django.contrib.auth.models import AbstractBaseUser

    def test_inner_literal_mixed_quotes(
        user: AbstractBaseUser[Literal['user', "admin"]],
    ):
        pass
```

<!-- fmt:on -->

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models.AbstractBaseUser` into a type-checking block
  --> src/mdtest_snippet.py:44:44
   |
44 |     from django.contrib.auth.models import AbstractBaseUser
   |                                            ^^^^^^^^^^^^^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from django.contrib.auth.models import AbstractBaseUser
5  | def f():
--------------------------------------------------------------------------------
47 |     # snapshot: typing-only-third-party-import
   -     from django.contrib.auth.models import AbstractBaseUser
48 |
   |
note: This is an unsafe fix and may change runtime behavior
```

In `Literal['int']`, `'int'` is a string value even though it spells the name of a type.

<!-- fmt:off -->

```py
def f():
    from typing import Literal

    # snapshot: typing-only-third-party-import
    from django.contrib.auth.models import AbstractBaseUser

    def test_inner_literal_single_quote(user: AbstractBaseUser[Literal['int'], str]):
        pass
```

<!-- fmt:on -->

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models.AbstractBaseUser` into a type-checking block
  --> src/mdtest_snippet.py:54:44
   |
54 |     from django.contrib.auth.models import AbstractBaseUser
   |                                            ^^^^^^^^^^^^^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from django.contrib.auth.models import AbstractBaseUser
5  | def f():
--------------------------------------------------------------------------------
57 |     # snapshot: typing-only-third-party-import
   -     from django.contrib.auth.models import AbstractBaseUser
58 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The string `'user'` is a value inside `Literal`, while `"int"` is a forward reference to a type.

<!-- fmt:off -->

```py
def f():
    from typing import Literal

    # snapshot: typing-only-third-party-import
    from django.contrib.auth.models import AbstractBaseUser

    def test_mixed_quotes_literal(user: AbstractBaseUser[Literal['user'], "int"]):
        pass
```

<!-- fmt:on -->

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models.AbstractBaseUser` into a type-checking block
  --> src/mdtest_snippet.py:62:44
   |
62 |     from django.contrib.auth.models import AbstractBaseUser
   |                                            ^^^^^^^^^^^^^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from django.contrib.auth.models import AbstractBaseUser
5  | def f():
--------------------------------------------------------------------------------
65 |     # snapshot: typing-only-third-party-import
   -     from django.contrib.auth.models import AbstractBaseUser
66 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Here `str` is the annotated type. The `Literal` is part of the metadata, so its strings still
denote values.

<!-- fmt:off -->

```py
def f():
    from typing import Annotated, Literal

    # snapshot: typing-only-third-party-import
    from django.contrib.auth.models import AbstractBaseUser

    def test_annotated_literal_mixed_quotes(
        user: AbstractBaseUser[
            Annotated[str, "max_length=20", Literal['user', "admin"]]
        ],
    ):
        pass
```

<!-- fmt:on -->

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models.AbstractBaseUser` into a type-checking block
  --> src/mdtest_snippet.py:70:44
   |
70 |     from django.contrib.auth.models import AbstractBaseUser
   |                                            ^^^^^^^^^^^^^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from django.contrib.auth.models import AbstractBaseUser
5  | def f():
--------------------------------------------------------------------------------
73 |     # snapshot: typing-only-third-party-import
   -     from django.contrib.auth.models import AbstractBaseUser
74 |
   |
note: This is an unsafe fix and may change runtime behavior
```

Without a third-party import there's nothing for `TC002` to move, even when the annotation
contains a union or an optional type.

```py
def f():
    from typing import Literal, Union

    def test_union_literal_no_removal(arg: Union[Literal["true", "false"], None]):
        pass


def f():
    from typing import Literal, Optional

    def test_optional_literal_no_removal(arg: Optional[Literal["red", "blue"]]):
        pass
```

The call to `Depends` is [metadata](https://github.com/astral-sh/ruff/pull/14311). Its
arguments can be needed at runtime, so we leave the imports in place.

```py
def f():
    from typing import Annotated

    from fastapi import Depends

    from .foo import get_foo

    def test_annotated_non_typing_reference(user: Annotated[str, Depends(get_foo)]):
        pass
```

## Unions, callables and qualified names

The import is still used only for typing when a union contains a `Literal` with mixed quotes.

<!-- fmt:off -->

```py
def f():
    from typing import Literal, Union

    # snapshot: typing-only-third-party-import
    from django.contrib.auth.models import AbstractBaseUser

    def test_union_literal_mixed_quotes(
        user: AbstractBaseUser[Union[Literal['active', "inactive"], str]],
    ):
        pass
```

<!-- fmt:on -->

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models.AbstractBaseUser` into a type-checking block
 --> src/mdtest_snippet.py:5:44
  |
5 |     from django.contrib.auth.models import AbstractBaseUser
  |                                            ^^^^^^^^^^^^^^^^
help: Move into type-checking block
  |
1 + from typing import TYPE_CHECKING
2 +
3 + if TYPE_CHECKING:
4 +     from django.contrib.auth.models import AbstractBaseUser
5 | def f():
6 |     from typing import Literal, Union
7 |
8 |     # snapshot: typing-only-third-party-import
  -     from django.contrib.auth.models import AbstractBaseUser
9 |
  |
note: This is an unsafe fix and may change runtime behavior
```

The list of argument types in `Callable` can contain both forward references and literal types.

<!-- fmt:off -->

```py
def f():
    from typing import Callable, Literal

    # snapshot: typing-only-third-party-import
    from django.contrib.auth.models import AbstractBaseUser

    def test_callable_literal_mixed_quotes(
        callable_fn: AbstractBaseUser[
            Callable[["int", Literal['admin', "user"]], 'bool']
        ],
    ):
        pass
```

<!-- fmt:on -->

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models.AbstractBaseUser` into a type-checking block
  --> src/mdtest_snippet.py:15:44
   |
15 |     from django.contrib.auth.models import AbstractBaseUser
   |                                            ^^^^^^^^^^^^^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from django.contrib.auth.models import AbstractBaseUser
5  | def f():
--------------------------------------------------------------------------------
18 |     # snapshot: typing-only-third-party-import
   -     from django.contrib.auth.models import AbstractBaseUser
19 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The second parameter of this callable has `Literal` metadata. `AbstractBaseUser` is still used
only as a type.

<!-- fmt:off -->

```py
def f():
    from typing import Annotated, Callable, Literal

    # snapshot: typing-only-third-party-import
    from django.contrib.auth.models import AbstractBaseUser

    def test_callable_annotated_literal(
        callable_fn: AbstractBaseUser[
            Callable[[int, Annotated[str, Literal['active', "inactive"]]], bool]
        ],
    ):
        pass
```

<!-- fmt:on -->

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models.AbstractBaseUser` into a type-checking block
  --> src/mdtest_snippet.py:27:44
   |
27 |     from django.contrib.auth.models import AbstractBaseUser
   |                                            ^^^^^^^^^^^^^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from django.contrib.auth.models import AbstractBaseUser
5  | def f():
--------------------------------------------------------------------------------
30 |     # snapshot: typing-only-third-party-import
   -     from django.contrib.auth.models import AbstractBaseUser
31 |
   |
note: This is an unsafe fix and may change runtime behavior
```

When the annotation uses a qualified name, we move the import of `models`.

```py
def f():
    from typing import literal

    # snapshot: typing-only-third-party-import
    from django.contrib.auth import models

    def test_attribute(arg: models.AbstractBaseUser["int"]):
        pass
```

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models` into a type-checking block
  --> src/mdtest_snippet.py:39:37
   |
39 |     from django.contrib.auth import models
   |                                     ^^^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from django.contrib.auth import models
5  | def f():
--------------------------------------------------------------------------------
42 |     # snapshot: typing-only-third-party-import
   -     from django.contrib.auth import models
43 |
   |
note: This is an unsafe fix and may change runtime behavior
```

The qualified name can also take a `Literal` argument. We move the import of `models` and leave
the string value alone.

```py
def f():
    from typing import Literal

    # snapshot: typing-only-third-party-import
    from django.contrib.auth import models

    def test_attribute_typing_literal(arg: models.AbstractBaseUser[Literal["admin"]]):
        pass
```

```snapshot
error[TC002]: Move third-party import `django.contrib.auth.models` into a type-checking block
  --> src/mdtest_snippet.py:47:37
   |
47 |     from django.contrib.auth import models
   |                                     ^^^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from django.contrib.auth import models
5  | def f():
--------------------------------------------------------------------------------
50 |     # snapshot: typing-only-third-party-import
   -     from django.contrib.auth import models
51 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Quoting annotations on Python 3.13

```toml
target-version = "py313"
lint.select = ["TC002", "TC004"]
src = []
lint.flake8-type-checking.quote-annotations = true
```

Python 3.13 evaluates these annotations when the function is defined. Moving the import behind
`TYPE_CHECKING` would leave `Type` undefined, so the fix also has to turn each annotation into a
string.

Both literals represent an apostrophe. Using single quotes around the bare apostrophe would
start a triple-quoted string. We keep double quotes around it and escape them in the outer
string.

<!-- fmt:off -->

```py
def f():
    from typing import Literal

    # snapshot: typing-only-third-party-import
    from third_party import Type

    def test_string_contains_opposite_quote(
        self, type1: Type[Literal["'"]], type2: Type[Literal["\'"]]
    ):
        pass
```

<!-- fmt:on -->

```snapshot
error[TC002]: Move third-party import `third_party.Type` into a type-checking block
 --> src/mdtest_snippet.py:5:29
  |
5 |     from third_party import Type
  |                             ^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from third_party import Type
5  | def f():
6  |     from typing import Literal
7  |
8  |     # snapshot: typing-only-third-party-import
   -     from third_party import Type
9  |
10 |     def test_string_contains_opposite_quote(
   -         self, type1: Type[Literal["'"]], type2: Type[Literal["\'"]]
11 +         self, type1: "Type[Literal[\"'\"]]", type2: "Type[Literal[\"'\"]]"
12 |     ):
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```

We double the backslash in `\n` so that parsing the outer string leaves a newline escape in
the annotation. In the second annotation we put single quotes around the double quote and
escape it for the outer string.

<!-- fmt:off -->

```py
def f():
    from typing import Literal

    # snapshot: typing-only-third-party-import
    from third_party import Type

    def test_quote_contains_backslash(
        self, type1: Type[Literal["\n"]], type2: Type[Literal["\""]]
    ):
        pass
```

<!-- fmt:on -->

```snapshot
error[TC002]: Move third-party import `third_party.Type` into a type-checking block
  --> src/mdtest_snippet.py:15:29
   |
15 |     from third_party import Type
   |                             ^^^^
help: Move into type-checking block
   |
1  + from typing import TYPE_CHECKING
2  +
3  + if TYPE_CHECKING:
4  +     from third_party import Type
5  | def f():
--------------------------------------------------------------------------------
18 |     # snapshot: typing-only-third-party-import
   -     from third_party import Type
19 |
20 |     def test_quote_contains_backslash(
   -         self, type1: Type[Literal["\n"]], type2: Type[Literal["\""]]
21 +         self, type1: "Type[Literal['\\n']]", type2: "Type[Literal['\"']]"
22 |     ):
   |
note: This suggestion may be incorrect or produce invalid syntax. It requires manual review and cannot be applied automatically
```
