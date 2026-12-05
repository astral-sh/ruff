# `six-py3` (`YTT202`)

On Python 4, `six.PY3` is false even though the interpreter is newer than Python 2.

```toml
target-version = "py315"
lint.select = ["YTT202"]
```

```py
import six
from six import PY3

if six.PY3:  # snapshot: six-py3
    print("3")
```

```snapshot
error[YTT202]: `six.PY3` referenced (python4), use `not six.PY2`
 --> src/mdtest_snippet.py:4:4
  |
4 | if six.PY3:  # snapshot: six-py3
  |    ^^^^^^^
```

The imported `PY3` alias is reported as well.

```py
if PY3:  # snapshot: six-py3
    print("3")
```

```snapshot
error[YTT202]: `six.PY3` referenced (python4), use `not six.PY2`
 --> src/mdtest_snippet.py:6:4
  |
6 | if PY3:  # snapshot: six-py3
  |    ^^^
```
