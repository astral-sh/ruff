# Parentheses in annotated assignments

The annotation fits beside the target. We wrap the value after `=`, even when the input has
parentheses around the annotation instead.

```py
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: int = a + 1 * a

bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb: Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()
)
```

```py {data-mdtest="snapshot"}
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: int = (
    a + 1 * a
)

bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb: Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()
)
```

A quoted type alias has no brackets or operators where we could break. We keep the string on an
indented line inside parentheses.

```py
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb: (
    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
)= Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()

JSONSerializable: TypeAlias = (
    "str | int | float | bool | None | list | tuple | JSONMapping"
)
```

```py {data-mdtest="snapshot"}
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb: Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()
)

JSONSerializable: TypeAlias = (
    "str | int | float | bool | None | list | tuple | JSONMapping"
)
```

With a set on the right, we break inside its braces. A bare name has no such break, so we wrap
it in parentheses. The two assignment expressions need their parentheses even on a single line.

```py
JSONSerializable: str | int | float | bool | None | list | tuple | JSONMapping = {1, 2, 3, 4}

JSONSerializable: str | int | float | bool | None | list | tuple | JSONMapping = aaaaaaaaaaaaaaaa

D: (E := 4) = (F := 5)
```

```py {data-mdtest="snapshot"}
JSONSerializable: str | int | float | bool | None | list | tuple | JSONMapping = {
    1,
    2,
    3,
    4,
}

JSONSerializable: str | int | float | bool | None | list | tuple | JSONMapping = (
    aaaaaaaaaaaaaaaa
)

D: (E := 4) = (F := 5)
```

The union fits on the first line with `task_runner_cls`. We need parentheses around
`DefaultTaskRunner` to put it on the next line
([#5732](https://github.com/astral-sh/ruff/pull/5732)).

```py
class DefaultRunner:
    task_runner_cls: TaskRunnerProtocol | typing.Callable[[], typing.Any] = DefaultTaskRunner


# Preserve parentheses around invalid type expressions.
def preserve_invalid_type_expressions_in_annotations():
    named: (value := int) = 1
    yielded_with_value: (yield 1) = 1
    yielded: (yield 1)
    yielded_from: (yield from iter) = 1
```

```py {data-mdtest="snapshot"}
class DefaultRunner:
    task_runner_cls: TaskRunnerProtocol | typing.Callable[[], typing.Any] = (
        DefaultTaskRunner
    )


# Preserve parentheses around invalid type expressions.
def preserve_invalid_type_expressions_in_annotations():
    named: (value := int) = 1
    yielded_with_value: (yield 1) = 1
    yielded: (yield 1)
    yielded_from: (yield from iter) = 1
```

In an async function, we preserve the parentheses around `await g()` when it appears in an
annotation. Assigning a value to the variable makes no difference.

```py
async def preserve_invalid_type_expressions_in_async_annotations():
    awaited: (await g()) = 1
    bare_awaited: (await g())
```
