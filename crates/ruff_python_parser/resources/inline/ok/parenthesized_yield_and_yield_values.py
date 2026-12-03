def generate(flag, items):
    (yield) if flag else None
    yield 1 if flag else None
    ((yield), 1)
    yield (item for item in items)
    yield from (item for item in items)
