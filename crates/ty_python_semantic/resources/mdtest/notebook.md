# Notebook cells

Ruff and ty parse each notebook cell as its own module, so a syntax error confined to one cell is
surfaced instead of being masked by a later cell's content. The error is reported in the cell that
contains it, even when it is anchored at the cell's trailing end.

## Decorator at the end of a cell

A decorator must be immediately followed by a function or class definition. A cell ending in a
decorator is therefore invalid on its own, and the error is anchored at the separator after the
cell. It must still be reported in the decorator's cell rather than leaking into the next one.

```ipynb
{
  "cells": [
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": ["# snapshot\n", "@staticmethod"]
    },
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": ["def f(): ..."]
    }
  ],
  "metadata": {},
  "nbformat": 4,
  "nbformat_minor": 4
}
```

```snapshot
error[invalid-syntax]: Expected class, function definition or async function definition after decorator
 --> src/mdtest_snippet.ipynb:cell 1:2:14
  |
2 | @staticmethod
  |              ^
```

## Unreachable code across cells

An uncaught exception ends execution of the current cell. A user can still run the next cell, so we
don't report `unreachable-after-terminal-statement` on its first statement.

```ipynb
{
  "cells": [
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": ["raise ValueError"]
    },
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": ["print('next cell')  # ok"]
    }
  ],
  "metadata": {},
  "nbformat": 4,
  "nbformat_minor": 4
}
```

## Defensive exits in a later cell

The `raise` in the second cell doesn't make the unreachable `print` in the first cell part of a
defensive check.

```ipynb
{
  "cells": [
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": ["raise ValueError\n", "print('unreachable')  # error: [unreachable-after-terminal-statement]"]
    },
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": ["raise RuntimeError"]
    }
  ],
  "metadata": {},
  "nbformat": 4,
  "nbformat_minor": 4
}
```

## IPython escape commands in type alias definitions

In a notebook, the right-hand side of an assignment can be an IPython escape command such as `!pwd`
or `%ls`. These commands are invalid type expressions, so ty reports `invalid-type-form` in both
`type` statements and `TypeAlias` declarations. Parameters annotated with either alias have type
`Unknown`.

```toml
[environment]
python-version = "3.12"
```

```ipynb
{
  "cells": [
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": [
        "# error: [invalid-type-form] \"IPython escape commands are not allowed\"\n",
        "type T = !pwd"
      ]
    },
    {
      "cell_type": "code",
      "execution_count": null,
      "metadata": {},
      "outputs": [],
      "source": [
        "from typing import TypeAlias\n",
        "\n",
        "# error: [invalid-type-form]\n",
        "U: TypeAlias = %ls\n",
        "\n",
        "def f(x: T, y: U):\n",
        "    reveal_type(x)  # revealed: Unknown\n",
        "    reveal_type(y)  # revealed: Unknown"
      ]
    }
  ],
  "metadata": {},
  "nbformat": 4,
  "nbformat_minor": 4
}
```
