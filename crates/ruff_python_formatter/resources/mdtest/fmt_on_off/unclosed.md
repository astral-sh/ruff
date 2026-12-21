# Suppression without a matching `fmt: on`

## A trailing comment in a nested suite

Stopping at the end of the last statement would [drop the trailing
comment](https://github.com/astral-sh/ruff/issues/8211). We include `# Optional[int]` even when
the last statement is nested inside two `if` statements.

```py
# fmt: off
from dataclasses import dataclass

if True:
    if False:
        x: int # Optional[int]
```

## A trailing comment at the end of a suite

The class body also ends at the end of the file. We preserve the comment on the last field,
including the single space before `#`.

```py
# fmt: off
from dataclasses import dataclass

@dataclass
class A:
    x: int # Optional[int]
```

## Comments after the last suppressed statement

The next statement at module scope is outside the suppressed region.

```py
def test():
    # fmt: off

    a  + b



        # suppressed comments

a   + b # formatted
```

```py {data-mdtest="snapshot"}
def test():
    # fmt: off

    a  + b



        # suppressed comments


a + b  # formatted
```

## Leaving a suite without `fmt: on`

Formatting resumes outside the function even though the body has no matching `# fmt: on`.

```py
def test():
    # fmt: off
    not   formatted

    if unformatted +  a:
        pass

# Gets formatted again
a   + b
```

```py {data-mdtest="snapshot"}
def test():
    # fmt: off
    not   formatted

    if unformatted +  a:
        pass


# Gets formatted again
a + b
```
