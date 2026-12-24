import os


async def foo():
    await asyncio.to_thread(os.popen)


async def foo():
    os.spawnl()


async def foo():
    os.fspath("foo")
