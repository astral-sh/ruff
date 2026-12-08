# `suspicious-xml-pulldom-import` (`S409`)

```toml
preview = true
target-version = "py315"
lint.select = ["S409"]
```

## Runtime imports

Ruff reports these imports in Python source.

```py
# snapshot: suspicious-xml-pulldom-import
from xml.dom.pulldom import parseString
```

```snapshot
error[S409]: `xml.dom.pulldom` is vulnerable to XML attacks
 --> src/mdtest_snippet.py:2:6
  |
2 | from xml.dom.pulldom import parseString
  |      ^^^^^^^^^^^^^^^
```

```py
# snapshot: suspicious-xml-pulldom-import
import xml.dom.pulldom
```

```snapshot
error[S409]: `xml.dom.pulldom` is vulnerable to XML attacks
 --> src/mdtest_snippet.py:4:8
  |
4 | import xml.dom.pulldom
  |        ^^^^^^^^^^^^^^^
```

## Stub imports

The same imports are accepted in a stub file.

```pyi
from xml.dom.pulldom import parseString
import xml.dom.pulldom
```
