# A tuple is one context manager. The parentheses around it must stay, or it
# reads as two context managers.
with ((a, b)):
    pass
with (((a, b))):
    pass
with ((a,)):
    pass
with ((a, b)), c:
    pass
with (c, (a, b)):
    pass
with ((a, b), c):
    pass
with ((a, b), (c, d)):
    pass
with (c, ((a, b))):
    pass
with ((a, *b)):
    pass
with ((x for x in y)):
    pass
async def f():
    async with ((a, b)):
        pass
