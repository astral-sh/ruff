# Notebook `await` expressions (`PLE1142`)

```toml
target-version = "py315"
lint.select = ["PLE1142"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

Top-level `await` is accepted in notebook cells, including inside a module-level conditional. A
synchronous function in the same cell still reports an `await` expression.

`await_outside_async.ipynb`:

```ipynb
{
 "cells": [
  {
   "cell_type": "code",
   "execution_count": null,
   "metadata": {},
   "outputs": [],
   "source": [
    "import asyncio\n",
    "\n",
    "await asyncio.sleep(1)  # This is okay\n",
    "\n",
    "if True:\n",
    "    await asyncio.sleep(1)  # This is okay\n",
    "\n",
    "def foo():\n",
    "    # snapshot: await-outside-async\n",
    "    await asyncio.sleep(1)  # # [await-outside-async]"
   ]
  }
 ],
 "metadata": {
  "kernelspec": {
   "display_name": "base",
   "language": "python",
   "name": "python3"
  },
  "language_info": {
   "codemirror_mode": {
    "name": "ipython",
    "version": 3
   },
   "file_extension": ".py",
   "mimetype": "text/x-python",
   "name": "python",
   "nbconvert_exporter": "python",
   "pygments_lexer": "ipython3",
   "version": "3.8.5"
  }
 },
 "nbformat": 4,
 "nbformat_minor": 2
}
```

```snapshot
error[PLE1142]: `await` should be used within an async function
  --> src/await_outside_async.ipynb:cell 1:10:5
   |
10 |     await asyncio.sleep(1)  # # [await-outside-async]
   |     ^^^^^^^^^^^^^^^^^^^^^^
```
