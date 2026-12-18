# Long variable annotations

We can break inside a subscript in the annotation even when the assigned value fits on one
line.

## Wrapping annotations

```py
x1: A[b] | EventHandler | EventSpec | list[EventHandler | EventSpec] | Other | More | AndMore | None = None

x2: "VeryLongClassNameWithAwkwardGenericSubtype[int] |" "VeryLongClassNameWithAwkwardGenericSubtype[str]"

x6: VeryLongClassNameWithAwkwardGenericSubtype[
    integeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeer,
    VeryLongClassNameWithAwkwardGenericSubtype,
    str
] = True
```

```snapshot
x1: (
    A[b]
    | EventHandler
    | EventSpec
    | list[EventHandler | EventSpec]
    | Other
    | More
    | AndMore
    | None
) = None

x2: (
    "VeryLongClassNameWithAwkwardGenericSubtype[int] |"
    "VeryLongClassNameWithAwkwardGenericSubtype[str]"
)

x6: VeryLongClassNameWithAwkwardGenericSubtype[
    integeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeer,
    VeryLongClassNameWithAwkwardGenericSubtype,
    str,
] = True
```

```py
x7: CustomTrainingJob | CustomContainerTrainingJob | CustomPythonPackageTrainingJob
x8: (
    None
    | datasets.ImageDataset
    | datasets.TabularDataset
    | datasets.TextDataset
    | datasets.VideoDataset
) = None
```

```py
x9: None | (
    datasets.ImageDataset
    | datasets.TabularDataset
    | datasets.TextDataset
    | datasets.VideoDataset
) = None
```

```py
x10: (
    aaaaaaaaaaaaaaaaaaaaaaaa[
        bbbbbbbbbbb,
        Subscript
        | None
        | datasets.ImageDataset
        | datasets.TabularDataset
        | datasets.TextDataset
        | datasets.VideoDataset,
    ],
    bbb[other],
) = None
```

```py
x11: None | [
    datasets.ImageDataset,
    datasets.TabularDataset,
    datasets.TextDataset,
    datasets.VideoDataset,
] = None
```

```py
x12: None | [
        datasets.ImageDataset,
        datasets.TabularDataset,
        datasets.TextDataset,
        datasets.VideoDataset,
    ] | Other = None
```

```snapshot
x12: (
    None
    | [
        datasets.ImageDataset,
        datasets.TabularDataset,
        datasets.TextDataset,
        datasets.VideoDataset,
    ]
    | Other
) = None
```

```py
x13: [
     datasets.ImageDataset,
     datasets.TabularDataset,
     datasets.TextDataset,
     datasets.VideoDataset,
] | Other = None
```

```snapshot
x13: [
    datasets.ImageDataset,
    datasets.TabularDataset,
    datasets.TextDataset,
    datasets.VideoDataset,
] | Other = None
```

```py
x14: [
    datasets.ImageDataset,
    datasets.TabularDataset,
    datasets.TextDataset,
    datasets.VideoDataset,
] | [
     datasets.ImageDataset,
     datasets.TabularDataset,
     datasets.TextDataset,
     datasets.VideoDataset,
] = None
```

```snapshot
x14: [
    datasets.ImageDataset,
    datasets.TabularDataset,
    datasets.TextDataset,
    datasets.VideoDataset,
] | [
    datasets.ImageDataset,
    datasets.TabularDataset,
    datasets.TextDataset,
    datasets.VideoDataset,
] = None
```

```py
x15: [
    datasets.ImageDataset,
    datasets.TabularDataset,
    datasets.TextDataset,
    datasets.VideoDataset,
] | [
    datasets.ImageDataset,
    datasets.TabularDataset,
    datasets.TextDataset,
    datasets.VideoDataset,
] | Other = None
```

```snapshot
x15: (
    [
        datasets.ImageDataset,
        datasets.TabularDataset,
        datasets.TextDataset,
        datasets.VideoDataset,
    ]
    | [
        datasets.ImageDataset,
        datasets.TabularDataset,
        datasets.TextDataset,
        datasets.VideoDataset,
    ]
    | Other
) = None
```

```py
x16: None | Literal[
    "split",
    "a bit longer",
    "records",
    "index",
    "table",
    "columns",
    "values",
] = None
```

```snapshot
x16: (
    None
    | Literal[
        "split",
        "a bit longer",
        "records",
        "index",
        "table",
        "columns",
        "values",
    ]
) = None
```

```py
x17: None | [
    datasets.ImageDataset,
    datasets.TabularDataset,
    datasets.TextDataset,
    datasets.VideoDataset,
]
```

```py
class Test:
    safe_age: Decimal  #  the user's age, used to determine if it's safe for them to use ruff
    applied_fixes: int  # the number of fixes that this user applied. Used for ranking the users with the most applied fixes.
    string_annotation: "Test"  # a long comment after a quoted, runtime-only type annotation
```

```snapshot
class Test:
    safe_age: (
        Decimal  #  the user's age, used to determine if it's safe for them to use ruff
    )
    applied_fixes: int  # the number of fixes that this user applied. Used for ranking the users with the most applied fixes.
    string_annotation: (
        "Test"  # a long comment after a quoted, runtime-only type annotation
    )
```

## Comments

```py
leading: (
    #  Leading comment
    None | dataset.ImageDataset
)
```

```py
leading_with_value: (
    #  Leading comment
    None
    | dataset.ImageDataset
) = None
```

```snapshot
leading_with_value: (
    #  Leading comment
    None | dataset.ImageDataset
) = None
```

```py
leading_open_parentheses: ( #  Leading comment
    None
    | dataset.ImageDataset
)

leading_open_parentheses_with_value: ( #  Leading comment
    None
    | dataset.ImageDataset
) = None
```

```snapshot
leading_open_parentheses: (  #  Leading comment
    None | dataset.ImageDataset
)

leading_open_parentheses_with_value: (  #  Leading comment
    None | dataset.ImageDataset
) = None
```

```py
trailing: (
    None | dataset.ImageDataset  # trailing comment
)

trailing_with_value: (
    None | dataset.ImageDataset  # trailing comment
) = None
```

```py
trailing_own_line: (
    None | dataset.ImageDataset
    #  trailing own line
)

trailing_own_line_with_value: (
    None | dataset.ImageDataset
    #  trailing own line
) = None
```

```py
nested_comment: None | [
    # a list of strings
    str
] = None
```
