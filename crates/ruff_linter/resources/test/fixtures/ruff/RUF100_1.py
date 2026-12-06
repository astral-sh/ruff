def f():
    # This should ignore the first error.
    from typing import (
        Mapping,  # noqa: F401
        Union,
    )


pass
