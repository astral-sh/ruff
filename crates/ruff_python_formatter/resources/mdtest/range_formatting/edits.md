# Selections after an edit

A selection can start in a condition and end inside the branch, or consist entirely of newly
inserted whitespace.

## Selecting part of a branch

The selection starts at `None` and ends just after the return value. The branch is already
formatted, so we leave it unchanged, including the indentation of `else`.

```py
class Event:
    event_name: ClassVar[str]

    @staticmethod
    def cls_for(event_name: str) -> type[Event]:
        event_cls = _CONCRETE_EVENT_CLASSES.get(event_name)
        if event_cls is not <RANGE_START>None:
            return event_cls<RANGE_END>
        else:
            raise ValueError(f"unknown event name '{event_name}'")
```

```py {data-mdtest="snapshot"}
class Event:
    event_name: ClassVar[str]

    @staticmethod
    def cls_for(event_name: str) -> type[Event]:
        event_cls = _CONCRETE_EVENT_CLASSES.get(event_name)
        if event_cls is not None:
            return event_cls
        else:
            raise ValueError(f"unknown event name '{event_name}'")
```

When only the whitespace before `return` is selected, we delete the extra lines without moving
`return` out of the branch.

```py
class Event:
    event_name: ClassVar[str]

    @staticmethod
    def cls_for(event_name: str) -> type[Event]:
        event_cls = _CONCRETE_EVENT_CLASSES.get(event_name)
        if event_cls is not None:
            <RANGE_START>

            <RANGE_END>
            return event_cls
        else:
            raise ValueError(f"unknown event name '{event_name}'")
```

```py {data-mdtest="snapshot"}
class Event:
    event_name: ClassVar[str]

    @staticmethod
    def cls_for(event_name: str) -> type[Event]:
        event_cls = _CONCRETE_EVENT_CLASSES.get(event_name)
        if event_cls is not None:
            return event_cls
        else:
            raise ValueError(f"unknown event name '{event_name}'")
```

## Inserting list items

We remove the blank lines before `]`. The trailing comma after `3` keeps the list expanded.

```py
a = [
    1,
    2,
    3,<RANGE_START>


    <RANGE_END>
]

print("Don't format this"  )
```

```py {data-mdtest="snapshot"}
a = [
    1,
    2,
    3,
]

print("Don't format this"  )
```

## Deleting an argument

Only whitespace is selected. Without a trailing comma after `d`, the entire call fits back on
one line. The extra spaces in `print` are outside the edit.

```py
call(
    a,
    <RANGE_START>
    <RANGE_END>b,
    c,
    d
)

print("Don't format this"  )
```

```py {data-mdtest="snapshot"}
call(a, b, c, d)

print("Don't format this"  )
```

## Inserting a comment

Only the new comment and its trailing space are selected. We remove that space and leave the
extra spaces inside `print` alone.

```py
#-----------------------------------------------------------------------------
# The user adds a new comment at the end:
<RANGE_START># <RANGE_END>
#-----------------------------------------------------------------------------

print("Don't format this"  )
```

```py {data-mdtest="snapshot"}
#-----------------------------------------------------------------------------
# The user adds a new comment at the end:
#
#-----------------------------------------------------------------------------

print("Don't format this"  )
```

## Ending a selection between functions

The selection includes the gap between functions. We can remove the extra blank lines before
`return` and leave two before the next definition without changing its header.

```py
def convert_str(value: str) -> str:  # Trailing comment
    """Return a string as-is."""

<RANGE_START>

    return value  # Trailing comment
<RANGE_END>
def test  ():
    pass
```

```py {data-mdtest="snapshot"}
def convert_str(value: str) -> str:  # Trailing comment
    """Return a string as-is."""

    return value  # Trailing comment


def test  ():
    pass
```

## A misaligned comment

Selecting just the comment gives us enough context to indent it with the following `print` call.

```py
def test_comment_indent():
<RANGE_START># A misaligned comment<RANGE_END>
    print("test")
```

```py {data-mdtest="snapshot"}
def test_comment_indent():
    # A misaligned comment
    print("test")
```

## Inserting a function after another definition

We adjust the blank lines before the new function without reformatting the preceding one.

```py
def test_start ():
    print("Ideally this gets not reformatted" )

<RANGE_START>
def new_function_inserted_after_test_start ():
    print("This should get formatted" )<RANGE_END>
```

```py {data-mdtest="snapshot"}
def test_start ():
    print("Ideally this gets not reformatted" )


def new_function_inserted_after_test_start():
    print("This should get formatted")
```
