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

## An annotation with its own parentheses

In preview at width 21, the call and subscript can break inside their delimiters. The attribute and
joined string need parentheses around the value to keep the annotation on one line.
At width 16, even the opening parenthesis won't fit, so we split the annotation.

```toml
[[case]]
name = "annotation fits"
line-width = 21

[[case]]
name = "annotation needs a break"
line-width = 16
```

```py
x: A | (B | C) = bar(b)
x: A | (B | C) = bar[b]
x: A | (B | C) = bar.baz
x: A | (B | C) = "a" "bcde"
```

```py {data-mdtest="snapshot"}
# --- annotation fits (stable), annotation needs a break
x: A | (
    B | C
) = bar(b)
x: A | (
    B | C
) = bar[b]
x: A | (
    B | C
) = bar.baz
x: A | (
    B | C
) = "abcde"

# --- annotation fits (preview)
x: A | (B | C) = bar(
    b
)
x: A | (B | C) = bar[
    b
]
x: A | (B | C) = (
    bar.baz
)
x: A | (B | C) = (
    "abcde"
)
```

## A forced break in the target

Splitting the target adds a trailing comma. When that comma forces the target to break
on the second pass, the call still needs to fit on the last line.

```toml
line-width = 13
```

```py
x[i], y[j] = foo()(bar)
```

```py {data-mdtest="snapshot"}
(
    x[i],
    y[j],
) = foo()(
    bar
)
```

## Comments on the target of an interpolated string assignment

The trailing comma inside the interpolation prevents flattening the string. Keep the target
comment when falling back to multiline formatting.

```py
d[i  # type: ignore[attr-defined]
] = f"{
    g(x,)
}"
d[i  # index
] = f"{
    g(x,)
}" "b"
```

```py {data-mdtest="snapshot"}
d[
    i  # type: ignore[attr-defined]
] = f"{
    g(
        x,
    )
}"
d[
    i  # index
] = (
    f"{
        g(
            x,
        )
    }"
    "b"
)
```

## Keeping an annotation together

In preview, the opening parenthesis in `foo(` doesn't fit, but the one after the assignment
operator does. Keep the annotation together, even when its brackets could split.
A comment on the call should stay separate from a type ignore on the statement.

```toml
line-width = 14
```

```py
x: A | [B] = foo(a,b,c)
x: A | [B] = (foo(a,b)  # rhs
)  # type: ignore[attr-defined]
```

```py {data-mdtest="snapshot"}
# --- stable
x: A | [
    B
] = foo(
    a, b, c
)
x: A | [
    B
] = foo(
    a, b
)  # rhs  # type: ignore[attr-defined]

# --- preview
x: A | [B] = (
    foo(
        a,
        b,
        c,
    )
)
x: A | [B] = (
    foo(
        a, b
    )  # rhs
)  # type: ignore[attr-defined]
```

## A flattened lambda default in the target

The trailing comma is removed when the lambda's parameters are flattened. Its
request to expand the enclosing group should disappear with it on the first pass.

```toml
line-width = 40
```

```py
x: A | [lambda key=f(x,y,): g(key)] = f(a,b)
```

```py {data-mdtest="snapshot"}
# --- stable
x: A | [
    lambda key=f(x, y): g(key)
] = f(a, b)

# --- preview
x: A | [lambda key=f(x, y): g(key)] = f(
    a, b
)
```

## A callee that doesn't fit after the annotation

In preview, wrapping the value keeps the annotation on one line.
After joining two strings, the same rule should apply to the single string.

```toml
line-width = 88
```

```py
results[item]: Event | (ModelTrainingCompleted | ModelTrainingCancelled) = choose_default_event_for_task(current_task, fallback)
results[item]: Event | (ModelTrainingCompleted | ModelTrainingCancelled) = "default_" "event_instance"
```

```py {data-mdtest="snapshot"}
# --- stable
results[item]: Event | (
    ModelTrainingCompleted | ModelTrainingCancelled
) = choose_default_event_for_task(current_task, fallback)
results[item]: Event | (
    ModelTrainingCompleted | ModelTrainingCancelled
) = "default_event_instance"

# --- preview
results[item]: Event | (ModelTrainingCompleted | ModelTrainingCancelled) = (
    choose_default_event_for_task(current_task, fallback)
)
results[item]: Event | (ModelTrainingCompleted | ModelTrainingCancelled) = (
    "default_event_instance"
)
```
