from typing import TypeVar


x: "int" | str  # TC010
x: ("int" | str) | "bool"  # TC010


def func():
    x: "int" | str  # OK


z: list[str, str | "int"] = []  # TC010

type A = Value["int" | str]  # OK

OldS = TypeVar('OldS', int | 'str', str)  # TC010

x: ("int"  # TC010 (unsafe fix)
    " | str" | None)

OldT = TypeVar("OldT", ("int"  # TC010 (unsafe fix)
                        " | str" | None))

x: """int |
str""" | None  # TC010 (tricky multiline string case)

x: "int # comment" | None = 1  # TC010
x: """\nint # comment\n""" | None  # TC010
