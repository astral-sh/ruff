# OK: module-level dunders documented for modules (PEP 562 and pickle).
def __getattr__(name):
    raise AttributeError(name)


def __dir__():
    return []


def __reduce_ex__(protocol):
    return (lambda: None, ())


# N807: undocumented module-level dunder.
def __my_function__():
    pass


def outer():
    # N807: the module-level exceptions do not apply to nested functions.
    def __getattr__(name):
        raise AttributeError(name)

    def __reduce_ex__(protocol):
        return (lambda: None, ())


class C:
    # OK: methods are not checked by N807.
    def __my_method__(self):
        pass
