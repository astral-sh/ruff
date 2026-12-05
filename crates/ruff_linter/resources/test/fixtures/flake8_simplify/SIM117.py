# SIM117 — two pairs: outer sync pair and inner async pair each combine.
async def f():
    with A():
        with B():
            async with C():
                async with D():
                    pass
