def generate(items):
    (yield item for item in items)
    (yield from item for item in items)
    (yield x for x in (yield, 1))

async def generate_async(items):
    (yield item async for item in items)
    (yield item async item in items)
