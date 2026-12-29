# `suspicious-xml-etree-import` (`S405`)

```toml
preview = true
target-version = "py315"
lint.select = ["S405"]
```

## Runtime imports

Ruff reports these imports in Python source.

```py
# snapshot: suspicious-xml-etree-import
import xml.etree.cElementTree
```

```snapshot
error[S405]: `xml.etree` methods are vulnerable to XML attacks
 --> src/mdtest_snippet.py:2:8
  |
2 | import xml.etree.cElementTree
  |        ^^^^^^^^^^^^^^^^^^^^^^
```

```py
# snapshot: suspicious-xml-etree-import
from xml.etree import cElementTree
```

```snapshot
error[S405]: `xml.etree` methods are vulnerable to XML attacks
 --> src/mdtest_snippet.py:4:6
  |
4 | from xml.etree import cElementTree
  |      ^^^^^^^^^
```

```py
# error: 8 [suspicious-xml-etree-import] "`xml.etree` methods are vulnerable to XML attacks"
import xml.etree.ElementTree

# error: 6 [suspicious-xml-etree-import] "`xml.etree` methods are vulnerable to XML attacks"
from xml.etree import ElementTree
```

## Stub imports

The same imports are accepted in a stub file.

```pyi
import xml.etree.cElementTree
from xml.etree import cElementTree
import xml.etree.ElementTree
from xml.etree import ElementTree
```
