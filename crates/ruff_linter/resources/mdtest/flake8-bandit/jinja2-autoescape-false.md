# `jinja2-autoescape-false` (`S701`)

```toml
target-version = "py315"
lint.select = ["S701"]
```

## Jinja autoescaping

A Jinja environment with `autoescape=True` is accepted.

```py
import jinja2
from jinja2 import Environment, select_autoescape

templateLoader = jinja2.FileSystemLoader(searchpath="/")
something = ""

Environment(loader=templateLoader, load=templateLoader, autoescape=True)
templateEnv = jinja2.Environment(autoescape=True, loader=templateLoader)
```

An explicit false or unknown autoescape value is reported. Omitting the argument is reported
separately because autoescaping defaults to false.

```py
# snapshot: jinja2-autoescape-false
Environment(loader=templateLoader, load=templateLoader, autoescape=something)
# snapshot: jinja2-autoescape-false
templateEnv = jinja2.Environment(autoescape=False, loader=templateLoader)
```

```snapshot
error[S701]: Using jinja2 templates with `autoescape=False` is dangerous and can lead to XSS. Ensure `autoescape=True` or use the `select_autoescape` function.
  --> src/mdtest_snippet.py:10:57
   |
10 | Environment(loader=templateLoader, load=templateLoader, autoescape=something)
   |                                                         ^^^^^^^^^^^^^^^^^^^^


error[S701]: Using jinja2 templates with `autoescape=False` is dangerous and can lead to XSS. Ensure `autoescape=True` or use the `select_autoescape` function.
  --> src/mdtest_snippet.py:12:34
   |
12 | templateEnv = jinja2.Environment(autoescape=False, loader=templateLoader)
   |                                  ^^^^^^^^^^^^^^^^
```

<!-- fmt:off -->

```py
Environment(loader=templateLoader,
            load=templateLoader,
            # snapshot: jinja2-autoescape-false
            autoescape=False)

# snapshot: jinja2-autoescape-false
Environment(loader=templateLoader,
            load=templateLoader)
```

<!-- fmt:on -->

```snapshot
error[S701]: Using jinja2 templates with `autoescape=False` is dangerous and can lead to XSS. Ensure `autoescape=True` or use the `select_autoescape` function.
  --> src/mdtest_snippet.py:16:13
   |
16 |             autoescape=False)
   |             ^^^^^^^^^^^^^^^^


error[S701]: By default, jinja2 sets `autoescape` to `False`. Consider using `autoescape=True` or the `select_autoescape` function to mitigate XSS vulnerabilities.
  --> src/mdtest_snippet.py:19:1
   |
19 | Environment(loader=templateLoader,
   | ^^^^^^^^^^^
```

Jinja’s `select_autoescape` helper is accepted, including qualified access and an explicit extension
list.

```py
Environment(loader=templateLoader, autoescape=select_autoescape())

Environment(loader=templateLoader, autoescape=select_autoescape(["html", "htm", "xml"]))

Environment(
    loader=templateLoader, autoescape=jinja2.select_autoescape(["html", "htm", "xml"])
)
```

A different helper whose return value is unknown is reported.

```py
def fake_func():
    return "foobar"


# snapshot: jinja2-autoescape-false
Environment(loader=templateLoader, autoescape=fake_func())
```

```snapshot
error[S701]: Using jinja2 templates with `autoescape=False` is dangerous and can lead to XSS. Ensure `autoescape=True` or use the `select_autoescape` function.
  --> src/mdtest_snippet.py:33:36
   |
33 | Environment(loader=templateLoader, autoescape=fake_func())
   |                                    ^^^^^^^^^^^^^^^^^^^^^^
```
