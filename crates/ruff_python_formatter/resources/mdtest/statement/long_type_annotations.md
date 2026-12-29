# Long variable annotations

We can break inside a subscript in the annotation even when the assigned value fits on one
line.

## Wrapping annotations

The union and the adjacent strings need parentheses to break across lines. The last annotation
already has brackets, so we can split its arguments and keep `= True` beside the closing
bracket.

```py
x1: A[b] | EventHandler | EventSpec | list[EventHandler | EventSpec] | Other | More | AndMore | None = None

x2: "VeryLongClassNameWithAwkwardGenericSubtype[int] |" "VeryLongClassNameWithAwkwardGenericSubtype[str]"

x6: VeryLongClassNameWithAwkwardGenericSubtype[
    integeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeer,
    VeryLongClassNameWithAwkwardGenericSubtype,
    str
] = True
```

```py {data-mdtest="snapshot"}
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

The shorter union fits beside the name. The longer one needs parentheses so we can break before
each `|` and keep `= None` beside the closing parenthesis.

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

If the right operand of `|` is already parenthesized, we can split the inner union and leave
`None |` on the first line.

```py
x9: None | (
    datasets.ImageDataset
    | datasets.TabularDataset
    | datasets.TextDataset
    | datasets.VideoDataset
) = None
```

A subscript can provide another place to break. Here the union is just one of its arguments.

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

We can also break inside the square brackets after `None |` and keep the default beside the
closing bracket.

```py
x11: None | [
    datasets.ImageDataset,
    datasets.TabularDataset,
    datasets.TextDataset,
    datasets.VideoDataset,
] = None
```

Adding `| Other` after the list puts it in the middle of the union. We wrap the whole annotation
and break before both `|` operators.

```py
x12: None | [
        datasets.ImageDataset,
        datasets.TabularDataset,
        datasets.TextDataset,
        datasets.VideoDataset,
    ] | Other = None
```

```py {data-mdtest="snapshot"}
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

With the list first and only one `|`, we can break inside the brackets again and leave `| Other`
on the last line.

```py
x13: [
     datasets.ImageDataset,
     datasets.TabularDataset,
     datasets.TextDataset,
     datasets.VideoDataset,
] | Other = None
```

```py {data-mdtest="snapshot"}
x13: [
    datasets.ImageDataset,
    datasets.TabularDataset,
    datasets.TextDataset,
    datasets.VideoDataset,
] | Other = None
```

With a list on each side of `|`, we can break inside both lists and keep `] | [` together. We
align the elements of the two lists.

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

```py {data-mdtest="snapshot"}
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

Adding a third member makes us wrap the union and break before both `|` operators, even though
both lists already have brackets.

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

```py {data-mdtest="snapshot"}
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

Here we wrap the union and break before `| Literal[`. The arguments to `Literal` also occupy
separate lines.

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

```py {data-mdtest="snapshot"}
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

With a list on the right of a single `|`, we can leave `None |` on the first line and break
inside the list.

```py
x17: None | [
    datasets.ImageDataset,
    datasets.TabularDataset,
    datasets.TextDataset,
    datasets.VideoDataset,
]
```

A trailing comment can make a short annotation too wide. We wrap the annotation when that gives
the comment enough room on the next line.

```py
class Test:
    safe_age: Decimal  #  the user's age, used to determine if it's safe for them to use ruff
    applied_fixes: int  # the number of fixes that this user applied. Used for ranking the users with the most applied fixes.
    string_annotation: "Test"  # a long comment after a quoted, runtime-only type annotation
```

```py {data-mdtest="snapshot"}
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

The union fits on one line, but the comment above it still needs the parentheses around the
annotation.

```py
leading: (
    #  Leading comment
    None | dataset.ImageDataset
)
```

With a default value, the comment still keeps the parentheses around the annotation. The two
members of the union fit together below it.

```py
leading_with_value: (
    #  Leading comment
    None
    | dataset.ImageDataset
) = None
```

```py {data-mdtest="snapshot"}
leading_with_value: (
    #  Leading comment
    None | dataset.ImageDataset
) = None
```

A comment on the opening parenthesis stays there when we join the two members of the union on
the next line.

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

```py {data-mdtest="snapshot"}
leading_open_parentheses: (  #  Leading comment
    None | dataset.ImageDataset
)

leading_open_parentheses_with_value: (  #  Leading comment
    None | dataset.ImageDataset
) = None
```

A trailing comment fits beside the union inside the parentheses. The assigned value, if present,
follows the closing parenthesis.

```py
trailing: (
    None | dataset.ImageDataset  # trailing comment
)

trailing_with_value: (
    None | dataset.ImageDataset  # trailing comment
) = None
```

A comment on its own line after the union also keeps the parentheses, with or without a default.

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

If the comment belongs to the list inside the annotation, only the list needs to expand.

```py
nested_comment: None | [
    # a list of strings
    str
] = None
```
