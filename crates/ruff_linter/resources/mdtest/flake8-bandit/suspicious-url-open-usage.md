# `suspicious-url-open-usage` (`S310`)

```toml
target-version = "py315"
lint.select = ["S310"]
```

## URL calls and references

A URL opening call with expansions is reported even when the explicit URL has an HTTP scheme.

```py
import urllib.request

urllib.request.urlopen(url="http://www.google.com")
urllib.request.urlopen(url=f"http://www.google.com")
urllib.request.urlopen(url="http://" + "www" + ".google.com")
# snapshot: suspicious-url-open-usage
urllib.request.urlopen(url="http://www.google.com", **kwargs)
```

```snapshot
error[S310]: Audit URL open for permitted schemes. Allowing use of `file:` or custom schemes is often unexpected.
 --> src/mdtest_snippet.py:7:1
  |
7 | urllib.request.urlopen(url="http://www.google.com", **kwargs)
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Known HTTP URLs are accepted; other schemes and unresolved URLs are reported.

```py
# error: 1 [suspicious-url-open-usage]
urllib.request.urlopen(url=f"http://www.google.com", **kwargs)
urllib.request.urlopen("http://www.google.com")
urllib.request.urlopen(f"http://www.google.com")
# error: 1 [suspicious-url-open-usage]
urllib.request.urlopen("file:///foo/bar/baz")
# snapshot: suspicious-url-open-usage
urllib.request.urlopen(url)
```

```snapshot
error[S310]: Audit URL open for permitted schemes. Allowing use of `file:` or custom schemes is often unexpected.
  --> src/mdtest_snippet.py:15:1
   |
15 | urllib.request.urlopen(url)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

The same checks apply to `Request`.

```py
urllib.request.Request(url="http://www.google.com")
urllib.request.Request(url=f"http://www.google.com")
urllib.request.Request(url="http://" + "www" + ".google.com")
# snapshot: suspicious-url-open-usage
urllib.request.Request(url="http://www.google.com", **kwargs)
```

```snapshot
error[S310]: Audit URL open for permitted schemes. Allowing use of `file:` or custom schemes is often unexpected.
  --> src/mdtest_snippet.py:20:1
   |
20 | urllib.request.Request(url="http://www.google.com", **kwargs)
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
# error: 1 [suspicious-url-open-usage]
urllib.request.Request(url=f"http://www.google.com", **kwargs)
urllib.request.Request("http://www.google.com")
urllib.request.Request(f"http://www.google.com")
# error: 1 [suspicious-url-open-usage]
urllib.request.Request("file:///foo/bar/baz")
# error: 1 [suspicious-url-open-usage]
urllib.request.Request(url)
```

Constructing `URLopener` is reported, even when a later `.open()` call receives an HTTP URL.

```py
# snapshot: suspicious-url-open-usage
urllib.request.URLopener().open(fullurl="http://www.google.com")
```

```snapshot
error[S310]: Audit URL open for permitted schemes. Allowing use of `file:` or custom schemes is often unexpected.
  --> src/mdtest_snippet.py:30:1
   |
30 | urllib.request.URLopener().open(fullurl="http://www.google.com")
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^
```

```py
# error: 1 [suspicious-url-open-usage]
urllib.request.URLopener().open(fullurl=f"http://www.google.com")
# error: 1 [suspicious-url-open-usage]
urllib.request.URLopener().open(fullurl="http://" + "www" + ".google.com")
# error: 1 [suspicious-url-open-usage]
urllib.request.URLopener().open(fullurl="http://www.google.com", **kwargs)
# error: 1 [suspicious-url-open-usage]
urllib.request.URLopener().open(fullurl=f"http://www.google.com", **kwargs)
# error: 1 [suspicious-url-open-usage]
urllib.request.URLopener().open("http://www.google.com")
# error: 1 [suspicious-url-open-usage]
urllib.request.URLopener().open(f"http://www.google.com")
# error: 1 [suspicious-url-open-usage]
urllib.request.URLopener().open("http://" + "www" + ".google.com")
# error: 1 [suspicious-url-open-usage]
urllib.request.URLopener().open("file:///foo/bar/baz")
# error: 1 [suspicious-url-open-usage]
urllib.request.URLopener().open(url)
```

Nested request construction can report both the outer opening call and the inner request.

```py
urllib.request.urlopen(url=urllib.request.Request("http://www.google.com"))
urllib.request.urlopen(url=urllib.request.Request(f"http://www.google.com"))
urllib.request.urlopen(url=urllib.request.Request("http://" + "www" + ".google.com"))
# error: 1 [suspicious-url-open-usage]
urllib.request.urlopen(url=urllib.request.Request("http://www.google.com"), **kwargs)
# error: 1 [suspicious-url-open-usage]
urllib.request.urlopen(url=urllib.request.Request(f"http://www.google.com"), **kwargs)
urllib.request.urlopen(urllib.request.Request("http://www.google.com"))
urllib.request.urlopen(urllib.request.Request(f"http://www.google.com"))
# snapshot: suspicious-url-open-usage
# snapshot: suspicious-url-open-usage
urllib.request.urlopen(urllib.request.Request("file:///foo/bar/baz"))
```

```snapshot
error[S310]: Audit URL open for permitted schemes. Allowing use of `file:` or custom schemes is often unexpected.
  --> src/mdtest_snippet.py:60:1
   |
60 | urllib.request.urlopen(urllib.request.Request("file:///foo/bar/baz"))
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^


error[S310]: Audit URL open for permitted schemes. Allowing use of `file:` or custom schemes is often unexpected.
  --> src/mdtest_snippet.py:60:24
   |
60 | urllib.request.urlopen(urllib.request.Request("file:///foo/bar/baz"))
   |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

Preview also reports references to URL-opening functions.

```py
# error: 1 [suspicious-url-open-usage]
# error: 24 [suspicious-url-open-usage]
urllib.request.urlopen(urllib.request.Request(url))


# https://github.com/astral-sh/ruff/issues/15522
# snapshot(preview): suspicious-url-open-usage
map(urllib.request.urlopen, [])
# error(preview): 7 [suspicious-url-open-usage]
foo = urllib.request.urlopen
```

```snapshot
error[S310]: Audit URL open for permitted schemes. Allowing use of `file:` or custom schemes is often unexpected.
  --> src/mdtest_snippet.py:68:5
   |
68 | map(urllib.request.urlopen, [])
   |     ^^^^^^^^^^^^^^^^^^^^^^
```

Resolved HTTP strings, including f-strings and concatenations, are accepted.

```py
# https://github.com/astral-sh/ruff/issues/21462
path = "https://example.com/data.csv"
urllib.request.urlretrieve(path, "data.csv")
url = "https://example.com/api"
urllib.request.Request(url)

fstring_url = f"https://example.com/data.csv"
urllib.request.urlopen(fstring_url)
urllib.request.Request(fstring_url)

concatenated_url = "https://" + "example.com/data.csv"
urllib.request.urlopen(concatenated_url)
urllib.request.Request(concatenated_url)

nested_concatenated = "http://" + "example.com" + "/data.csv"
urllib.request.urlopen(nested_concatenated)
urllib.request.Request(nested_concatenated)
```

## URL argument precedence and unpacking

When a call supplies the URL both positionally and by keyword, the rule checks the `url` keyword.

```py
import urllib.request

urllib.request.urlopen("file:///data", url="https://example.com")  # ok
# error: [suspicious-url-open-usage]
urllib.request.urlopen("https://example.com", url="file:///data")
```

A starred argument after an explicit HTTPS URL still triggers the rule.

```py
# error: [suspicious-url-open-usage]
urllib.request.Request(url="https://example.com", *args)
# error: [suspicious-url-open-usage]
urllib.request.urlopen("https://example.com", *args, timeout=2)
```
