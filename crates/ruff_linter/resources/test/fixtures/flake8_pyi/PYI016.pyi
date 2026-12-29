import typing

# Should emit in cases with newlines
field18: typing.Union[
    set[
        int  # foo
    ],
    set[
        int  # bar
    ],
]  # Error, newline and comment will not be emitted in message


# Should emit in cases with newlines
field23: set[  # foo
    int] | set[int]
