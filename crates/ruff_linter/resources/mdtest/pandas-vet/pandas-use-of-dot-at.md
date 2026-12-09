# `pandas-use-of-dot-at` (`PD008`)

```toml
target-version = "py315"
lint.select = ["PD"]
```

## DataFrame indexing

Use `.loc` instead of the scalar `.at` indexer when accessing a DataFrame.

```py
import pandas as pd

x = pd.DataFrame()
index = x.loc[:, ["B", "A"]]
```

```py
# snapshot: pandas-use-of-dot-at
index = x.at[:, ["B", "A"]]
```

```snapshot
error[PD008]: Use `.loc` instead of `.at`. If speed is important, use NumPy.
 --> src/mdtest_snippet.py:6:9
  |
6 | index = x.at[:, ["B", "A"]]
  |         ^^^^^^^^^^^^^^^^^^^
```

## An unrelated attribute

A `zipfile.Path.at` attribute is not a Pandas indexer.

```py
import io
import zipfile


class MockBinaryFile(io.BytesIO):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)

    def close(self):
        pass  # Don't allow closing the file, it would clear the buffer


zip_buffer = MockBinaryFile()

with zipfile.ZipFile(zip_buffer, "w") as zf:
    zf.writestr("dir/file.txt", "This is a test")

# Reset the BytesIO object's cursor to the start.
zip_buffer.seek(0)

with zipfile.ZipFile(zip_buffer, "r") as zf:
    zpath = zipfile.Path(zf, "/")

dir_name, file_name = zpath.at.split("/")
```
