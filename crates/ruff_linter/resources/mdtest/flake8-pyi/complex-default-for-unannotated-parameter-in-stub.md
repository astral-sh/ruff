# `complex-default-for-unannotated-parameter-in-stub` (`PYI014`)

```toml
target-version = "py315"
lint.select = ["PYI014"]
```

## Unannotated defaults

Unannotated parameters in stubs accept simple literals and small, unnested containers. Ruff replaces
more complex defaults with `...`.

```pyi
def f12(
    x,
    # snapshot: complex-default-for-unannotated-parameter-in-stub
    y=os.pathsep,  # Error PYI014
) -> None: ...
```

```snapshot
error[PYI014]: Only simple default values allowed for arguments
 --> src/mdtest_snippet.pyi:4:7
  |
4 |     y=os.pathsep,  # Error PYI014
  |       ^^^^^^^^^^
help: Replace default value with `...`
  |
3 |     # snapshot: complex-default-for-unannotated-parameter-in-stub
  -     y=os.pathsep,  # Error PYI014
4 +     y=...,  # Error PYI014
5 | ) -> None: ...
  |
```

```pyi
def f11(*, x="x") -> None: ...  # OK
```

```pyi
def f13(
    x=[  # OK
        "foo",
        "bar",
        "baz",
    ],
) -> None: ...
```

```pyi
def f14(
    x=(  # OK
        "foo",
        "bar",
        "baz",
    ),
) -> None: ...
```

```pyi
def f15(
    x={  # OK
        "foo",
        "bar",
        "baz",
    },
) -> None: ...
```

```pyi
def f151(x={1: 2}) -> None: ...
```

Unpacking, nested or oversized containers, and constructor calls are too complex.

<!-- fmt:off -->

```pyi
def f152(
    # snapshot: complex-default-for-unannotated-parameter-in-stub
    x={  # Error PYI014
        1: 2,
        **{3: 4},
    }
) -> None: ...
```

```snapshot
error[PYI014]: Only simple default values allowed for arguments
  --> src/mdtest_snippet.pyi:31:7
   |
31 |       x={  # Error PYI014
   |  _______^
32 | |         1: 2,
33 | |         **{3: 4},
34 | |     }
   | |_____^
help: Replace default value with `...`
   |
30 |     # snapshot: complex-default-for-unannotated-parameter-in-stub
   -     x={  # Error PYI014
   -         1: 2,
   -         **{3: 4},
   -     }
31 +     x=...
32 | ) -> None: ...
   |
```

```pyi
def f153(
    # snapshot: complex-default-for-unannotated-parameter-in-stub
    x=[  # Error PYI014
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        9,
        10,
        11,
    ]
) -> None: ...
```

```snapshot
error[PYI014]: Only simple default values allowed for arguments
  --> src/mdtest_snippet.pyi:38:7
   |
38 |       x=[  # Error PYI014
   |  _______^
39 | |         1,
40 | |         2,
41 | |         3,
42 | |         4,
43 | |         5,
44 | |         6,
45 | |         7,
46 | |         8,
47 | |         9,
48 | |         10,
49 | |         11,
50 | |     ]
   | |_____^
help: Replace default value with `...`
   |
37 |     # snapshot: complex-default-for-unannotated-parameter-in-stub
   -     x=[  # Error PYI014
   -         1,
   -         2,
   -         3,
   -         4,
   -         5,
   -         6,
   -         7,
   -         8,
   -         9,
   -         10,
   -         11,
   -     ]
38 +     x=...
39 | ) -> None: ...
   |
```

```pyi
def f154(
    # snapshot: complex-default-for-unannotated-parameter-in-stub
    x=(  # Error PYI014
        "foo",
        ("bar", "baz"),
    )
) -> None: ...
```

```snapshot
error[PYI014]: Only simple default values allowed for arguments
  --> src/mdtest_snippet.pyi:54:7
   |
54 |       x=(  # Error PYI014
   |  _______^
55 | |         "foo",
56 | |         ("bar", "baz"),
57 | |     )
   | |_____^
help: Replace default value with `...`
   |
53 |     # snapshot: complex-default-for-unannotated-parameter-in-stub
   -     x=(  # Error PYI014
   -         "foo",
   -         ("bar", "baz"),
   -     )
54 +     x=...
55 | ) -> None: ...
   |
```

<!-- fmt:on -->

```pyi
def f141(
    # snapshot: complex-default-for-unannotated-parameter-in-stub
    x=[*range(10)],  # Error PYI014
) -> None: ...
```

```snapshot
error[PYI014]: Only simple default values allowed for arguments
  --> src/mdtest_snippet.pyi:61:7
   |
61 |     x=[*range(10)],  # Error PYI014
   |       ^^^^^^^^^^^^
help: Replace default value with `...`
   |
60 |     # snapshot: complex-default-for-unannotated-parameter-in-stub
   -     x=[*range(10)],  # Error PYI014
61 +     x=...,  # Error PYI014
62 | ) -> None: ...
   |
```

```pyi
def f142(
    # error: 7 [complex-default-for-unannotated-parameter-in-stub] "Only simple default values allowed for arguments"
    x=list(range(10)),  # Error PYI014
) -> None: ...
```

```pyi
# snapshot: complex-default-for-unannotated-parameter-in-stub
def f16(x=frozenset({b"foo", b"bar", b"baz"})) -> None: ...  # Error PYI014
```

```snapshot
error[PYI014]: Only simple default values allowed for arguments
  --> src/mdtest_snippet.pyi:68:11
   |
68 | def f16(x=frozenset({b"foo", b"bar", b"baz"})) -> None: ...  # Error PYI014
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace default value with `...`
   |
67 | # snapshot: complex-default-for-unannotated-parameter-in-stub
   - def f16(x=frozenset({b"foo", b"bar", b"baz"})) -> None: ...  # Error PYI014
68 + def f16(x=...) -> None: ...  # Error PYI014
69 | def f17(
   |
```

Compound expressions are rejected; a simple boolean literal is accepted.

```pyi
def f17(
    # snapshot: complex-default-for-unannotated-parameter-in-stub
    x="foo" + "bar",  # Error PYI014
) -> None: ...
```

```snapshot
error[PYI014]: Only simple default values allowed for arguments
  --> src/mdtest_snippet.pyi:71:7
   |
71 |     x="foo" + "bar",  # Error PYI014
   |       ^^^^^^^^^^^^^
help: Replace default value with `...`
   |
70 |     # snapshot: complex-default-for-unannotated-parameter-in-stub
   -     x="foo" + "bar",  # Error PYI014
71 +     x=...,  # Error PYI014
72 | ) -> None: ...
   |
```

```pyi
def f18(
    # error: [complex-default-for-unannotated-parameter-in-stub]
    x=b"foo" + b"bar",  # Error PYI014
) -> None: ...
```

```pyi
def f19(
    # error: [complex-default-for-unannotated-parameter-in-stub]
    x="foo" + 4,  # Error PYI014
) -> None: ...
```

```pyi
def f20(
    # error: [complex-default-for-unannotated-parameter-in-stub]
    x=5 + 5,  # Error PYI014
) -> None: ...
```

```pyi
def f21(
    # error: [complex-default-for-unannotated-parameter-in-stub]
    x=3j - 3j,  # Error PYI014
) -> None: ...
```

```pyi
def f22(
    # snapshot: complex-default-for-unannotated-parameter-in-stub
    x=-42.5j + 4.3j,  # Error PYI014
) -> None: ...
```

```snapshot
error[PYI014]: Only simple default values allowed for arguments
  --> src/mdtest_snippet.pyi:91:7
   |
91 |     x=-42.5j + 4.3j,  # Error PYI014
   |       ^^^^^^^^^^^^^
help: Replace default value with `...`
   |
90 |     # snapshot: complex-default-for-unannotated-parameter-in-stub
   -     x=-42.5j + 4.3j,  # Error PYI014
91 +     x=...,  # Error PYI014
92 | ) -> None: ...
   |
```

```pyi
def f23(
    x=True,  # OK
) -> None: ...
```
