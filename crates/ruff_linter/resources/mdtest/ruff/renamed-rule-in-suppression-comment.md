# `renamed-rule-in-suppression-comment` (`RUF101`)

```toml
[lint]
preview = true
select = ["RUF101"]
```

## Line and file suppressions

Ruff replaces each redirected code with its current code, preserving other selectors and the
reason for the suppression.

```py
# snapshot: renamed-rule-in-suppression-comment
# ruff: file-ignore[F401, TCH002]

# snapshot: renamed-rule-in-suppression-comment
eval(command)  # ruff: ignore[PGH001] explanation
```

```snapshot
error[RUF101]: `TCH002` is a redirect to `TC002`
 --> src/mdtest_snippet.py:2:27
  |
2 | # ruff: file-ignore[F401, TCH002]
  |                           ^^^^^^
help: Replace with `TC002`
  |
1 | # snapshot: renamed-rule-in-suppression-comment
  - # ruff: file-ignore[F401, TCH002]
2 + # ruff: file-ignore[F401, TC002]
3 |
  |


error[RUF101]: `PGH001` is a redirect to `S307`
 --> src/mdtest_snippet.py:5:31
  |
5 | eval(command)  # ruff: ignore[PGH001] explanation
  |                               ^^^^^^
help: Replace with `S307`
  |
4 | # snapshot: renamed-rule-in-suppression-comment
  - eval(command)  # ruff: ignore[PGH001] explanation
5 + eval(command)  # ruff: ignore[S307] explanation
  |
```

## Range suppressions

A single fix updates both ends of a matched range so the comments continue to match.

Note that the fix is unsafe because replacing the rule used in an unmatched `disable` comment could
make it match an existing `enable` comment.

```py
# snapshot: renamed-rule-in-suppression-comment
# ruff: disable[F401, PGH001]
eval(command)
# ruff: enable[F401, PGH001]
```

```snapshot
error[RUF101]: `PGH001` is a redirect to `S307`
 --> src/mdtest_snippet.py:2:23
  |
2 | # ruff: disable[F401, PGH001]
  |                       ^^^^^^
3 | eval(command)
4 | # ruff: enable[F401, PGH001]
  |                      ------
help: Replace with `S307`
  |
1 | # snapshot: renamed-rule-in-suppression-comment
  - # ruff: disable[F401, PGH001]
2 + # ruff: disable[F401, S307]
3 | eval(command)
  - # ruff: enable[F401, PGH001]
4 + # ruff: enable[F401, S307]
5 | # error: [renamed-rule-in-suppression-comment]
  |
note: This is an unsafe fix and may change runtime behavior
```

A `disable` without an explicit `enable` still suppresses the rule through the end of the block.

```py
# error: [renamed-rule-in-suppression-comment]
# ruff: disable[TCH002]
```

## Unmatched `enable` with the current code

As noted above, replacing `PGH001` with `S307` would make the two comments match. The fix is unsafe
whether an `enable` comment becomes matched or not.

```py
# snapshot: renamed-rule-in-suppression-comment
# ruff: disable[PGH001]
# ruff: enable[S307]
eval(command)
```

```snapshot
error[RUF101]: `PGH001` is a redirect to `S307`
 --> src/mdtest_snippet.py:2:17
  |
2 | # ruff: disable[PGH001]
  |                 ^^^^^^
help: Replace with `S307`
  |
1 | # snapshot: renamed-rule-in-suppression-comment
  - # ruff: disable[PGH001]
2 + # ruff: disable[S307]
3 | # ruff: enable[S307]
  |
note: This is an unsafe fix and may change runtime behavior
```

## Renamed rules

```toml
[lint]
select = ["ANN201", "RUF101"]
```

Preview recognizes the old rule name and suggests its replacement. In stable mode the name
doesn't suppress the missing return annotation.

```py
# error(stable): [missing-return-annotation-for-public-function]
# snapshot(preview): renamed-rule-in-suppression-comment
def f():  # ruff: ignore[missing-return-type-undocumented-public-function]
    pass
```

```snapshot
error[RUF101]: `missing-return-type-undocumented-public-function` is a redirect to `missing-return-annotation-for-public-function`
 --> src/mdtest_snippet.py:3:26
  |
3 | def f():  # ruff: ignore[missing-return-type-undocumented-public-function]
  |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: Replace with `missing-return-annotation-for-public-function`
  |
2 | # snapshot(preview): renamed-rule-in-suppression-comment
  - def f():  # ruff: ignore[missing-return-type-undocumented-public-function]
3 + def f():  # ruff: ignore[missing-return-annotation-for-public-function]
4 |     pass
  |
```

## Stable mode

```toml
[lint]
preview = false
select = ["RUF101"]
```

Only the legacy `noqa` directive is checked.

```py
eval(command)  # ruff: ignore[PGH001]
# error: [renamed-rule-in-suppression-comment]
eval(command)  # noqa: PGH001
```

## Line-level redirects

```toml
target-version = "py315"
lint.select = ["RUF101"]
lint.preview = false
```

A renamed code in a `noqa` directive is replaced with its current spelling. Each occurrence has its
own fix, even when the replacement code already appears in the list.

<!-- fmt:off -->

```py
# snapshot: renamed-rule-in-suppression-comment
x = 2 # noqa: RUF940
```

```snapshot
error[RUF101]: `RUF940` is a redirect to `RUF950`
 --> src/mdtest_snippet.py:2:15
  |
2 | x = 2 # noqa: RUF940
  |               ^^^^^^
help: Replace with `RUF950`
  |
1 | # snapshot: renamed-rule-in-suppression-comment
  - x = 2 # noqa: RUF940
2 + x = 2 # noqa: RUF950
3 | x = 2  # noqa: RUF950
  |
```

<!-- fmt:on -->

```py
x = 2  # noqa: RUF950
# error: 16 [renamed-rule-in-suppression-comment] "`RUF940` is a redirect to `RUF950`"
x = 2  # noqa: RUF940, RUF950
# snapshot: renamed-rule-in-suppression-comment
x = 2  # noqa: RUF950, RUF940, RUF950, RUF950, RUF950
# snapshot: renamed-rule-in-suppression-comment
# snapshot: renamed-rule-in-suppression-comment
x = 2  # noqa: RUF940, RUF950, RUF940
# error: 16 [renamed-rule-in-suppression-comment] "`RUF940` is a redirect to `RUF950`"
# error: 32 [renamed-rule-in-suppression-comment] "`RUF940` is a redirect to `RUF950`"
x = 2  # noqa: RUF940, RUF950, RUF940, RUF950
```

```snapshot
error[RUF101]: `RUF940` is a redirect to `RUF950`
 --> src/mdtest_snippet.py:7:24
  |
7 | x = 2  # noqa: RUF950, RUF940, RUF950, RUF950, RUF950
  |                        ^^^^^^
help: Replace with `RUF950`
  |
6 | # snapshot: renamed-rule-in-suppression-comment
  - x = 2  # noqa: RUF950, RUF940, RUF950, RUF950, RUF950
7 + x = 2  # noqa: RUF950, RUF950, RUF950, RUF950, RUF950
8 | # snapshot: renamed-rule-in-suppression-comment
  |


error[RUF101]: `RUF940` is a redirect to `RUF950`
  --> src/mdtest_snippet.py:10:16
   |
10 | x = 2  # noqa: RUF940, RUF950, RUF940
   |                ^^^^^^
help: Replace with `RUF950`
   |
9  | # snapshot: renamed-rule-in-suppression-comment
   - x = 2  # noqa: RUF940, RUF950, RUF940
10 + x = 2  # noqa: RUF950, RUF950, RUF940
11 | # error: 16 [renamed-rule-in-suppression-comment] "`RUF940` is a redirect to `RUF950`"
   |


error[RUF101]: `RUF940` is a redirect to `RUF950`
  --> src/mdtest_snippet.py:10:32
   |
10 | x = 2  # noqa: RUF940, RUF950, RUF940
   |                                ^^^^^^
help: Replace with `RUF950`
   |
9  | # snapshot: renamed-rule-in-suppression-comment
   - x = 2  # noqa: RUF940, RUF950, RUF940
10 + x = 2  # noqa: RUF940, RUF950, RUF950
11 | # error: 16 [renamed-rule-in-suppression-comment] "`RUF940` is a redirect to `RUF950`"
   |
```

## File-level redirects

```toml
target-version = "py315"
lint.select = ["RUF101"]
lint.preview = false
```

Renamed codes are also replaced in file-level `ruff: noqa` directives
([#14531](https://github.com/astral-sh/ruff/issues/14531)).

```py
"""Regression test for #14531.

RUF101 should trigger here because the TCH rules have been recoded to TC.
"""
# snapshot: renamed-rule-in-suppression-comment
# ruff: noqa: TCH002

from __future__ import annotations

import local_module


def func(sized: local_module.Container) -> int:
    return len(sized)
```

```snapshot
error[RUF101]: `TCH002` is a redirect to `TC002`
 --> src/mdtest_snippet.py:6:15
  |
6 | # ruff: noqa: TCH002
  |               ^^^^^^
help: Replace with `TC002`
  |
5 | # snapshot: renamed-rule-in-suppression-comment
  - # ruff: noqa: TCH002
6 + # ruff: noqa: TC002
7 |
  |
```
