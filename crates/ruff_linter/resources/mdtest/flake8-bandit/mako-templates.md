# `mako-templates` (`S702`)

```toml
target-version = "py315"
lint.select = ["S702"]
```

## Mako templates

Instantiating a Mako template is reported because templates can render unescaped HTML and
JavaScript.

```py
from mako.template import Template
from mako import template
import mako


# snapshot: mako-templates
Template("hello")
```

```snapshot
error[S702]: Mako templates allow HTML and JavaScript rendering by default and are inherently open to XSS attacks
 --> src/mdtest_snippet.py:7:1
  |
7 | Template("hello")
  | ^^^^^^^^
```

Qualified and imported module references are recognized too.

```py
# snapshot: mako-templates
mako.template.Template("hern")
# snapshot: mako-templates
template.Template("hern")
```

```snapshot
error[S702]: Mako templates allow HTML and JavaScript rendering by default and are inherently open to XSS attacks
 --> src/mdtest_snippet.py:9:1
  |
9 | mako.template.Template("hern")
  | ^^^^^^^^^^^^^^^^^^^^^^


error[S702]: Mako templates allow HTML and JavaScript rendering by default and are inherently open to XSS attacks
  --> src/mdtest_snippet.py:11:1
   |
11 | template.Template("hern")
   | ^^^^^^^^^^^^^^^^^
```
