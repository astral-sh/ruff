from typing import cast, Literal


class C[_T]:
    v1 = cast(_T, ...)
    v2 = cast('_T', ...)
    v3 = cast("\u005fT", ...)

    def _(self):
        v1 = cast(_T, ...)
        v2 = cast('_T', ...)
        v3 = cast("\u005fT", ...)

# Preserve the escaped spelling in both annotations.
