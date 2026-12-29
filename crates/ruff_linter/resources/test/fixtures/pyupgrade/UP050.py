class A(
    metaclass=type
):
    ...


class A(
    metaclass=type
    #
):
    ...


class A(
    metaclass=type,
    #
):
    ...


class B(
    A,
    metaclass=type,
):
    ...
