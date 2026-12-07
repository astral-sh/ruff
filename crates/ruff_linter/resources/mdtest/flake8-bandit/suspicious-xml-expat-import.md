# `suspicious-xml-expat-import` (`S407`)

```toml
preview = true
target-version = "py315"
lint.select = ["S407"]
```

## Runtime imports

Ruff reports these imports in Python source.

```py
# snapshot: suspicious-xml-expat-import
from xml.dom import expatbuilder
```

```snapshot
error[S407]: `xml.dom.expatbuilder` is vulnerable to XML attacks
 --> src/mdtest_snippet.py:2:6
  |
2 | from xml.dom import expatbuilder
  |      ^^^^^^^
```

```py
# snapshot: suspicious-xml-expat-import
import xml.dom.expatbuilder
```

```snapshot
error[S407]: `xml.dom.expatbuilder` is vulnerable to XML attacks
 --> src/mdtest_snippet.py:4:8
  |
4 | import xml.dom.expatbuilder
  |        ^^^^^^^^^^^^^^^^^^^^
```

## Stub imports

The same imports are accepted in a stub file.

```pyi
from xml.dom import expatbuilder
import xml.dom.expatbuilder
```
