# `suspicious-xml-sax-import` (`S406`)

```toml
preview = true
target-version = "py315"
lint.select = ["S406"]
```

## Runtime imports

Ruff reports these imports in Python source.

```py
# snapshot: suspicious-xml-sax-import
from xml import sax
```

```snapshot
error[S406]: `xml.sax` methods are vulnerable to XML attacks
 --> src/mdtest_snippet.py:2:6
  |
2 | from xml import sax
  |      ^^^
```

```py
# snapshot: suspicious-xml-sax-import
import xml.sax as xmls
```

```snapshot
error[S406]: `xml.sax` methods are vulnerable to XML attacks
 --> src/mdtest_snippet.py:4:8
  |
4 | import xml.sax as xmls
  |        ^^^^^^^^^^^^^^^
```

```py
# error: 8 [suspicious-xml-sax-import] "`xml.sax` methods are vulnerable to XML attacks"
import xml.sax
```

## Stub imports

The same imports are accepted in a stub file.

```pyi
from xml import sax
import xml.sax as xmls
import xml.sax
```
