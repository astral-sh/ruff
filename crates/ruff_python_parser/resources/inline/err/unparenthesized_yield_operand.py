def generate(flag):
    yield if flag else None
    (yield, 1)
    with (yield or 1): pass
