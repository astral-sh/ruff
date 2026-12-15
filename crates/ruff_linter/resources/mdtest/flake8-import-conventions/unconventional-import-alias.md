# `unconventional-import-alias` (`ICN001`)

```toml
target-version = "py315"
lint.select = ["ICN001"]
```

## Default aliases

```toml
target-version = "py315"
lint.select = ["ICN001", "ICN002"]
```

### Missing aliases

The default conventions require aliases for common libraries. Imports not listed in the defaults
are accepted. Ruff can add an alias to a direct import, but leaves an unaliased submodule import
without a fix because introducing an alias changes the imported binding.

```py
def not_checked():
    import math


def unconventional():
    # snapshot: unconventional-import-alias
    import altair

    # error: [unconventional-import-alias] "`datetime` should be imported as `dt`"
    import datetime

    # snapshot: unconventional-import-alias
    import matplotlib.pyplot

    # error: [unconventional-import-alias] "`numpy` should be imported as `np`"
    import numpy

    # error: [unconventional-import-alias] "`pandas` should be imported as `pd`"
    import pandas

    # error: [unconventional-import-alias] "`seaborn` should be imported as `sns`"
    import seaborn

    # error: [unconventional-import-alias] "`tkinter` should be imported as `tk`"
    import tkinter

    # error: [unconventional-import-alias] "`networkx` should be imported as `nx`"
    import networkx
```

```snapshot
error[ICN001]: `altair` should be imported as `alt`
 --> src/mdtest_snippet.py:7:12
  |
7 |     import altair
  |            ^^^^^^
help: Alias `altair` to `alt`
  |
6 |     # snapshot: unconventional-import-alias
  -     import altair
7 +     import altair as alt
8 |
  |
note: This is an unsafe fix and may change runtime behavior


error[ICN001]: `matplotlib.pyplot` should be imported as `plt`
  --> src/mdtest_snippet.py:13:12
   |
13 |     import matplotlib.pyplot
   |            ^^^^^^^^^^^^^^^^^
help: Alias `matplotlib.pyplot` to `plt`
```

### Incorrect aliases

An explicit alias that differs from the convention is highlighted and can be replaced.

```py
def unconventional_aliases():
    # snapshot: unconventional-import-alias
    import altair as altr

    # error: [unconventional-import-alias] "`datetime` should be imported as `dt`"
    import datetime as date_time

    # snapshot: unconventional-import-alias
    import matplotlib.pyplot as plot

    # error: [unconventional-import-alias] "`numpy` should be imported as `np`"
    import numpy as nmp

    # error: [unconventional-import-alias] "`pandas` should be imported as `pd`"
    import pandas as pdas

    # error: [unconventional-import-alias] "`seaborn` should be imported as `sns`"
    import seaborn as sbrn

    # error: [unconventional-import-alias] "`tkinter` should be imported as `tk`"
    import tkinter as tkr

    # error: [unconventional-import-alias] "`networkx` should be imported as `nx`"
    import networkx as nxy
```

```snapshot
error[ICN001]: `altair` should be imported as `alt`
 --> src/mdtest_snippet.py:3:22
  |
3 |     import altair as altr
  |                      ^^^^
help: Alias `altair` to `alt`
  |
2 |     # snapshot: unconventional-import-alias
  -     import altair as altr
3 +     import altair as alt
4 |
  |
note: This is an unsafe fix and may change runtime behavior


error[ICN001]: `matplotlib.pyplot` should be imported as `plt`
 --> src/mdtest_snippet.py:9:33
  |
9 |     import matplotlib.pyplot as plot
  |                                 ^^^^
help: Alias `matplotlib.pyplot` to `plt`
   |
8  |     # snapshot: unconventional-import-alias
   -     import matplotlib.pyplot as plot
9  +     import matplotlib.pyplot as plt
10 |
   |
note: This is an unsafe fix and may change runtime behavior
```

### Conventional aliases

The conventional aliases are accepted.

```py
def conventional_aliases():
    import altair as alt
    import datetime as dt
    import matplotlib.pyplot as plt
    import numpy as np
    import pandas as pd
    import seaborn as sns
    import tkinter as tk
    import networkx as nx
```

### Stable and preview alias conventions

Stable accepts an unaliased Plotly import; preview requires its conventional alias.

```py
# error(preview): [unconventional-import-alias] "`plotly.graph_objects` should be imported as `go`"
import plotly.graph_objects
```

### Additional conventions in preview

```toml
target-version = "py315"
lint.select = ["ICN001", "ICN002"]
lint.preview = true
```

Preview adds import alias conventions for Plotly and statsmodels.

```py
# ICN001: plotly.graph_objects should be imported as go
# snapshot: unconventional-import-alias
import plotly.graph_objects  # should require alias
import plotly.graph_objects as go  # ok

# ICN001: statsmodels.api should be imported as sm
# error: [unconventional-import-alias] "`statsmodels.api` should be imported as `sm`"
import statsmodels.api  # should require alias
import statsmodels.api as sm  # ok
```

```snapshot
error[ICN001]: `plotly.graph_objects` should be imported as `go`
 --> src/mdtest_snippet.py:3:8
  |
3 | import plotly.graph_objects  # should require alias
  |        ^^^^^^^^^^^^^^^^^^^^
help: Alias `plotly.graph_objects` to `go`
```

## Extending the default aliases

```toml
target-version = "py315"
lint.select = ["ICN001"]
[lint.flake8-import-conventions.extend-aliases]
"dask.array" = "da"
"dask.dataframe" = "dd"
```

`extend-aliases` adds the Dask aliases while retaining the default conventions. An import without its
conventional alias is reported; unaliased submodule imports cannot be renamed automatically.

```py
import math  # not checked

# snapshot: unconventional-import-alias
import altair  # unconventional

# snapshot: unconventional-import-alias
import dask.array  # unconventional

# error: [unconventional-import-alias] "`dask.dataframe` should be imported as `dd`"
import dask.dataframe  # unconventional

# error: [unconventional-import-alias] "`matplotlib.pyplot` should be imported as `plt`"
import matplotlib.pyplot  # unconventional

# error: [unconventional-import-alias] "`numpy` should be imported as `np`"
import numpy  # unconventional

# error: [unconventional-import-alias] "`pandas` should be imported as `pd`"
import pandas  # unconventional

# error: [unconventional-import-alias] "`seaborn` should be imported as `sns`"
import seaborn  # unconventional

# error: [unconventional-import-alias] "`tensorflow` should be imported as `tf`"
import tensorflow  # unconventional

# error: [unconventional-import-alias] "`holoviews` should be imported as `hv`"
import holoviews  # unconventional

# error: [unconventional-import-alias] "`panel` should be imported as `pn`"
import panel  # unconventional

# error: [unconventional-import-alias] "`plotly.express` should be imported as `px`"
import plotly.express  # unconventional

# error: [unconventional-import-alias] "`matplotlib` should be imported as `mpl`"
import matplotlib  # unconventional

# error: [unconventional-import-alias] "`polars` should be imported as `pl`"
import polars  # unconventional

# error: [unconventional-import-alias] "`pyarrow` should be imported as `pa`"
import pyarrow  # unconventional
```

```snapshot
error[ICN001]: `altair` should be imported as `alt`
 --> src/mdtest_snippet.py:4:8
  |
4 | import altair  # unconventional
  |        ^^^^^^
help: Alias `altair` to `alt`


error[ICN001]: `dask.array` should be imported as `da`
 --> src/mdtest_snippet.py:7:8
  |
7 | import dask.array  # unconventional
  |        ^^^^^^^^^^
help: Alias `dask.array` to `da`
```

An incorrect explicit alias is reported too. Later imports with the desired aliases shadow those
names in this scope, so the earlier imports have no fix.

```py
# snapshot: unconventional-import-alias
import altair as altr  # unconventional

# error: [unconventional-import-alias] "`matplotlib.pyplot` should be imported as `plt`"
import matplotlib.pyplot as plot  # unconventional

# snapshot: unconventional-import-alias
import dask.array as darray  # unconventional

# error: [unconventional-import-alias] "`dask.dataframe` should be imported as `dd`"
import dask.dataframe as ddf  # unconventional

# error: [unconventional-import-alias] "`numpy` should be imported as `np`"
import numpy as nmp  # unconventional

# error: [unconventional-import-alias] "`pandas` should be imported as `pd`"
import pandas as pdas  # unconventional

# error: [unconventional-import-alias] "`seaborn` should be imported as `sns`"
import seaborn as sbrn  # unconventional

# error: [unconventional-import-alias] "`tensorflow` should be imported as `tf`"
import tensorflow as tfz  # unconventional

# error: [unconventional-import-alias] "`holoviews` should be imported as `hv`"
import holoviews as hsv  # unconventional

# error: [unconventional-import-alias] "`panel` should be imported as `pn`"
import panel as pns  # unconventional

# error: [unconventional-import-alias] "`plotly.express` should be imported as `px`"
import plotly.express as pltx  # unconventional

# error: [unconventional-import-alias] "`matplotlib` should be imported as `mpl`"
import matplotlib as ml  # unconventional

# error: [unconventional-import-alias] "`polars` should be imported as `pl`"
import polars as ps  # unconventional

# error: [unconventional-import-alias] "`pyarrow` should be imported as `pa`"
import pyarrow as arr  # unconventional
```

```snapshot
error[ICN001]: `altair` should be imported as `alt`
  --> src/mdtest_snippet.py:45:18
   |
45 | import altair as altr  # unconventional
   |                  ^^^^
help: Alias `altair` to `alt`


error[ICN001]: `dask.array` should be imported as `da`
  --> src/mdtest_snippet.py:51:22
   |
51 | import dask.array as darray  # unconventional
   |                      ^^^^^^
help: Alias `dask.array` to `da`
```

The configured aliases are accepted, as are imports not covered by a convention.

```py
import altair as alt  # conventional
import dask.array as da  # conventional
import dask.dataframe as dd  # conventional
import matplotlib.pyplot as plt  # conventional
import numpy as np  # conventional
import pandas as pd  # conventional
import seaborn as sns  # conventional
import tensorflow as tf  # conventional
import holoviews as hv  # conventional
import panel as pn  # conventional
import plotly.express as px  # conventional
import matplotlib as mpl  # conventional
import polars as pl  # conventional
import pyarrow as pa  # conventional

from tensorflow.keras import Model  # conventional
```

The `numpy.typing` submodule has its own `npt` convention.

```py
# snapshot: unconventional-import-alias
import numpy.typing  # unconventional

# snapshot: unconventional-import-alias
import numpy.typing as nt  # unconventional
import numpy.typing as npt  # conventional
```

```snapshot
error[ICN001]: `numpy.typing` should be imported as `npt`
   --> src/mdtest_snippet.py:102:8
    |
102 | import numpy.typing  # unconventional
    |        ^^^^^^^^^^^^
help: Alias `numpy.typing` to `npt`


error[ICN001]: `numpy.typing` should be imported as `npt`
   --> src/mdtest_snippet.py:105:24
    |
105 | import numpy.typing as nt  # unconventional
    |                        ^^
help: Alias `numpy.typing` to `npt`
```

## Replacing the default aliases

```toml
target-version = "py315"
lint.select = ["ICN001"]
[lint.flake8-import-conventions.aliases]
altair = "alt"
"matplotlib.pyplot" = "plt"
pandas = "pd"
seaborn = "sns"
```

Replacing `aliases` removes the other defaults. In particular, NumPy imports are no longer checked,
while the listed modules still require their configured aliases.

```py
import math  # not checked

# snapshot: unconventional-import-alias
import altair  # unconventional

# error: [unconventional-import-alias] "`matplotlib.pyplot` should be imported as `plt`"
import matplotlib.pyplot  # unconventional
import numpy  # not checked

# error: [unconventional-import-alias] "`pandas` should be imported as `pd`"
import pandas  # unconventional

# error: [unconventional-import-alias] "`seaborn` should be imported as `sns`"
import seaborn  # unconventional
```

```snapshot
error[ICN001]: `altair` should be imported as `alt`
 --> src/mdtest_snippet.py:4:8
  |
4 | import altair  # unconventional
  |        ^^^^^^
help: Alias `altair` to `alt`
```

```py
# snapshot: unconventional-import-alias
import altair as altr  # unconventional

# error: [unconventional-import-alias] "`matplotlib.pyplot` should be imported as `plt`"
import matplotlib.pyplot as plot  # unconventional
import numpy as nmp  # not checked

# error: [unconventional-import-alias] "`pandas` should be imported as `pd`"
import pandas as pdas  # unconventional

# error: [unconventional-import-alias] "`seaborn` should be imported as `sns`"
import seaborn as sbrn  # unconventional
```

```snapshot
error[ICN001]: `altair` should be imported as `alt`
  --> src/mdtest_snippet.py:16:18
   |
16 | import altair as altr  # unconventional
   |                  ^^^^
help: Alias `altair` to `alt`
```

Imports using the remaining conventional aliases are accepted.

```py
import altair as alt  # conventional
import matplotlib.pyplot as plt  # conventional
import numpy as np  # not checked
import pandas as pd  # conventional
import seaborn as sns  # conventional
```

## Overriding a default alias

```toml
target-version = "py315"
lint.select = ["ICN001"]
[lint.flake8-import-conventions.extend-aliases]
numpy = "nmp"
```

Extending an existing key overrides its default alias. NumPy now requires `nmp` instead of `np`;
other default conventions still apply.

```py
import math  # not checked

# error: [unconventional-import-alias] "`altair` should be imported as `alt`"
import altair  # unconventional

# error: [unconventional-import-alias] "`matplotlib.pyplot` should be imported as `plt`"
import matplotlib.pyplot  # unconventional

# snapshot: unconventional-import-alias
import numpy  # unconventional

# error: [unconventional-import-alias] "`pandas` should be imported as `pd`"
import pandas  # unconventional

# error: [unconventional-import-alias] "`seaborn` should be imported as `sns`"
import seaborn  # unconventional
```

```snapshot
error[ICN001]: `numpy` should be imported as `nmp`
  --> src/mdtest_snippet.py:10:8
   |
10 | import numpy  # unconventional
   |        ^^^^^
help: Alias `numpy` to `nmp`
```

```py
# error: [unconventional-import-alias] "`altair` should be imported as `alt`"
import altair as altr  # unconventional

# error: [unconventional-import-alias] "`matplotlib.pyplot` should be imported as `plt`"
import matplotlib.pyplot as plot  # unconventional

# snapshot: unconventional-import-alias
import numpy as np  # unconventional

# error: [unconventional-import-alias] "`pandas` should be imported as `pd`"
import pandas as pdas  # unconventional

# error: [unconventional-import-alias] "`seaborn` should be imported as `sns`"
import seaborn as sbrn  # unconventional
```

```snapshot
error[ICN001]: `numpy` should be imported as `nmp`
  --> src/mdtest_snippet.py:24:17
   |
24 | import numpy as np  # unconventional
   |                 ^^
help: Alias `numpy` to `nmp`
```

The replacement NumPy alias and the unchanged defaults are accepted.

```py
import altair as alt  # conventional
import matplotlib.pyplot as plt  # conventional
import numpy as nmp  # conventional
import pandas as pd  # conventional
import seaborn as sns  # conventional
```

## From imports and relative imports

```toml
target-version = "py315"
lint.select = ["ICN001"]
[lint.flake8-import-conventions.extend-aliases]
"xml.dom.minidom" = "md"
"xml.dom.minidom.parseString" = "pstr"
```

A convention can apply to a module imported directly or through a `from` import, and can also name an
imported function. The highlighted range follows the particular imported name or alias.

```py
# Test absolute imports
# Violation cases
# snapshot: unconventional-import-alias
import xml.dom.minidom

# snapshot: unconventional-import-alias
import xml.dom.minidom as wrong
```

```snapshot
error[ICN001]: `xml.dom.minidom` should be imported as `md`
 --> src/mdtest_snippet.py:4:8
  |
4 | import xml.dom.minidom
  |        ^^^^^^^^^^^^^^^
help: Alias `xml.dom.minidom` to `md`


error[ICN001]: `xml.dom.minidom` should be imported as `md`
 --> src/mdtest_snippet.py:7:27
  |
7 | import xml.dom.minidom as wrong
  |                           ^^^^^
help: Alias `xml.dom.minidom` to `md`
```

```py
# snapshot: unconventional-import-alias
from xml.dom import minidom as wrong

# snapshot: unconventional-import-alias
from xml.dom import minidom
```

```snapshot
error[ICN001]: `xml.dom.minidom` should be imported as `md`
 --> src/mdtest_snippet.py:9:32
  |
9 | from xml.dom import minidom as wrong
  |                                ^^^^^
help: Alias `xml.dom.minidom` to `md`


error[ICN001]: `xml.dom.minidom` should be imported as `md`
  --> src/mdtest_snippet.py:12:21
   |
12 | from xml.dom import minidom
   |                     ^^^^^^^
help: Alias `xml.dom.minidom` to `md`
```

```py
# Ensure ICN001 throws on function import.
# snapshot: unconventional-import-alias
from xml.dom.minidom import parseString as wrong

# snapshot: unconventional-import-alias
from xml.dom.minidom import parseString

# snapshot: unconventional-import-alias
from xml.dom.minidom import parse, parseString

# snapshot: unconventional-import-alias
from xml.dom.minidom import parse as ps, parseString as wrong
```

```snapshot
error[ICN001]: `xml.dom.minidom.parseString` should be imported as `pstr`
  --> src/mdtest_snippet.py:15:44
   |
15 | from xml.dom.minidom import parseString as wrong
   |                                            ^^^^^
help: Alias `xml.dom.minidom.parseString` to `pstr`


error[ICN001]: `xml.dom.minidom.parseString` should be imported as `pstr`
  --> src/mdtest_snippet.py:18:29
   |
18 | from xml.dom.minidom import parseString
   |                             ^^^^^^^^^^^
help: Alias `xml.dom.minidom.parseString` to `pstr`


error[ICN001]: `xml.dom.minidom.parseString` should be imported as `pstr`
  --> src/mdtest_snippet.py:21:36
   |
21 | from xml.dom.minidom import parse, parseString
   |                                    ^^^^^^^^^^^
help: Alias `xml.dom.minidom.parseString` to `pstr`


error[ICN001]: `xml.dom.minidom.parseString` should be imported as `pstr`
  --> src/mdtest_snippet.py:24:57
   |
24 | from xml.dom.minidom import parse as ps, parseString as wrong
   |                                                         ^^^^^
help: Alias `xml.dom.minidom.parseString` to `pstr`
```

Correct aliases are accepted. Absolute conventions do not match relative imports.

```py
# No ICN001 violations
import xml.dom.minidom as md
from xml.dom import minidom as md
from xml.dom.minidom import parseString as pstr
from xml.dom.minidom import parse, parseString as pstr
from xml.dom.minidom import parse as ps, parseString as pstr


# Test relative imports
# Ensure config "xml.dom.minidom" doesn't catch relative imports
from ..xml.dom import minidom as okay
```

## An alias identical to the imported name

```toml
target-version = "py315"
lint.select = ["ICN001"]
[lint.flake8-import-conventions.extend-aliases]
"django.conf.settings" = "settings"
```

When the conventional alias equals the imported name, omitting the alias or repeating it explicitly is
accepted. A different alias receives an unsafe rename fix.

```py
def no_alias():
    from django.conf import settings


def conventional_alias():
    from django.conf import settings as settings
```

```py
def unconventional_alias():
    # snapshot: unconventional-import-alias
    from django.conf import settings as s
```

```snapshot
error[ICN001]: `django.conf.settings` should be imported as `settings`
 --> src/mdtest_snippet.py:9:41
  |
9 |     from django.conf import settings as s
  |                                         ^
help: Alias `django.conf.settings` to `settings`
  |
8 |     # snapshot: unconventional-import-alias
  -     from django.conf import settings as s
9 +     from django.conf import settings as settings
  |
note: This is an unsafe fix and may change runtime behavior
```

## Renaming references and avoiding collisions

A local name in a referencing scope can make the proposed alias unavailable.

```py
# The expected alias is a local variable in the scope of a reference.
# snapshot: unconventional-import-alias
import datetime


def format_time(record):
    dt = datetime.datetime.fromtimestamp(record.created, tz=datetime.UTC)
    return dt.isoformat()
```

```snapshot
error[ICN001]: `datetime` should be imported as `dt`
 --> src/mdtest_snippet.py:3:8
  |
3 | import datetime
  |        ^^^^^^^^
help: Alias `datetime` to `dt`
```

A parameter or an enclosing local binding can also collide with the proposed alias.

```py
def parameter_collision():
    # snapshot: unconventional-import-alias
    import pandas

    def frame(pd):
        return pandas.DataFrame(pd)

    return frame
```

```snapshot
error[ICN001]: `pandas` should be imported as `pd`
  --> src/mdtest_snippet.py:11:12
   |
11 |     import pandas
   |            ^^^^^^
help: Alias `pandas` to `pd`
```

```py
def enclosing_scope_collision():
    # snapshot: unconventional-import-alias
    import numpy

    def outer():
        np = 1

        def inner():
            return numpy.array([np])

        return inner

    return outer
```

```snapshot
error[ICN001]: `numpy` should be imported as `np`
  --> src/mdtest_snippet.py:19:12
   |
19 |     import numpy
   |            ^^^^^
help: Alias `numpy` to `np`
```

When no collision exists, nested references are renamed along with the import.

```py
def alias_available():
    # snapshot: unconventional-import-alias
    import pandas

    def frame(data):
        return pandas.DataFrame(data)

    return frame
```

```snapshot
error[ICN001]: `pandas` should be imported as `pd`
  --> src/mdtest_snippet.py:32:12
   |
32 |     import pandas
   |            ^^^^^^
help: Alias `pandas` to `pd`
   |
31 |     # snapshot: unconventional-import-alias
   -     import pandas
32 +     import pandas as pd
33 |
34 |     def frame(data):
   -         return pandas.DataFrame(data)
35 +         return pd.DataFrame(data)
36 |
   |
note: This is an unsafe fix and may change runtime behavior
```

## Global declarations

Renaming an import also renames a `global` declaration for the same binding.

```py
def rename_global():
    try:
        global pandas
        import pandas  # snapshot: unconventional-import-alias
    except ImportError:
        return False
```

```snapshot
error[ICN001]: `pandas` should be imported as `pd`
 --> src/mdtest_snippet.py:4:16
  |
4 |         import pandas  # snapshot: unconventional-import-alias
  |                ^^^^^^
help: Alias `pandas` to `pd`
  |
2 |     try:
  -         global pandas
  -         import pandas  # snapshot: unconventional-import-alias
3 +         global pd
4 +         import pandas as pd  # snapshot: unconventional-import-alias
5 |     except ImportError:
  |
note: This is an unsafe fix and may change runtime behavior
```
