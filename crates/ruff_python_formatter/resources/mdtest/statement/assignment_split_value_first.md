# Choosing where to break an assignment

If the target fits on one line, we try to keep it there and break the value first.

## A target and value that can’t break

The name `b`, the equals sign and the surrounding spaces take four columns. Moving the value to
an indented line wouldn't save any space.

```py
b = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvvvvee
```

A longer target leaves less room for the value. We move the value to its own line only when that
helps it fit.

```py
bbbbbbbbbbbbbbbb = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvv

bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = bbb
```

```py {data-mdtest="snapshot"}
bbbbbbbbbbbbbbbb = (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvv
)

bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = bbb
```

## Targets that can break

A trailing comma forces the tuple target to expand. We can split the call on the right inside
its own parentheses.

```py
(
    first_item,
    second_item,
) = some_looooooooong_module.some_loooooog_function_name(
    first_argument, second_argument, third_argument
)
```

Here the target is a chain of subscripts. We preserve the parentheses around the target even
though we can break inside an index and keep `= dst` on the last line.

```py
(
    req["ticket"]["steps"]["step"][0]["tasks"]["task"]["fields"]["field"][
        "access_request"
    ]["destinations"]["destination"][0]["ip_address"]
) = dst
```

An augmented assignment can break inside its target too. In the annotated assignment, we keep
the annotation together and wrap the value, even though the indented line is still one column
too long.

```py
req["ticket"]["steps"]["step"][0]["tasks"]["task"]["fields"]["field"][
    "access_request"
] += dst

_a: a[aaaa] = (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvvvv
)
```

## Assignments inside a function

Each target fits on one line, including the two dictionary annotations. We can move the value
below the equals sign and keep the subscript or annotation intact.

```py
def f():
    """Black's `Preview.prefer_splitting_right_hand_side_of_assignments`"""
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    ] = cccccccc.ccccccccccccc.cccccccc

    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    ] = cccccccc.ccccccccccccc().cccccccc

    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
    ] = cccccccc.ccccccccccccc(d).cccccccc

    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb] = (
        cccccccc.ccccccccccccc(d).cccccccc + e
    )

    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb] = (
        cccccccc.ccccccccccccc.cccccccc + e
    )
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb] = (
        cccccccc.ccccccccccccc.cccccccc
        + eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
    )

    self._cache: dict[
        DependencyCacheKey, list[list[DependencyPackage]]
    ] = collections.defaultdict(list)
    self._cached_dependencies_by_level: dict[
        int, list[DependencyCacheKey]
    ] = collections.defaultdict(list)
```

```py {data-mdtest="snapshot"}
def f():
    """Black's `Preview.prefer_splitting_right_hand_side_of_assignments`"""
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb] = (
        cccccccc.ccccccccccccc.cccccccc
    )

    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb] = (
        cccccccc.ccccccccccccc().cccccccc
    )

    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb] = (
        cccccccc.ccccccccccccc(d).cccccccc
    )

    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb] = (
        cccccccc.ccccccccccccc(d).cccccccc + e
    )

    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb] = (
        cccccccc.ccccccccccccc.cccccccc + e
    )
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb] = (
        cccccccc.ccccccccccccc.cccccccc
        + eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee
    )

    self._cache: dict[DependencyCacheKey, list[list[DependencyPackage]]] = (
        collections.defaultdict(list)
    )
    self._cached_dependencies_by_level: dict[int, list[DependencyCacheKey]] = (
        collections.defaultdict(list)
    )
```

## A break before the equals sign

If we already have to split the target or its annotation, we can often leave the value on the
same line as the equals sign.

```py
_a: a[
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvvvv
] = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvvvv
```

A tuple target can provide the same break. The value starts on the line with the closing
parenthesis.

```py
(
    aaaaaaaaaaa,
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
) = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvvvv
```

Even a short tuple expands when the last element has a trailing comma.

```py
(
    a,
    b,
) = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvvvvvvv
```

A leading comment keeps the parentheses around a single name.

```py
(
    # leading
    a
) = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvvvvvvv
```

A trailing comment can force the same break. A comment between two names also keeps the tuple
target expanded.

```py
(
    a
    # trailing
) = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvvvvvvv

(
    a,  # nested
    b
) = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvvvvvvv
```

```py {data-mdtest="snapshot"}
(
    a
    # trailing
) = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvvvvvvv

(
    a,  # nested
    b,
) = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvvvvvvv
```

## Chained assignments

Both targets fit together. We parenthesize the same value we left beside `b` above, even though
it still exceeds the line length on its own.

```py
aaaa = bbbbbbbbbbbbbbbb = (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvvvvee
)
```

Here the second target itself is too long to follow `aaaa =` on the same line. We wrap that
target and keep the value beside the last `=`.

```py
aaaa = (
    bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbdddd
) = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbvvvvvvvvvvvvvvvvvee
```

In a longer chain we can keep several targets together before breaking around the last one.

```py
aaaaaa = a["aaa"] = bbbbb[aa, bbb, cccc] = dddddddddd = eeeeee = (
    fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff
) = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
```

## Calls

These targets are so long that even `= (` would take the first line past the limit. We leave the
function name on that line and split the arguments inside the call.

```py
this_is_a_ridiculously_long_name_and_nobody_in_their_right_mind_would_use_one_like_it = a.b.function(
    arg1, arg2, arg3
)
this_is_a_ridiculously_long_name_and_nobody_in_their_right_mind_would_use_one_like_it = function(
    [1, 2, 3], arg1, [1, 2, 3], arg2, [1, 2, 3], arg3
)
```

An argument that exceeds the line length on its own doesn't prevent us from splitting the other
arguments onto separate lines.

```py
this_is_a_ridiculously_long_name_and_nobody_in_their_right_mind_would_use_one_like_it = function(
    [1, 2, 3],
    arg1,
    [1, 2, 3],
    arg2,
    [1, 2, 3],
    arg3,
    dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd,
    eeeeeeeeeeeeee,
)
```

There's nowhere to break inside `function()`. The shorter target leaves room for `function(`, so
we can split a call with arguments. Adding `a.b.` would put the opening parenthesis past the
limit, so we wrap the whole call.

```py
this_is_a_ridiculously_long_name_and_nobody_in_their_right_mind_would_use_one_like_it = (
    function()
)
this_is_a_ridiculously_long_name_and_nobodyddddddddddddddddddddddddddddddd = (
    a.b.function(arg1, arg2, arg3)
)
this_is_a_ridiculously_long_name_and_nobodyddddddddddddddddddddddddddddddd = function()
this_is_a_ridiculously_long_name_and_nobodyddddddddddddddddddddddddddddddd = function(
    [1, 2, 3], arg1, [1, 2, 3], arg2, [1, 2, 3], arg3
)
```

```py {data-mdtest="snapshot"}
this_is_a_ridiculously_long_name_and_nobody_in_their_right_mind_would_use_one_like_it = function()
this_is_a_ridiculously_long_name_and_nobodyddddddddddddddddddddddddddddddd = (
    a.b.function(arg1, arg2, arg3)
)
this_is_a_ridiculously_long_name_and_nobodyddddddddddddddddddddddddddddddd = function()
this_is_a_ridiculously_long_name_and_nobodyddddddddddddddddddddddddddddddd = function(
    [1, 2, 3], arg1, [1, 2, 3], arg2, [1, 2, 3], arg3
)
```

Even with an argument too long to fit on its own line, the shorter target still leaves room for
`function(`.

```py
this_is_a_ridiculously_long_name_and_nobodyddddddddddddddddddddddddddddddd = function(
    [1, 2, 3],
    arg1,
    [1, 2, 3],
    arg2,
    [1, 2, 3],
    arg3,
    dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd,
    eeeeeeeeeeeeee,
)
```

## Call chains

When the chain doesn't fit beside the target, we can put the entire chain on the next line.

```py
this_is_a_ridiculously_long_name_and_nobody_in_their_right_mind_would_use = (
    function().b().c([1, 2, 3], arg1, [1, 2, 3], arg2, [1, 2, 3], arg3)
)
```

## Subscripts and attributes

Both targets fit if we break inside the subscripts in the second one. The value can stay on the
last line without any extra parentheses.

```py
a = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[
    xxxxx
].bbvbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb[
    yyyyyyyyyy[aaaa]
] = ccccccccccccccccccccccccccccccccccc["aaaaaaa"]
```

Removing the last subscript on the target leaves a long attribute name before `=`. Now the
subscript on the right has to expand too.

```py
a = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa[
    xxxxx
].bbvbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = ccccccccccccccccccccccccccccccccccc[
    "aaaaaaa"
]
```

When the target fits, we can break inside just the last subscript on the right.

```py
label_thresholds[label_id] = label_quantiles[label_id][
    min(int(tolerance * num_thresholds), num_thresholds - 1)
]
```

## Attribute targets that can break before the attribute

A target such as `my_object.element[0].subelement` can only break inside its subscript. If the
target fits on one line, we keep it there and parenthesize the value, like we do for a target that
is a subscript itself.

```py
my_object.element[0].subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbddddddddd

my_object.element[0].subelement.another = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbd

my_object.method(argument).subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbddd

my_object.element[0].subelement = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
```

```py {data-mdtest="snapshot"}
# --- stable
my_object.element[
    0
].subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbddddddddd

my_object.element[
    0
].subelement.another = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbd

my_object.method(
    argument
).subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbddd

my_object.element[
    0
].subelement = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"

# --- preview
my_object.element[0].subelement = (
    SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbddddddddd
)

my_object.element[0].subelement.another = (
    SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbd
)

my_object.method(argument).subelement = (
    SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbddd
)

my_object.element[0].subelement = (
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
)
```

A call or a list in the value position breaks inside its own parentheses, which keeps the target
flat without any extra parentheses.

```py
my_object.element[0].subelement = some_function_name(first_argument, second_argument, third_arg)

my_object.element[0].subelement = [first_element, second_element, third_element, fourth_element]
```

```py {data-mdtest="snapshot"}
my_object.element[0].subelement = some_function_name(
    first_argument, second_argument, third_arg
)

my_object.element[0].subelement = [
    first_element,
    second_element,
    third_element,
    fourth_element,
]
```

An end-of-line comment stays after the closing parenthesis if the value is an attribute chain.
It moves inside the parentheses together with a name.

```py
my_object.element[0].subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeee  # comment

my_object.element[0].subelement = a_long_variable_name_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # comment
```

```py {data-mdtest="snapshot"}
# --- stable
my_object.element[
    0
].subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeee  # comment

my_object.element[
    0
].subelement = a_long_variable_name_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # comment

# --- preview
my_object.element[0].subelement = (
    SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeee
)  # comment

my_object.element[0].subelement = (
    a_long_variable_name_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # comment
)
```

A target with more than one subscript stays on one line as well, like the target
`hass.data[DOMAIN][entry_id]` does in stable. Black breaks inside the last subscript instead.

```py
hass.data[DOMAIN][config_entry.entry_id].hass_async_add_entities_aaaaaaaaaaa = async_add_entities
```

```py {data-mdtest="snapshot"}
# --- stable
hass.data[DOMAIN][
    config_entry.entry_id
].hass_async_add_entities_aaaaaaaaaaa = async_add_entities

# --- preview
hass.data[DOMAIN][config_entry.entry_id].hass_async_add_entities_aaaaaaaaaaa = (
    async_add_entities
)
```

The first target is too long to fit on one line, so we break inside its subscript and leave the
value beside the equals sign. The second target fits, and we parenthesize the value even though
the value is still too long on a line of its own.

```py
my_object.element[aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb].subelement = SomeEnumName.VALUE

my_object.element[0].subelement = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
```

```py {data-mdtest="snapshot"}
# --- stable
my_object.element[
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
].subelement = SomeEnumName.VALUE

my_object.element[
    0
].subelement = aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa

# --- preview
my_object.element[
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
].subelement = SomeEnumName.VALUE

my_object.element[0].subelement = (
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
)
```

A trailing comma or a comment forces the subscript to expand. The attribute after the closing
bracket leaves less room for the value than an indented line of its own, so we still
parenthesize a name or a string if that makes it fit.

```py
my_object.element[0, 1,].subelement = a_long_variable_name_that_only_fits_on_a_line_of_its_own_aaaaaaaaaaaaaaaaa

my_object.element[  # comment
    0
].subelement = "a long string that only fits on a line of its own aaaaaaaaaaaaaaaaaaaaaaaa"  # c
```

```py {data-mdtest="snapshot"}
my_object.element[
    0,
    1,
].subelement = (
    a_long_variable_name_that_only_fits_on_a_line_of_its_own_aaaaaaaaaaaaaaaaa
)

my_object.element[  # comment
    0
].subelement = (
    "a long string that only fits on a line of its own aaaaaaaaaaaaaaaaaaaaaaaa"  # c
)
```

An attribute chain, call or subscript after a target that has to break is formatted like in the
stable style: we parenthesize it if it doesn't fit after the attribute. That's the case for a
target with a trailing comma, and for a target that is too long to fit on one line.

```py
my_object.element[0, 1,].subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbdddddddddddddddddeeeddddd

my_object.element[0, 1,].subelement = some_function_name(first_argument, second_argument, third_arg)

my_object.element[aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb].subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbdddddddddddddddddeeeddddd
```

```py {data-mdtest="snapshot"}
my_object.element[
    0,
    1,
].subelement = (
    SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbdddddddddddddddddeeeddddd
)

my_object.element[
    0,
    1,
].subelement = some_function_name(first_argument, second_argument, third_arg)

my_object.element[
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
].subelement = (
    SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbdddddddddddddddddeeeddddd
)
```

We keep the parentheses around an attribute chain that has an end-of-line comment. Removing them
would move the comment in front of the pragma comment, which would stop the pragma from working.

```py
my_object.element[0].subelement = (SomeEnumName.VALUE  # comment
)  # type: ignore[assignment]
```

```py {data-mdtest="snapshot"}
my_object.element[0].subelement = (
    SomeEnumName.VALUE  # comment
)  # type: ignore[assignment]
```

An assignment with a type comment keeps the stable layout. Parenthesizing the value would move
the type comment inside the parentheses, where it is a syntax error for tools that parse type
comments. A `# type: ignore` comment is not a type comment.

```py
my_object.element[0].subelement = a_long_variable_name_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # type: int

my_object.element[0].subelement = a_long_variable_name_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # type: ignore
```

```py {data-mdtest="snapshot"}
# --- stable
my_object.element[
    0
].subelement = a_long_variable_name_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # type: int

my_object.element[
    0
].subelement = a_long_variable_name_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # type: ignore

# --- preview
my_object.element[
    0
].subelement = a_long_variable_name_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # type: int

my_object.element[0].subelement = (
    a_long_variable_name_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  # type: ignore
)
```

We keep the comments of a target when the value is an f-string that has to stay multiline.

```py
my_object.element[  # comment
    0
].subelement = f"{[
    1,
    2,
]}"

my_object.element[  # comment
    0
] = f"{[
    1,
    2,
]}"

my_object.element[  # comment
    0
].subelement = f"{[
    1,
    2,
]}" "implicitly concatenated"

first = my_object.element[  # comment
    0
] = f"{[
    1,
    2,
]}"
```

```py {data-mdtest="snapshot"}
my_object.element[  # comment
    0
].subelement = f"{
    [
        1,
        2,
    ]
}"

my_object.element[  # comment
    0
] = f"{
    [
        1,
        2,
    ]
}"

my_object.element[  # comment
    0
].subelement = (
    f"{
        [
            1,
            2,
        ]
    }"
    "implicitly concatenated"
)

first = my_object.element[  # comment
    0
] = f"{
    [
        1,
        2,
    ]
}"
```

A call or subscript in the value position can break inside its own brackets. If it doesn't fit
beside the target, we only parenthesize it if all of its lines fit then. Otherwise, the extra
indentation could push a line over the limit that fits when we break the target instead, which
is what the second assignment below shows.

```py
my_object.element[0].subelement = a_function_name_that_does_not_fit_beside_the_target_aaaaaaaaaaaaaaaaaaaa(argument)

my_object.element[0].subelement = a_function_name_that_does_not_fit_beside_the_target_aaaaaaaaaaaaaaaaaaaa(aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa)
```

```py {data-mdtest="snapshot"}
# --- stable
my_object.element[
    0
].subelement = a_function_name_that_does_not_fit_beside_the_target_aaaaaaaaaaaaaaaaaaaa(
    argument
)

my_object.element[
    0
].subelement = a_function_name_that_does_not_fit_beside_the_target_aaaaaaaaaaaaaaaaaaaa(
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
)

# --- preview
my_object.element[0].subelement = (
    a_function_name_that_does_not_fit_beside_the_target_aaaaaaaaaaaaaaaaaaaa(argument)
)

my_object.element[
    0
].subelement = a_function_name_that_does_not_fit_beside_the_target_aaaaaaaaaaaaaaaaaaaa(
    aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
)
```

A comment inside the brackets of the value doesn't change the layout.

```py
my_object.element[0].subelement = a_function_name_that_does_not_fit_beside_the_target_aaaaaaaaaaaaaaaaaaaa(argument,  # comment
)
```

```py {data-mdtest="snapshot"}
# --- stable
my_object.element[
    0
].subelement = a_function_name_that_does_not_fit_beside_the_target_aaaaaaaaaaaaaaaaaaaa(
    argument,  # comment
)

# --- preview
my_object.element[0].subelement = (
    a_function_name_that_does_not_fit_beside_the_target_aaaaaaaaaaaaaaaaaaaa(
        argument,  # comment
    )
)
```

The same layout applies to the other targets that can break before their last attribute: a
receiver in parentheses, a list or another collection, and a call without arguments that follows
a call or subscript.

```py
(my_object).subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbdddddddddddddddddd

[first, second].subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbdddddddddddddd

factory(argument)().subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbdddddddddd
```

```py {data-mdtest="snapshot"}
# --- stable
(
    my_object
).subelement = (
    SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbdddddddddddddddddd
)

[
    first,
    second,
].subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbdddddddddddddd

factory(
    argument
)().subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbdddddddddd

# --- preview
(my_object).subelement = (
    SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbdddddddddddddddddd
)

[first, second].subelement = (
    SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbdddddddddddddd
)

factory(argument)().subelement = (
    SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbdddddddddd
)
```

A target with a number as its receiver keeps the stable layout. We add parentheses around the
number, so a rule that looks at the parentheses would give a different result when formatting
the output again.

```py
10.5.subelement = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbddddddddddddddddddddddddd
```

```py {data-mdtest="snapshot"}
(
    10.5
).subelement = (
    SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbddddddddddddddddddddddddd
)
```

We preserve parentheses around the target, and with them the stable layout.

```py
(my_object.element[0].subelement) = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbddddddd
```

```py {data-mdtest="snapshot"}
(
    my_object.element[0].subelement
) = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbddddddd
```

Augmented and annotated assignments still break the target first, which matches Black.

```py
my_object.element[0].subelement += SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbddddddddd

my_object.element[0].subelement: SomeType = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebb
```

```py {data-mdtest="snapshot"}
my_object.element[
    0
].subelement += SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebbbddddddddd

my_object.element[
    0
].subelement: SomeType = SomeEnumName.VERY_VERY_VERY_LONG_ENUM_VALUE_DESCeeeeeebb
```

## Implicit concatenated strings after an attribute target

```toml
preview = "enabled"
```

We join the two parts and parenthesize the joined string together with its comment. The stable
style produces the same output at first, but then breaks the target when formatting that output
again. Keeping the target together avoids this.

```py
my_object.element[0].subelement = "aaaaaaaaaaaaaaaaaaaaaaaaaaa" "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"  # comment
```

```py {data-mdtest="snapshot"}
my_object.element[0].subelement = (
    "aaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"  # comment
)
```

## End-of-line comments

When we add parentheses around the value, we still need to print the comment exactly once.

```py
value.__dict__[key] = (
    "test"  # set some Thrift field to non-None in the struct aa bb cc dd ee
)
value.__dict__.keye = (
    "test"  # set some Thrift field to non-None in the struct aa bb cc dd ee
)
value.__dict__.keye = (
    "test"  # set some Thrift field to non-None in the struct aa bb cc dd ee
)
```

The trailing comma already splits the target. The closing bracket, the equals sign and the
spaces around it take up four columns. Moving the value to an indented line wouldn't save any
space.

```py
a[
    aaaaaaa,
    b,
] = cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc  # comment
```

Without the trailing comma the target stays flat. We move the longer value and its comment
together to the next line.

```py
a[aaaaaaa, b] = (
    cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc  # comment
)

a[aaaaaaa, b] = bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb  # comment
```

## Removing parentheses around a value that fits

```py
a[
    aaaaaaa,
    b
] = (
    cccccccc # comment
)
```

```py {data-mdtest="snapshot"}
a[aaaaaaa, b] = cccccccc  # comment
```

A trailing comma keeps the target expanded. The value and its comment still fit beside `] =`, so
we remove the parentheses around the value.

```py
a[
    aaaaaaa,
    b,
] = (
    cccccccc # comment
)
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa,
    b,
] = cccccccc  # comment
```

The trailing comma splits the first target and the leading comment splits the second. That
leaves enough space after the last equals sign for the value and its comment.

```py
a[
    aaaaaaa,
    b,
] = (
    # leading comment
    b
) = (
    cccccccc # comment
)
```

```py {data-mdtest="snapshot"}
a[
    aaaaaaa,
    b,
] = (
    # leading comment
    b
) = cccccccc  # comment
```

## Type aliases

If the type parameters fit beside the alias name, we put the long value on its own line. If a
parameter itself is too long for the header, we expand the brackets and keep `= str` beside
them.

```py
type A[str, int, number] = VeryLongTypeNameThatShouldBreakFirstToTheRightBeforeSplitngtin

type A[VeryLongTypeNameThatShouldBreakFirstToTheRightBeforeSplitngtinthatExceedsTheWidth] = str

```

```py {data-mdtest="snapshot"}
type A[str, int, number] = (
    VeryLongTypeNameThatShouldBreakFirstToTheRightBeforeSplitngtin
)

type A[
    VeryLongTypeNameThatShouldBreakFirstToTheRightBeforeSplitngtinthatExceedsTheWidth
] = str
```
