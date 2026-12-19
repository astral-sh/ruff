# Selections after an edit

A selection can start in a condition and end inside the branch, or consist entirely of newly
inserted whitespace.

## Selecting part of a branch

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

```snapshot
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

```snapshot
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

The selection includes the blank lines before the closing bracket.

```py
a = [
    1,
    2,
    3,<RANGE_START>


    <RANGE_END>
]

print("Don't format this"  )
```

```snapshot
a = [
    1,
    2,
    3,
]

print("Don't format this"  )
```

## Deleting an argument

The selection covers only whitespace, but removing it affects the layout of the call.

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

```snapshot
call(a, b, c, d)

print("Don't format this"  )
```

## Inserting a comment

```py
#-----------------------------------------------------------------------------
# The user adds a new comment at the end:
<RANGE_START># <RANGE_END>
#-----------------------------------------------------------------------------

print("Don't format this"  )
```

```snapshot
#-----------------------------------------------------------------------------
# The user adds a new comment at the end:
#
#-----------------------------------------------------------------------------

print("Don't format this"  )
```

## Ending a selection between functions

```py
def convert_str(value: str) -> str:  # Trailing comment
    """Return a string as-is."""

<RANGE_START>

    return value  # Trailing comment
<RANGE_END>
def test  ():
    pass
```

```snapshot
def convert_str(value: str) -> str:  # Trailing comment
    """Return a string as-is."""

    return value  # Trailing comment


def test  ():
    pass
```

## A misaligned comment

```py
def test_comment_indent():
<RANGE_START># A misaligned comment<RANGE_END>
    print("test")
```

```snapshot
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

```snapshot
def test_start ():
    print("Ideally this gets not reformatted" )


def new_function_inserted_after_test_start():
    print("This should get formatted")
```
