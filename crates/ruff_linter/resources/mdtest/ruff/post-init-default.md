# `post-init-default` (`RUF033`)

```toml
target-version = "py315"
lint.select = ["RUF033"]
```

## Dataclass post-init defaults

A dataclass can accept `InitVar` values in `__post_init__` without defaults.

```py
from dataclasses import InitVar, dataclass


@dataclass
class Foo:
    bar: InitVar[int] = 0
    baz: InitVar[int] = 1

    def __post_init__(self, bar, baz) -> None: ...
```

Defaults on `__post_init__` parameters are reported. When matching fields already exist, Ruff
cannot offer a fix.

```py
@dataclass
class Foo:
    bar: InitVar[int] = 0
    baz: InitVar[int] = 1

    # snapshot: post-init-default
    # snapshot: post-init-default
    def __post_init__(self, bar=11, baz=11) -> None: ...
```

```snapshot
error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:17:33
   |
17 |     def __post_init__(self, bar=11, baz=11) -> None: ...
   |                                 ^^
help: Use `dataclasses.InitVar` instead


error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:17:41
   |
17 |     def __post_init__(self, bar=11, baz=11) -> None: ...
   |                                         ^^
help: Use `dataclasses.InitVar` instead
```

Without conflicting fields, the unsafe fix moves each default into an `InitVar` field and removes
it from the method signature.

<!-- fmt:off -->

```py
@dataclass
class Foo:
    # snapshot: post-init-default
    # snapshot: post-init-default
    def __post_init__(self, bar = 11, baz = 11) -> None: ...
```

<!-- fmt:on -->

```snapshot
error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:22:35
   |
22 |     def __post_init__(self, bar = 11, baz = 11) -> None: ...
   |                                   ^^
help: Use `dataclasses.InitVar` instead
   |
21 |     # snapshot: post-init-default
   -     def __post_init__(self, bar = 11, baz = 11) -> None: ...
22 +     bar: InitVar = 11
23 +     def __post_init__(self, bar, baz = 11) -> None: ...
24 | @dataclass
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:22:45
   |
22 |     def __post_init__(self, bar = 11, baz = 11) -> None: ...
   |                                             ^^
help: Use `dataclasses.InitVar` instead
   |
21 |     # snapshot: post-init-default
   -     def __post_init__(self, bar = 11, baz = 11) -> None: ...
22 +     baz: InitVar = 11
23 +     def __post_init__(self, bar = 11, baz) -> None: ...
24 | @dataclass
   |
note: This is an unsafe fix and may change runtime behavior
```

Other method names, a top-level function named `__post_init__`, and a method on an ordinary class
are accepted.

```py
@dataclass
class Foo:
    def __something_else__(self, bar=11, baz=11) -> None: ...


def __post_init__(foo: bool = True) -> None: ...


class Foo:
    def __post_init__(self, x="hmm") -> None: ...
```

An annotated parameter becomes an `InitVar` field with the same annotation.

<!-- fmt:off -->

```py
@dataclass
class Foo:
    # snapshot: post-init-default
    # snapshot: post-init-default
    def __post_init__(self, bar: int = 11, baz: Something[Whatever | None] = 11) -> None: ...
```

<!-- fmt:on -->

```snapshot
error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:37:40
   |
37 |     def __post_init__(self, bar: int = 11, baz: Something[Whatever | None] = 11) -> None: ...
   |                                        ^^
help: Use `dataclasses.InitVar` instead
   |
36 |     # snapshot: post-init-default
   -     def __post_init__(self, bar: int = 11, baz: Something[Whatever | None] = 11) -> None: ...
37 +     bar: InitVar[int] = 11
38 +     def __post_init__(self, bar: int, baz: Something[Whatever | None] = 11) -> None: ...
39 | @dataclass
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:37:78
   |
37 |     def __post_init__(self, bar: int = 11, baz: Something[Whatever | None] = 11) -> None: ...
   |                                                                              ^^
help: Use `dataclasses.InitVar` instead
   |
36 |     # snapshot: post-init-default
   -     def __post_init__(self, bar: int = 11, baz: Something[Whatever | None] = 11) -> None: ...
37 +     baz: InitVar[Something[Whatever | None]] = 11
38 +     def __post_init__(self, bar: int = 11, baz: Something[Whatever | None]) -> None: ...
39 | @dataclass
   |
note: This is an unsafe fix and may change runtime behavior
```

New fields are inserted just before the method, after an existing class docstring and other
attributes.

```py
@dataclass
class Foo:
    """A very helpful docstring.

    Docstrings are very important and totally not a waste of time.
    """

    ping = "pong"

    # snapshot: post-init-default
    # snapshot: post-init-default
    def __post_init__(self, bar: int = 11, baz: int = 12) -> None: ...
```

```snapshot
error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:49:40
   |
49 |     def __post_init__(self, bar: int = 11, baz: int = 12) -> None: ...
   |                                        ^^
help: Use `dataclasses.InitVar` instead
   |
48 |     # snapshot: post-init-default
   -     def __post_init__(self, bar: int = 11, baz: int = 12) -> None: ...
49 +     bar: InitVar[int] = 11
50 +     def __post_init__(self, bar: int, baz: int = 12) -> None: ...
51 | @dataclass
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:49:55
   |
49 |     def __post_init__(self, bar: int = 11, baz: int = 12) -> None: ...
   |                                                       ^^
help: Use `dataclasses.InitVar` instead
   |
48 |     # snapshot: post-init-default
   -     def __post_init__(self, bar: int = 11, baz: int = 12) -> None: ...
49 +     baz: InitVar[int] = 12
50 +     def __post_init__(self, bar: int = 11, baz: int) -> None: ...
51 | @dataclass
   |
note: This is an unsafe fix and may change runtime behavior
```

An existing unannotated attribute blocks the first fix. Later defaults are still reported, but
Ruff stops offering fixes after that conflict.

```py
@dataclass
class Foo:
    bar = "should've used attrs"

    # snapshot: post-init-default
    # snapshot: post-init-default
    def __post_init__(self, bar: str = "ahhh", baz: str = "hmm") -> None: ...
```

```snapshot
error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:56:40
   |
56 |     def __post_init__(self, bar: str = "ahhh", baz: str = "hmm") -> None: ...
   |                                        ^^^^^^
help: Use `dataclasses.InitVar` instead


error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:56:59
   |
56 |     def __post_init__(self, bar: str = "ahhh", baz: str = "hmm") -> None: ...
   |                                                           ^^^^^
help: Use `dataclasses.InitVar` instead
```

A default containing an assignment expression is moved intact
([#18950](https://github.com/astral-sh/ruff/issues/18950)).

```py
@dataclass
class Foo:
    # snapshot: post-init-default
    def __post_init__(self, bar: int = (x := 1)) -> None:
        pass
```

```snapshot
error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:60:41
   |
60 |     def __post_init__(self, bar: int = (x := 1)) -> None:
   |                                         ^^^^^^
help: Use `dataclasses.InitVar` instead
   |
59 |     # snapshot: post-init-default
   -     def __post_init__(self, bar: int = (x := 1)) -> None:
60 +     bar: InitVar[int] = (x := 1)
61 +     def __post_init__(self, bar: int) -> None:
62 |         pass
   |
note: This is an unsafe fix and may change runtime behavior
```

Multiline signatures preserve comments and commas around assignment-expression defaults.

<!-- fmt:off -->

```py
@dataclass
class Foo:
    def __post_init__(
        self,
        # snapshot: post-init-default
        bar: int = (x := 1)  #  comment
        ,
        # snapshot: post-init-default
        baz: int = (y := 2),  # comment
        # snapshot: post-init-default
        foo = (a := 1)  #  comment
        ,
        # snapshot: post-init-default
        faz = (b := 2),  # comment
    ) -> None:
        pass


```

```snapshot
error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:67:21
   |
67 |         bar: int = (x := 1)  #  comment
   |                     ^^^^^^
help: Use `dataclasses.InitVar` instead
   |
63 | class Foo:
64 +     bar: InitVar[int] = (x := 1)
65 |     def __post_init__(
66 |         self,
67 |         # snapshot: post-init-default
   -         bar: int = (x := 1)  #  comment
68 +         bar: int  #  comment
69 |         ,
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:70:21
   |
70 |         baz: int = (y := 2),  # comment
   |                     ^^^^^^
help: Use `dataclasses.InitVar` instead
   |
63 | class Foo:
64 +     baz: InitVar[int] = (y := 2)
65 |     def __post_init__(
--------------------------------------------------------------------------------
70 |         # snapshot: post-init-default
   -         baz: int = (y := 2),  # comment
71 +         baz: int,  # comment
72 |         # snapshot: post-init-default
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:72:16
   |
72 |         foo = (a := 1)  #  comment
   |                ^^^^^^
help: Use `dataclasses.InitVar` instead
   |
63 | class Foo:
64 +     foo: InitVar = (a := 1)
65 |     def __post_init__(
--------------------------------------------------------------------------------
72 |         # snapshot: post-init-default
   -         foo = (a := 1)  #  comment
73 +         foo  #  comment
74 |         ,
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:75:16
   |
75 |         faz = (b := 2),  # comment
   |                ^^^^^^
help: Use `dataclasses.InitVar` instead
   |
63 | class Foo:
64 +     faz: InitVar = (b := 2)
65 |     def __post_init__(
--------------------------------------------------------------------------------
75 |         # snapshot: post-init-default
   -         faz = (b := 2),  # comment
76 +         faz,  # comment
77 |     ) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A comment after a constant default remains on the parameter.

```py
@dataclass
class Foo:
    def __post_init__(
        self,
        # snapshot: post-init-default
        bar: int = 1,  # comment
        # snapshot: post-init-default
        baz: int = 2,  # comment
    ) -> None:
        pass
```

```snapshot
error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:85:20
   |
85 |         bar: int = 1,  # comment
   |                    ^
help: Use `dataclasses.InitVar` instead
   |
81 | class Foo:
82 +     bar: InitVar[int] = 1
83 |     def __post_init__(
84 |         self,
85 |         # snapshot: post-init-default
   -         bar: int = 1,  # comment
86 +         bar: int,  # comment
87 |         # snapshot: post-init-default
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:87:20
   |
87 |         baz: int = 2,  # comment
   |                    ^
help: Use `dataclasses.InitVar` instead
   |
81 | class Foo:
82 +     baz: InitVar[int] = 2
83 |     def __post_init__(
--------------------------------------------------------------------------------
87 |         # snapshot: post-init-default
   -         baz: int = 2,  # comment
88 +         baz: int,  # comment
89 |     ) -> None:
   |
note: This is an unsafe fix and may change runtime behavior
```

Parenthesized constants and generator expressions retain their grouping in the new field.

<!-- fmt:off -->

```py
@dataclass
class Foo:
    def __post_init__(
        self,
        # snapshot: post-init-default
        arg1: int = (1)  # comment
        ,
        # snapshot: post-init-default
        arg2: int = ((1))  # comment
        ,
        # snapshot: post-init-default
        arg2: int = (i for i in range(10))  # comment
        ,
    ) -> None:
        pass


```

```snapshot
error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:95:22
   |
95 |         arg1: int = (1)  # comment
   |                      ^
help: Use `dataclasses.InitVar` instead
   |
91 | class Foo:
92 +     arg1: InitVar[int] = (1)
93 |     def __post_init__(
94 |         self,
95 |         # snapshot: post-init-default
   -         arg1: int = (1)  # comment
96 +         arg1: int  # comment
97 |         ,
   |
note: This is an unsafe fix and may change runtime behavior


error[RUF033]: `__post_init__` method with argument defaults
  --> src/mdtest_snippet.py:98:23
   |
98 |         arg2: int = ((1))  # comment
   |                       ^
help: Use `dataclasses.InitVar` instead
    |
91  | class Foo:
92  +     arg2: InitVar[int] = ((1))
93  |     def __post_init__(
--------------------------------------------------------------------------------
98  |         # snapshot: post-init-default
    -         arg2: int = ((1))  # comment
99  +         arg2: int  # comment
100 |         ,
    |
note: This is an unsafe fix and may change runtime behavior


error[RUF033]: `__post_init__` method with argument defaults
   --> src/mdtest_snippet.py:101:21
    |
101 |         arg2: int = (i for i in range(10))  # comment
    |                     ^^^^^^^^^^^^^^^^^^^^^^
help: Use `dataclasses.InitVar` instead
    |
91  | class Foo:
92  +     arg2: InitVar[int] = (i for i in range(10))
93  |     def __post_init__(
--------------------------------------------------------------------------------
101 |         # snapshot: post-init-default
    -         arg2: int = (i for i in range(10))  # comment
102 +         arg2: int  # comment
103 |         ,
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A `yield from` expression in a nested class is preserved when moved to the field.

<!-- fmt:off -->

```py
def fun_with_python_syntax():
    @dataclass
    class Foo:
        def __post_init__(
            self,
            # snapshot: post-init-default
            bar: (int) = (yield from range(5))  # comment
            ,
        ) -> None:
            ...

    return Foo


```

```snapshot
error[RUF033]: `__post_init__` method with argument defaults
   --> src/mdtest_snippet.py:113:27
    |
113 |             bar: (int) = (yield from range(5))  # comment
    |                           ^^^^^^^^^^^^^^^^^^^
help: Use `dataclasses.InitVar` instead
    |
109 |     class Foo:
110 +         bar: InitVar[int] = (yield from range(5))
111 |         def __post_init__(
112 |             self,
113 |             # snapshot: post-init-default
    -             bar: (int) = (yield from range(5))  # comment
114 +             bar: (int)  # comment
115 |             ,
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A multiline tuple default remains multiline.

<!-- fmt:off -->

```py
@dataclass
class C:
    # snapshot: post-init-default
    def __post_init__(self, x: tuple[int, ...] = (
        1,
        2,
    )) -> None:
        self.x = x


```

```snapshot
error[RUF033]: `__post_init__` method with argument defaults
   --> src/mdtest_snippet.py:124:50
    |
124 |       def __post_init__(self, x: tuple[int, ...] = (
    |  __________________________________________________^
125 | |         1,
126 | |         2,
127 | |     )) -> None:
    | |_____^
help: Use `dataclasses.InitVar` instead
    |
123 |     # snapshot: post-init-default
    -     def __post_init__(self, x: tuple[int, ...] = (
124 +     x: InitVar[tuple[int, ...]] = (
125 |         1,
126 |         2,
    -     )) -> None:
127 +     )
128 +     def __post_init__(self, x: tuple[int, ...]) -> None:
129 |         self.x = x
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

A multiline string default remains a string literal.

<!-- fmt:off -->

```py
@dataclass
class D:
    # snapshot: post-init-default
    def __post_init__(self, x: int = """
    """) -> None:
        self.x = x


```

```snapshot
error[RUF033]: `__post_init__` method with argument defaults
   --> src/mdtest_snippet.py:134:38
    |
134 |       def __post_init__(self, x: int = """
    |  ______________________________________^
135 | |     """) -> None:
    | |_______^
help: Use `dataclasses.InitVar` instead
    |
133 |     # snapshot: post-init-default
    -     def __post_init__(self, x: int = """
    -     """) -> None:
134 +     x: InitVar[int] = """
135 +     """
136 +     def __post_init__(self, x: int) -> None:
137 |         self.x = x
    |
note: This is an unsafe fix and may change runtime behavior
```

<!-- fmt:on -->

No fix is offered when moving an annotation would put a method-scoped type variable outside its
scope ([#19628](https://github.com/astral-sh/ruff/issues/19628)).

```py
@dataclass
class E:
    def __post_init__[T: (str, bytes)](
        self,
        # snapshot: post-init-default
        a: T | None = None,
        # snapshot: post-init-default
        b: T | None = None,
    ) -> None:
        self.a = str(a)
        self.b = str(b)
```

```snapshot
error[RUF033]: `__post_init__` method with argument defaults
   --> src/mdtest_snippet.py:144:23
    |
144 |         a: T | None = None,
    |                       ^^^^
help: Use `dataclasses.InitVar` instead


error[RUF033]: `__post_init__` method with argument defaults
   --> src/mdtest_snippet.py:146:23
    |
146 |         b: T | None = None,
    |                       ^^^^
help: Use `dataclasses.InitVar` instead
```
