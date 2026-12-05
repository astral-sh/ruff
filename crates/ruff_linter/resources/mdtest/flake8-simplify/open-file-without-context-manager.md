# `open-file-without-context-manager` (`SIM115`)

```toml
target-version = "py315"
lint.select = ["SIM115"]
```

## Opening and managing file resources

Opening a file outside a context manager is reported, even if it is later closed explicitly. The
builtin `open` and imported, qualified, or aliased `Path.open` calls are recognized.

```py
import contextlib
import pathlib
import pathlib as pl
from pathlib import Path
from pathlib import Path as P

# snapshot: open-file-without-context-manager
f = open("foo.txt")
# snapshot: open-file-without-context-manager
f = Path("foo.txt").open()
# snapshot: open-file-without-context-manager
f = pathlib.Path("foo.txt").open()
# snapshot: open-file-without-context-manager
f = pl.Path("foo.txt").open()
# snapshot: open-file-without-context-manager
f = P("foo.txt").open()
data = f.read()
f.close()
```

```snapshot
error[SIM115]: Use a context manager for opening files
 --> src/mdtest_snippet.py:8:5
  |
8 | f = open("foo.txt")
  |     ^^^^


error[SIM115]: Use a context manager for opening files
  --> src/mdtest_snippet.py:10:5
   |
10 | f = Path("foo.txt").open()
   |     ^^^^^^^^^^^^^^^^^^^^


error[SIM115]: Use a context manager for opening files
  --> src/mdtest_snippet.py:12:5
   |
12 | f = pathlib.Path("foo.txt").open()
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[SIM115]: Use a context manager for opening files
  --> src/mdtest_snippet.py:14:5
   |
14 | f = pl.Path("foo.txt").open()
   |     ^^^^^^^^^^^^^^^^^^^^^^^


error[SIM115]: Use a context manager for opening files
  --> src/mdtest_snippet.py:16:5
   |
16 | f = P("foo.txt").open()
   |     ^^^^^^^^^^^^^^^^^
```

A `with` statement or an `ExitStack` entry manages the resource. The asynchronous entry form and a
context-stack alias are accepted as well.

```py
# OK
with open("foo.txt") as f:
    data = f.read()

# OK
with contextlib.ExitStack() as exit_stack:
    f = exit_stack.enter_context(open("filename"))

# OK
with contextlib.ExitStack() as stack:
    files = [stack.enter_context(open(fname)) for fname in filenames]
    close_files = stack.pop_all().close


# OK
async def foo():
    with contextlib.AsyncExitStack() as exit_stack:
        f = await exit_stack.enter_async_context(open("filename"))


# OK (false negative)
with contextlib.ExitStack():
    f = exit_stack.enter_context(open("filename"))
```

Merely being inside an `ExitStack` block does not manage a separately opened file.

```py
with contextlib.ExitStack():
    # snapshot: open-file-without-context-manager
    f = open("filename")

# OK
with contextlib.ExitStack() as exit_stack:
    exit_stack_ = exit_stack
    f = exit_stack_.enter_context(open("filename"))
```

```snapshot
error[SIM115]: Use a context manager for opening files
  --> src/mdtest_snippet.py:44:9
   |
44 |     f = open("filename")
   |         ^^^^
```

Immediately closing the opened file and implementing a custom context manager are accepted.

```py
# OK (quick one-liner to clear file contents)
open("filename", "w").close()
pathlib.Path("filename").open("w").close()


# OK (custom context manager)
class MyFile:
    def __init__(self, filename: str):
        self.filename = filename

    def __enter__(self):
        self.file = open(self.filename)

    def __exit__(self, exc_type, exc_val, exc_tb):
        self.file.close()
```

The rule also recognizes file resources opened by standard-library modules.

```py
import tempfile
import tarfile
from tarfile import TarFile
import zipfile
import io
import codecs
import bz2
import gzip
import dbm
import dbm.gnu
import dbm.ndbm
import dbm.dumb
import lzma
import shelve
import tokenize
import wave
import fileinput
```

Temporary files and archive members are reported when their resources are not managed.

```py
# snapshot: open-file-without-context-manager
f = tempfile.NamedTemporaryFile()
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = tempfile.TemporaryFile()
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = tempfile.SpooledTemporaryFile()
# snapshot: open-file-without-context-manager
f = tarfile.open("foo.tar")
# snapshot: open-file-without-context-manager
f = TarFile("foo.tar").open()
# snapshot: open-file-without-context-manager
f = tarfile.TarFile("foo.tar").open()
# snapshot: open-file-without-context-manager
f = tarfile.TarFile().open()
# snapshot: open-file-without-context-manager
f = zipfile.ZipFile("foo.zip").open("foo.txt")
```

```snapshot
error[SIM115]: Use a context manager for opening files
  --> src/mdtest_snippet.py:83:5
   |
83 | f = tempfile.NamedTemporaryFile()
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[SIM115]: Use a context manager for opening files
  --> src/mdtest_snippet.py:89:5
   |
89 | f = tarfile.open("foo.tar")
   |     ^^^^^^^^^^^^


error[SIM115]: Use a context manager for opening files
  --> src/mdtest_snippet.py:91:5
   |
91 | f = TarFile("foo.tar").open()
   |     ^^^^^^^^^^^^^^^^^^^^^^^


error[SIM115]: Use a context manager for opening files
  --> src/mdtest_snippet.py:93:5
   |
93 | f = tarfile.TarFile("foo.tar").open()
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[SIM115]: Use a context manager for opening files
  --> src/mdtest_snippet.py:95:5
   |
95 | f = tarfile.TarFile().open()
   |     ^^^^^^^^^^^^^^^^^^^^^^


error[SIM115]: Use a context manager for opening files
  --> src/mdtest_snippet.py:97:5
   |
97 | f = zipfile.ZipFile("foo.zip").open("foo.txt")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

I/O, codec, and compression helpers are handled similarly.

```py
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = io.open("foo.txt")
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = io.open_code("foo.txt")
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = codecs.open("foo.txt")
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = bz2.open("foo.txt")
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = gzip.open("foo.txt")
```

Database and compressed-file constructors are also recognized.

```py
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = dbm.open("foo.db")
# snapshot: open-file-without-context-manager
f = dbm.gnu.open("foo.db")
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = dbm.ndbm.open("foo.db")
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = dbm.dumb.open("foo.db")
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = lzma.open("foo.xz")
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = lzma.LZMAFile("foo.xz")
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = shelve.open("foo.db")
```

```snapshot
error[SIM115]: Use a context manager for opening files
   --> src/mdtest_snippet.py:111:5
    |
111 | f = dbm.gnu.open("foo.db")
    |     ^^^^^^^^^^^^
```

Tokenizing, audio, archive, and file-input helpers are included.

```py
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = tokenize.open("foo.py")
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = wave.open("foo.wav")
# snapshot: open-file-without-context-manager
f = tarfile.TarFile.taropen("foo.tar")
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = fileinput.input("foo.txt")
# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = fileinput.FileInput("foo.txt")
```

```snapshot
error[SIM115]: Use a context manager for opening files
   --> src/mdtest_snippet.py:127:5
    |
127 | f = tarfile.TarFile.taropen("foo.tar")
    |     ^^^^^^^^^^^^^^^^^^^^^^^
```

```py
with contextlib.suppress(Exception):
    # The following line is for example's sake.
    # For some f's above, this would raise an error (since it'd be f.readline() etc.)
    data = f.read()

f.close()
```

Using the temporary-file and archive helpers as context managers avoids the diagnostic, including
nested archive-member contexts.

```py
# OK
with tempfile.TemporaryFile() as f:
    data = f.read()

# OK
with tarfile.open("foo.tar") as f:
    data = f.add("foo.txt")

# OK
with tarfile.TarFile("foo.tar") as f:
    data = f.add("foo.txt")

# OK
with tarfile.TarFile("foo.tar").open() as f:
    data = f.add("foo.txt")

# OK
with zipfile.ZipFile("foo.zip") as f:
    data = f.read("foo.txt")

# OK
with zipfile.ZipFile("foo.zip").open("foo.txt") as f:
    data = f.read()

# OK
with zipfile.ZipFile("foo.zip") as zf:
    with zf.open("foo.txt") as f:
        data = f.read()
```

The corresponding I/O, codec, compression, and database context-manager forms are accepted.

```py
# OK
with io.open("foo.txt") as f:
    data = f.read()

# OK
with io.open_code("foo.txt") as f:
    data = f.read()

# OK
with codecs.open("foo.txt") as f:
    data = f.read()

# OK
with bz2.open("foo.txt") as f:
    data = f.read()

# OK
with gzip.open("foo.txt") as f:
    data = f.read()

# OK
with dbm.open("foo.db") as f:
    data = f.get("foo")

# OK
with dbm.gnu.open("foo.db") as f:
    data = f.get("foo")

# OK
with dbm.ndbm.open("foo.db") as f:
    data = f.get("foo")

# OK
with dbm.dumb.open("foo.db") as f:
    data = f.get("foo")
```

The other recognized helpers are accepted as context managers too.

```py
# OK
with lzma.open("foo.xz") as f:
    data = f.read()

# OK
with lzma.LZMAFile("foo.xz") as f:
    data = f.read()

# OK
with shelve.open("foo.db") as f:
    data = f["foo"]

# OK
with tokenize.open("foo.py") as f:
    data = f.read()

# OK
with wave.open("foo.wav") as f:
    data = f.readframes(1024)

# OK
with tarfile.TarFile.taropen("foo.tar") as f:
    data = f.add("foo.txt")

# OK
with fileinput.input("foo.txt") as f:
    data = f.readline()

# OK
with fileinput.FileInput("foo.txt") as f:
    data = f.readline()
```

Immediately calling `close` avoids the diagnostic for each recognized helper.

```py
# OK (quick one-liner to clear file contents)
tempfile.NamedTemporaryFile().close()
tempfile.TemporaryFile().close()
tempfile.SpooledTemporaryFile().close()
tarfile.open("foo.tar").close()
tarfile.TarFile("foo.tar").close()
tarfile.TarFile("foo.tar").open().close()
tarfile.TarFile.open("foo.tar").close()
zipfile.ZipFile("foo.zip").close()
zipfile.ZipFile("foo.zip").open("foo.txt").close()
io.open("foo.txt").close()
io.open_code("foo.txt").close()
codecs.open("foo.txt").close()
bz2.open("foo.txt").close()
gzip.open("foo.txt").close()
dbm.open("foo.db").close()
dbm.gnu.open("foo.db").close()
dbm.ndbm.open("foo.db").close()
dbm.dumb.open("foo.db").close()
lzma.open("foo.xz").close()
lzma.LZMAFile("foo.xz").close()
shelve.open("foo.db").close()
tokenize.open("foo.py").close()
wave.open("foo.wav").close()
tarfile.TarFile.taropen("foo.tar").close()
fileinput.input("foo.txt").close()
fileinput.FileInput("foo.txt").close()
```

Directly imported aliases are recognized within a function.

```py
def aliased():
    from shelve import open as open_shelf

    # snapshot: open-file-without-context-manager
    x = open_shelf("foo.dbm")
    x.close()

    from tarfile import TarFile as TF

    # snapshot: open-file-without-context-manager
    f = TF("foo").open()
    f.close()
```

```snapshot
error[SIM115]: Use a context manager for opening files
   --> src/mdtest_snippet.py:263:9
    |
263 |     x = open_shelf("foo.dbm")
    |         ^^^^^^^^^^


error[SIM115]: Use a context manager for opening files
   --> src/mdtest_snippet.py:269:9
    |
269 |     f = TF("foo").open()
    |         ^^^^^^^^^^^^^^
```

The SQLite `dbm` backend follows the same context-manager and immediate-close distinction.

```py
import dbm.sqlite3

# OK
with dbm.sqlite3.open("foo.db") as f:
    print(f.keys())

# OK
dbm.sqlite3.open("foo.db").close()

# error: [open-file-without-context-manager] "Use a context manager for opening files"
f = dbm.sqlite3.open("foo.db")
f.close()
```

An `open` call inside a return expression is not reported, including when it is passed to another
call.

```py
# OK
def func(filepath, encoding):
    return open(filepath, mode="rt", encoding=encoding)


# OK
def func(filepath, encoding):
    return f(open(filepath, mode="rt", encoding=encoding))
```

The `unittest` context-entry helpers are recognized in class, instance, and asynchronous test
setup.

```py
from unittest import IsolatedAsyncioTestCase, TestCase


# OK
class ExampleClassTests(TestCase):
    @classmethod
    def setUpClass(cls):
        cls.enterClassContext(open("filename"))


# OK
async def foo():
    class ExampleAsyncTests(IsolatedAsyncioTestCase):
        async def test_something(self):
            await self.enterAsyncContext(open("filename"))


# OK
class ExampleTests(TestCase):
    def setUp(self):
        self.enterContext(open("filename"))
```
