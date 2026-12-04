# Errors

s = set()

for x in [1, 2, 3]:
    s.add(x)

for x in {1, 2, 3}:
    s.add(x)

for x in (1, 2, 3):
    s.add(x)

for x in (1, 2, 3):
    s.discard(x)

for x in (1, 2, 3):
    s.add(x + 1)

for x, y in ((1, 2), (3, 4)):
    s.add((x, y))

num = 123

for x in (1, 2, 3):
    s.add(num)

for x in (1, 2, 3):
    s.add((num, x))

for x in (1, 2, 3):
    s.add(x + num)

# https://github.com/astral-sh/ruff/issues/15936
for x in 1, 2, 3:
    s.add(x)

for x in 1, 2, 3:
    s.add(f"{x}")

for x in (
    1,  # Comment
    2, 3
):
    s.add(f"{x}")


# False negative

class C:
    s: set[int]


c = C()
for x in (1, 2, 3):
    c.s.add(x)


# Ok

s.update(x for x in (1, 2, 3))

for x in (1, 2, 3):
    s.add(x)
else:
    pass


async def f(y):
    async for x in y:
        s.add(x)


def g():
    for x in (set(),):
        x.add(x)


# Test cases for lambda and ternary expressions - https://github.com/astral-sh/ruff/issues/18590

s = set()

for x in lambda: 0:
    s.discard(-x)

for x in (1,) if True else (2,):
    s.add(-x)

# don't add extra parens
for x in (lambda: 0):
    s.discard(-x)

for x in ((1,) if True else (2,)):
    s.add(-x)

# don't add parens directly in function call
for x in lambda: 0:
    s.discard(x)

for x in (1,) if True else (2,):
    s.add(x)

# https://github.com/astral-sh/ruff/issues/21098
for x in ("abc", "def"):
    s.add(c for c in x)

# don't add extra parens for already parenthesized generators
for x in ("abc", "def"):
    s.add((c for c in x))


# Loop target rebound before being read after the loop (still an error)
def _():
    s = {1, 2}
    for x in (2, 3):
        s.add(x)
    x = 10
    print(x)


# Ok (post-loop / external target uses and invalid rewrites)
# https://github.com/astral-sh/ruff/issues/18575
def _():
    s = {1, 2}
    for x in (2, 3):
        s.add(x)
    print(x)


def _():
    s = {1, 2}
    for x in (2, 3):
        s.discard(x)
    print(x)


def _():
    s = {1, 2}
    for a, b in [(1, 2)]:
        s.add(a)
    print(b)


def _():
    s = {1, 2}
    for [*[*a]], b in [([[1]], 2)]:
        s.add(b)
    print(a)


def _():
    s = {1, 2}
    for x in (2, 3):
        s.add(x)

    def inner():
        return x

    return inner


def _():
    global x
    s = set()
    for x in (1, 2):
        s.add(x)


def _():
    outer = 0

    def inner():
        nonlocal outer
        s = set()
        for outer in (1, 2):
            s.add(outer)


def _():
    s = set()
    x = 0
    while x < 1:
        print(x)
        for x in (1, 2):
            s.add(x)


def _():
    class C:
        x: int

    c = C()
    s = set()
    for c.x in (1, 2):
        s.add(c.x)


def _():
    s = set()
    for x in (1, 2):
        s.add(x := x + 1)


def _():
    s = set()
    for x in [(1, 2)]:
        s.add(*x)


def _():
    s = set()
    for s in [set()]:
        s.add(s)


def add_batches(batches):
    x: int
    s = set()
    for i, batch in enumerate(batches):
        if i and x:
            pass
        for x in batch:
            s.add(x)


__all__ = ["exported_x"]

s_all = set()
for exported_x in (1, 2):
    s_all.add(exported_x)


def _(outer_items):
    for _ in outer_items:
        def inner(batches):
            s = set()
            for x in batches:
                s.add(x)
