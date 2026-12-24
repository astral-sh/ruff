import os


async def foo():
    os.popen()


async def foo():
    await asyncio.to_thread(os.spawnl)


async def foo():
    os.fspath("foo")
