with ((a := 1)):
    pass
with (((a := 1))):
    pass
with ((a := (yield))):
    pass
with ((a := 1)), b:
    pass
async def f():
    async with ((a := 1)):
        pass
