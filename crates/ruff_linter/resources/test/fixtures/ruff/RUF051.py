d = {}

if None in d:                       # None
    del d[
        # Comment in the middle
        None
    ]

if ... in d:                        # Ellipsis
    del d[
                                    # Comment in the middle, indented
        ...]

if r"\foo" in d:                    # Raw string
    del d['\\foo']

if b"" in d:
    del d[
        b''''''
    ]

if None in d:
    del d[
        None
    ]

if ... in d:
    del d[
        ...]

if r"\foo" in d:
    del d['\\foo']
