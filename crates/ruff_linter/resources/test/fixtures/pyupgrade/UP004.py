class A(
    object,
):
    ...


class A(
    object,
    #
):
    ...


class A(
    object
    #
):
    ...


class B(
    A,
    object,
):
    ...


class B(
    # Comment on A.
    A,
    object,
):
    ...


class A(
    object,
):
    ...
