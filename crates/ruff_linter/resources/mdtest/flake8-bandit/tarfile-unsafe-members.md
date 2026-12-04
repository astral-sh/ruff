# `tarfile-unsafe-members` (`S202`)

```toml
target-version = "py315"
lint.select = ["S202"]
```

## Archive extraction

An archive extraction without a safe filter is reported.

```py
import sys
import tarfile
import tempfile


def unsafe_archive_handler(filename):
    tar = tarfile.open(filename)
    # snapshot: tarfile-unsafe-members
    tar.extractall(path=tempfile.mkdtemp())
    tar.close()
```

```snapshot
error[S202]: Uses of `tarfile.extractall()`
 --> src/mdtest_snippet.py:9:5
  |
9 |     tar.extractall(path=tempfile.mkdtemp())
  |     ^^^^^^^^^^^^^^
```

Supplying a members iterator alone does not establish a safe extraction filter.

```py
def managed_members_archive_handler(filename):
    tar = tarfile.open(filename)
    # error: [tarfile-unsafe-members] "Uses of `tarfile.extractall()`"
    tar.extractall(path=tempfile.mkdtemp(), members=members_filter(tar))
    tar.close()


def list_members_archive_handler(filename):
    tar = tarfile.open(filename)
    # error: [tarfile-unsafe-members] "Uses of `tarfile.extractall()`"
    tar.extractall(path=tempfile.mkdtemp(), members=[])
    tar.close()
```

The qualified `tarfile.extractall` form is checked too. The `data` and `tar` filters are accepted,
but `fully_trusted` is reported.

```py
def provided_members_archive_handler(filename):
    tar = tarfile.open(filename)
    # snapshot: tarfile-unsafe-members
    tarfile.extractall(path=tempfile.mkdtemp(), members=tar)
    tar.close()


def filter_data(filename):
    tar = tarfile.open(filename)
    tarfile.extractall(path=tempfile.mkdtemp(), filter="data")
    tar.close()


def filter_fully_trusted(filename):
    tar = tarfile.open(filename)
    # snapshot: tarfile-unsafe-members
    tarfile.extractall(path=tempfile.mkdtemp(), filter="fully_trusted")
    tar.close()


def filter_tar(filename):
    tar = tarfile.open(filename)
    tarfile.extractall(path=tempfile.mkdtemp(), filter="tar")
    tar.close()
```

```snapshot
error[S202]: Uses of `tarfile.extractall()`
  --> src/mdtest_snippet.py:26:5
   |
26 |     tarfile.extractall(path=tempfile.mkdtemp(), members=tar)
   |     ^^^^^^^^^^^^^^^^^^


error[S202]: Uses of `tarfile.extractall()`
  --> src/mdtest_snippet.py:39:5
   |
39 |     tarfile.extractall(path=tempfile.mkdtemp(), filter="fully_trusted")
   |     ^^^^^^^^^^^^^^^^^^
```

A member-filtering helper and its callers do not change the extraction call’s filter argument.

```py
def members_filter(tarfile):
    result = []
    for member in tarfile.getmembers():
        if "../" in member.name:
            print("Member name container directory traversal sequence")
            continue
        elif (member.issym() or member.islnk()) and ("../" in member.linkname):
            print("Symlink to external resource")
            continue
        result.append(member)
    return result


if __name__ == "__main__":
    if len(sys.argv) > 1:
        filename = sys.argv[1]
        unsafe_archive_handler(filename)
        managed_members_archive_handler(filename)
```
