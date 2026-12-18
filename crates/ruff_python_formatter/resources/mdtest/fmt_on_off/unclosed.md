# Suppression without a matching `fmt: on`

## A trailing comment in a nested suite

The suppressed region extends to the end of the file. The last comment still belongs to the
nested suite.

```py
# fmt: off
from dataclasses import dataclass

if True:
    if False:
        x: int # Optional[int]
```

## A trailing comment at the end of a suite

Both trailing comments are regression tests for
[#8211](https://github.com/astral-sh/ruff/issues/8211).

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

```snapshot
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

```snapshot
def test():
    # fmt: off
    not   formatted

    if unformatted +  a:
        pass


# Gets formatted again
a + b
```
