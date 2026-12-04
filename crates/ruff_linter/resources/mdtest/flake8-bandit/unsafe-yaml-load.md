# `unsafe-yaml-load` (`S506`)

```toml
target-version = "py315"
lint.select = ["S506"]
```

## Loader selection

Calling `yaml.load` without a loader is reported. Explicit safe loaders are accepted.

```py
import json
import yaml
from yaml import CSafeLoader
from yaml import SafeLoader
from yaml.loader import SafeLoader as NewSafeLoader


def test_yaml_load():
    ystr = yaml.dump({"a": 1, "b": 2, "c": 3})
    # snapshot: unsafe-yaml-load
    y = yaml.load(ystr)
    yaml.dump(y)
    try:
        y = yaml.load(ystr, Loader=yaml.CSafeLoader)
    except AttributeError:
        # CSafeLoader only exists if you build yaml with LibYAML
        y = yaml.load(ystr, Loader=yaml.SafeLoader)
```

```snapshot
error[S506]: Probable use of unsafe `yaml.load`. Allows instantiation of arbitrary objects. Consider `yaml.safe_load`.
  --> src/mdtest_snippet.py:11:9
   |
11 |     y = yaml.load(ystr)
   |         ^^^^^^^^^
```

A JSON loader is accepted. An unsafe YAML loader is highlighted separately from the call.

```py
def test_json_load():
    j = json.load("{}")


# snapshot: unsafe-yaml-load
yaml.load("{}", Loader=yaml.Loader)
```

```snapshot
error[S506]: Probable use of unsafe loader `Loader` with `yaml.load`. Allows instantiation of arbitrary objects. Consider `yaml.safe_load`.
  --> src/mdtest_snippet.py:23:24
   |
23 | yaml.load("{}", Loader=yaml.Loader)
   |                        ^^^^^^^^^^^
```

The safe loader variants are accepted as positional or keyword arguments.

```py
yaml.load("{}", SafeLoader)
yaml.load("{}", yaml.SafeLoader)
yaml.load("{}", CSafeLoader)
yaml.load("{}", yaml.CSafeLoader)
yaml.load("{}", yaml.cyaml.CSafeLoader)
yaml.load("{}", NewSafeLoader)
yaml.load("{}", Loader=SafeLoader)
yaml.load("{}", Loader=yaml.SafeLoader)
yaml.load("{}", Loader=CSafeLoader)
yaml.load("{}", Loader=yaml.CSafeLoader)
yaml.load("{}", Loader=yaml.cyaml.CSafeLoader)
yaml.load("{}", Loader=NewSafeLoader)
```

Stable mode reports base loaders; preview mode accepts them.

```py
# snapshot(stable): unsafe-yaml-load
yaml.load("{}", Loader=yaml.BaseLoader)
```

```snapshot
error[S506]: Probable use of unsafe loader `BaseLoader` with `yaml.load`. Allows instantiation of arbitrary objects. Consider `yaml.safe_load`.
  --> src/mdtest_snippet.py:37:24
   |
37 | yaml.load("{}", Loader=yaml.BaseLoader)
   |                        ^^^^^^^^^^^^^^^
```

The same preview behavior applies to positional loaders and imported aliases.

```py
# error(stable): 24 [unsafe-yaml-load] "Probable use of unsafe loader `CBaseLoader` with `yaml.load`. Allows instantiation of arbitrary objects. Consider `yaml.safe_load`."
yaml.load("{}", Loader=yaml.CBaseLoader)
# error(stable): 17 [unsafe-yaml-load] "Probable use of unsafe loader `BaseLoader` with `yaml.load`. Allows instantiation of arbitrary objects. Consider `yaml.safe_load`."
yaml.load("{}", yaml.BaseLoader)
# error(stable): 17 [unsafe-yaml-load] "Probable use of unsafe loader `CBaseLoader` with `yaml.load`. Allows instantiation of arbitrary objects. Consider `yaml.safe_load`."
yaml.load("{}", yaml.CBaseLoader)
from yaml import BaseLoader

# error(stable): 24 [unsafe-yaml-load] "Probable use of unsafe loader `BaseLoader` with `yaml.load`. Allows instantiation of arbitrary objects. Consider `yaml.safe_load`."
yaml.load("{}", Loader=BaseLoader)
from yaml.loader import BaseLoader as BL

# snapshot(stable): unsafe-yaml-load
yaml.load("{}", Loader=BL)
```

```snapshot
error[S506]: Probable use of unsafe loader `BL` with `yaml.load`. Allows instantiation of arbitrary objects. Consider `yaml.safe_load`.
  --> src/mdtest_snippet.py:51:24
   |
51 | yaml.load("{}", Loader=BL)
   |                        ^^
```

```py
from yaml.cyaml import CBaseLoader

# error(stable): 24 [unsafe-yaml-load] "Probable use of unsafe loader `CBaseLoader` with `yaml.load`. Allows instantiation of arbitrary objects. Consider `yaml.safe_load`."
yaml.load("{}", Loader=CBaseLoader)
```
