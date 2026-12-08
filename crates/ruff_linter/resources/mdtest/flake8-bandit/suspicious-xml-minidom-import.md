# `suspicious-xml-minidom-import` (`S408`)

```toml
preview = true
target-version = "py315"
lint.select = ["S408"]
```

## Runtime imports

Ruff reports these imports in Python source.

```py
# snapshot: suspicious-xml-minidom-import
from xml.dom.minidom import parseString
```

```snapshot
error[S408]: `xml.dom.minidom` is vulnerable to XML attacks
 --> src/mdtest_snippet.py:2:6
  |
2 | from xml.dom.minidom import parseString
  |      ^^^^^^^^^^^^^^^
```

```py
# snapshot: suspicious-xml-minidom-import
import xml.dom.minidom
```

```snapshot
error[S408]: `xml.dom.minidom` is vulnerable to XML attacks
 --> src/mdtest_snippet.py:4:8
  |
4 | import xml.dom.minidom
  |        ^^^^^^^^^^^^^^^
```

## Stub imports

The same imports are accepted in a stub file.

```pyi
from xml.dom.minidom import parseString
import xml.dom.minidom
```

## Type-checking imports

Imports guarded by `TYPE_CHECKING` do not run at runtime.

```py
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from xml.dom.minidom import Element
```
