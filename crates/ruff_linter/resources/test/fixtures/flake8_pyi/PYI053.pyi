def f3(
    x: str = "50 character stringgggggggggggggggggggggggggggggg\U0001f600",  # OK
) -> None: ...
def f4(
    x: str = "51 character stringggggggggggggggggggggggggggggggg\U0001f600",  # Error: PYI053
) -> None: ...

def f7(
    x: bytes = b"50 character byte stringggggggggggggggggggggggggg\xff",  # OK
) -> None: ...
def f8(
    x: bytes = b"51 character byte stringgggggggggggggggggggggggggg\xff",  # Error: PYI053
) -> None: ...

qux: bytes = b"51 character byte stringggggggggggggggggggggggggggg\xff"  # Error: PYI053
