# Module-level dunder hooks supported by Python.
def __reduce_ex__(protocol):
    return __import__, (__name__, None, None, ("",))


def __custom_dunder__():
    pass
