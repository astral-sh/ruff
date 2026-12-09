## What it does

Checks for [`python-platform`] values that aren't `all` or one of the [`sys.platform`] values listed
in the Python documentation.

## Why is this bad?

ty evaluates `sys.platform` checks against the configured platform. A misspelled platform, such as
`windows` instead of `win32` or `Linux` instead of `linux`, makes ty check the wrong branches of
your code without any other indication that something is wrong.

An unknown platform isn't necessarily wrong. For example, `sys.platform` is `sunos5` on some Unix
systems. If you intentionally target such a platform, disable this rule.

## Examples

With `windows` instead of `win32`, ty treats every `sys.platform == "win32"` branch as unreachable:

```toml
[environment]
python-platform = "windows"
```

```python
import sys

reveal_type(sys.platform)  # revealed: Literal["windows"]
```

Use `python-platform = "win32"` instead.

[`python-platform`]: https://docs.astral.sh/ty/reference/configuration/#python-platform
[`sys.platform`]: https://docs.python.org/3/library/sys.html#sys.platform
