def broken(x)
    """Missing colon: the file has a syntax error, so AST-based rules don't run."""
    return True


def f():
    # These suppressions can't be judged unused: E741 and F841 abstained because of the
    # syntax error above.
    # ruff: disable[E741]
    I = 1
    # ruff: enable[E741]
    unused = 1  # ruff: ignore[F841]
    # Unknown codes are still reported.
    other = 1  # ruff: ignore[F841, XYZ999]
