###
# Errors.
###
class A:
    ...


class B:
    ...


class F3(
    A,
    A
):
    ...


class F4(
    A,
    A,
):
    ...


class G3(
    A,
    A,
    B
):
    ...


class G4(
    A,
    A,
    B,
):
    ...


# https://github.com/astral-sh/ruff/issues/18814
class Bar(Foo,  # 1
    Foo  # 2
):
    pass
