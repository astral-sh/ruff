# `uncapitalized-environment-variables` (`SIM112`)

```toml
target-version = "py315"
lint.select = ["SIM112"]
```

## Environment variable names

Environment variable names are conventionally uppercase. Subscript access offers an unsafe
capitalization fix; `os.environ.get` and `os.getenv` report the name without a fix.

<!-- fmt:off -->

```py
import os

# snapshot: uncapitalized-environment-variables
os.environ['foo']

# snapshot: uncapitalized-environment-variables
os.environ.get('foo')

os.environ.get('foo', 'bar')  # error: [uncapitalized-environment-variables] "FOO"

# snapshot: uncapitalized-environment-variables
os.getenv('foo')
```

<!-- fmt:on -->

```snapshot
error[SIM112]: Use capitalized environment variable `FOO` instead of `foo`
 --> src/mdtest_snippet.py:4:12
  |
4 | os.environ['foo']
  |            ^^^^^
help: Replace `foo` with `FOO`
  |
3 | # snapshot: uncapitalized-environment-variables
  - os.environ['foo']
4 + os.environ['FOO']
5 |
  |
note: This is an unsafe fix and may change runtime behavior


error[SIM112]: Use capitalized environment variable `FOO` instead of `foo`
 --> src/mdtest_snippet.py:7:16
  |
7 | os.environ.get('foo')
  |                ^^^^^
help: Replace `foo` with `FOO`


error[SIM112]: Use capitalized environment variable `FOO` instead of `foo`
  --> src/mdtest_snippet.py:12:11
   |
12 | os.getenv('foo')
   |           ^^^^^
help: Replace `foo` with `FOO`
```

The same distinction applies in assignments and assignment expressions.

<!-- fmt:off -->

```py
env = os.environ.get('foo')  # error: [uncapitalized-environment-variables] "FOO"

# snapshot: uncapitalized-environment-variables
env = os.environ['foo']

if env := os.environ.get('foo'):  # error: [uncapitalized-environment-variables] "FOO"
    pass

# snapshot: uncapitalized-environment-variables
if env := os.environ['foo']:
    pass
```

<!-- fmt:on -->

```snapshot
error[SIM112]: Use capitalized environment variable `FOO` instead of `foo`
  --> src/mdtest_snippet.py:16:18
   |
16 | env = os.environ['foo']
   |                  ^^^^^
help: Replace `foo` with `FOO`
   |
15 | # snapshot: uncapitalized-environment-variables
   - env = os.environ['foo']
16 + env = os.environ['FOO']
17 |
   |
note: This is an unsafe fix and may change runtime behavior


error[SIM112]: Use capitalized environment variable `FOO` instead of `foo`
  --> src/mdtest_snippet.py:22:22
   |
22 | if env := os.environ['foo']:
   |                      ^^^^^
help: Replace `foo` with `FOO`
   |
21 | # snapshot: uncapitalized-environment-variables
   - if env := os.environ['foo']:
22 + if env := os.environ['FOO']:
23 |     pass
   |
note: This is an unsafe fix and may change runtime behavior
```

Uppercase names are accepted. The conventional lowercase `https_proxy` and `no_proxy` names are
also accepted; indexing `os.environ.get` does not match an environment-variable lookup.

```py
os.environ["FOO"]

os.environ.get("FOO")

os.environ.get("FOO", "bar")

os.getenv("FOO")

env = os.getenv("FOO")

if env := os.getenv("FOO"):
    pass

env = os.environ["FOO"]

if env := os.environ["FOO"]:
    pass

os.environ["https_proxy"]
os.environ.get["http_proxy"]
os.getenv("no_proxy")
```
