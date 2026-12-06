"""Test cases for N807 (dunder function name)."""


# --- Module scope: documented dunder names (must NOT be flagged) ---

# Allowed under PEP 562.
def __getattr__(name):
    ...


def __dir__():
    return []


# Allowed to make a module pickleable (CPython #87259) -- N807 must not fire here.
def __reduce_ex__(protocol):
    return __import__, (__name__, None, None, ("",))


# --- Module scope: invented dunders (SHOULD be flagged) ---


def __my_invented_dunder__():
    ...


# --- Class scope: dunders are methods, so they are not checked by N807 ---


class Foo:
    def __init__(self):
        ...

    def __my_invented_method__(self):
        ...
