# `suspicious-httpoxy-import` (`S412`)

```toml
preview = true
target-version = "py315"
lint.select = ["S412"]
```

## Runtime imports

Ruff reports these imports in Python source.

```py
# snapshot: suspicious-httpoxy-import
from twisted.web.twcgi import CGIScript
```

```snapshot
error[S412]: `httpoxy` is a set of vulnerabilities that affect application code running inCGI, or CGI-like environments. The use of CGI for web applications should be avoided
 --> src/mdtest_snippet.py:2:6
  |
2 | from twisted.web.twcgi import CGIScript
  |      ^^^^^^^^^^^^^^^^^
```

## Stub imports

The same imports are accepted in a stub file.

```pyi
from twisted.web.twcgi import CGIScript
```
