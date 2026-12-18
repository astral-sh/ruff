# Parentheses in annotated assignments

The annotation and the value can each need parentheses when the assignment breaks.

```py
# Regression test: Don't forget the parentheses in the value when breaking
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: int = a + 1 * a

bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb: Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()
)
```

```snapshot
# Regression test: Don't forget the parentheses in the value when breaking
aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: int = (
    a + 1 * a
)

bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb: Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()
)
```

```py
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb: (
    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
)= Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()

JSONSerializable: TypeAlias = (
    "str | int | float | bool | None | list | tuple | JSONMapping"
)
```

```snapshot
bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb: Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb = (
    Bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb()
)

JSONSerializable: TypeAlias = (
    "str | int | float | bool | None | list | tuple | JSONMapping"
)
```

```py
JSONSerializable: str | int | float | bool | None | list | tuple | JSONMapping = {1, 2, 3, 4}

JSONSerializable: str | int | float | bool | None | list | tuple | JSONMapping = aaaaaaaaaaaaaaaa

D: (E := 4) = (F := 5)
```

```snapshot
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

```py
# Regression test: Don't forget the parentheses in the annotation when breaking
class DefaultRunner:
    task_runner_cls: TaskRunnerProtocol | typing.Callable[[], typing.Any] = DefaultTaskRunner


# Preserve parentheses around invalid type expressions.
def preserve_invalid_type_expressions_in_annotations():
    named: (value := int) = 1
    yielded_with_value: (yield 1) = 1
    yielded: (yield 1)
    yielded_from: (yield from iter) = 1
```

```snapshot
# Regression test: Don't forget the parentheses in the annotation when breaking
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

```py
async def preserve_invalid_type_expressions_in_async_annotations():
    awaited: (await g()) = 1
    bare_awaited: (await g())
```
