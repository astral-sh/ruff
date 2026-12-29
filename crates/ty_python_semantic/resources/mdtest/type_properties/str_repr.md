# `__str__` and `__repr__`

```py
from typing_extensions import Literal, LiteralString
from enum import Enum

class Answer(Enum):
    NO = 0
    YES = 1

def _(
    a: Literal[1],
    b: Literal[True],
    c: Literal[False],
    d: Literal["ab'cd"],
    e: Literal[Answer.YES],
    f: LiteralString,
    g: int,
    h: Literal['say "hi"'],
    i: Literal['it\'s "x"'],
    j: Literal["a\tb\\"],
    k: Literal["\n\r\x05\x7f"],
    l: Literal["caf\xe9"],
):
    reveal_type(str(a))  # revealed: str
    reveal_type(str(b))  # revealed: str
    reveal_type(str(c))  # revealed: str
    reveal_type(str(d))  # revealed: str
    reveal_type(str(e))  # revealed: str
    reveal_type(str(f))  # revealed: str
    reveal_type(str(g))  # revealed: str

    reveal_type(repr(a))  # revealed: Literal["1"]
    reveal_type(repr(b))  # revealed: Literal["True"]
    reveal_type(repr(c))  # revealed: Literal["False"]
    reveal_type(repr(d))  # revealed: Literal["\"ab'cd\""]
    # TODO: this could be `<Answer.YES: 1>`
    reveal_type(repr(e))  # revealed: str
    reveal_type(repr(f))  # revealed: LiteralString
    reveal_type(repr(g))  # revealed: str
    # Like CPython: single quotes unless the string has a single quote and no double quote;
    # backslashes, the chosen quote character and non-printable characters are escaped.
    reveal_type(repr(h))  # revealed: Literal["'say \"hi\"'"]
    reveal_type(repr(i))  # revealed: Literal["'it\\'s \"x\"'"]
    reveal_type(repr(j))  # revealed: Literal["'a\\tb\\\\'"]
    reveal_type(repr(k))  # revealed: Literal["'\\n\\r\\x05\\x7f'"]
    # How `repr` escapes non-ASCII characters depends on the Python version's Unicode database.
    reveal_type(repr(l))  # revealed: LiteralString
```

A quoted PEP 613 alias is a string literal at runtime. ty stores the type it denotes and discards
the original spelling, so we can infer only `LiteralString` here.

```py
from typing_extensions import TypeAlias

Alias: TypeAlias = "int"
reveal_type(repr(Alias))  # revealed: LiteralString
reveal_type(f"{Alias}")  # revealed: LiteralString
```
