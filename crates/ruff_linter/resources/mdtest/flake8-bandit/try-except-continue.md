# `try-except-continue` (`S112`)

```toml
target-version = "py315"
lint.select = ["S112"]
```

## Ignored exceptions

A loop that catches a broad exception and immediately continues is reported. Bare handlers and
tuples containing `Exception` are checked; handlers limited to `ValueError` are accepted.

```py
for _ in []:
    try:
        pass
    # snapshot: try-except-continue
    except Exception:
        continue

    try:
        pass
    # snapshot: try-except-continue
    except:
        continue

    try:
        pass
    # snapshot: try-except-continue
    except (Exception,):
        continue

    try:
        pass
    # snapshot: try-except-continue
    except (Exception, ValueError):
        continue

    try:
        pass
    except ValueError:
        continue

    try:
        pass
    except (ValueError,):
        continue
```

```snapshot
error[S112]: `try`-`except`-`continue` detected, consider logging the exception
 --> src/mdtest_snippet.py:5:5
  |
5 | /     except Exception:
6 | |         continue
  | |________________^


error[S112]: `try`-`except`-`continue` detected, consider logging the exception
  --> src/mdtest_snippet.py:11:5
   |
11 | /     except:
12 | |         continue
   | |________________^


error[S112]: `try`-`except`-`continue` detected, consider logging the exception
  --> src/mdtest_snippet.py:17:5
   |
17 | /     except (Exception,):
18 | |         continue
   | |________________^


error[S112]: `try`-`except`-`continue` detected, consider logging the exception
  --> src/mdtest_snippet.py:23:5
   |
23 | /     except (Exception, ValueError):
24 | |         continue
   | |________________^
```
